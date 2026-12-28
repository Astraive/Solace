"""Verify SQA-S0 decision evidence identities and deliberate negative-review controls.
This does not review semantic sufficiency, execute Solace, or grant gate/release approval.
Use the exact repository and the reviewed decision record/fixture plan; do not promote runtime rows.
"""
import argparse
import copy
import functools
import hashlib
import io
import json
import re
import runpy
import subprocess
from pathlib import Path

REQUIRED_ISSUES = {4, 5, *range(38, 73)}
REQUIRED_TARGETS = {
    'maintainer-bun-local-ci', 'native-rust-local-ci', 'wasm-compile', 'real-browser-wasm',
    'web-editor-packed-consumer', 'workspace-local-browser',
    'desktop-windows11-x86_64-webview2', 'desktop-macos-arm64-wkwebview',
    'desktop-linux-debian13-x86_64-webkitgtk', 'ios-physical-arm64', 'android-physical-arm64',
    'ios-simulator-arm64', 'android-emulator-x86_64', 'private-single-server-disposable',
    'private-single-writer-reconnect', 'mcp-model-free-local-stdio', 'shared-developer-identity-and-mcp',
    'widened-topology-and-collaboration', 'release-consumer',
}
ROLES = {'engine-sdk', 'architecture', 'quality'}
CRITERIA = {'S0.1', 'S0.2', 'S0.3'}

class Hold(ValueError):
    """A failed required evidence identity or coverage check."""

def require(cond, reason):
    if not cond:
        raise Hold(reason)

def sha(data):
    return hashlib.sha256(data).hexdigest()

def evaluate(evidence, plan, generator, git, *, require_complete, generated_cache=None):
    if generated_cache is None:
        generated_cache = {}
    snap = evidence['snapshot']; revision = snap['mainRevision']
    require(git('rev-parse', revision).decode().strip() == revision, 'unknown/stale exact source revision')
    require(git('show', '-s', '--format=%T', revision).decode().strip() == snap['mainTree'], 'combined tree mismatch')
    require(plan['sourceRevision'] == revision and plan['sourceTree'] == snap['mainTree'], 'plan and decision revision mismatch')
    policy=evidence.get('policySourcePins',[]);require(len(policy)==5,'missing required generic policy/source pin')
    for p in policy:
        data=git('show',f"{revision}:{p['path']}");require((len(data),sha(data))==(p['sizeBytes'],p['sha256']),'stale generic policy/source pin')
    only_native=snap.get('nativeDependencyLinkObservation',{});require(only_native.get('bodyNativeExactSetMatched') and set(only_native.get('observedNativeIssueNumbers',[]))==REQUIRED_ISSUES,'missing exact native gate link observation')
    predecessors = evidence['predecessors']; ids = {p['issueNumber'] for p in predecessors}
    require(len(predecessors)==37 and ids==REQUIRED_ISSUES and len({p['ticketId'] for p in predecessors})==37, 'missing/duplicate required predecessor')
    accepted = 0
    historical = 0
    ancestor_ids=set(git('rev-list',revision).decode().splitlines())
    for row in predecessors:
        pr = row['acceptedPr']
        historical_pr=row.get('historicalMergedPr')
        require(not(pr and historical_pr),'same receipt cannot be both live accepted and historical reopened')
        require(row['gateRoleVerdict'] in {'Not run','Pass','Fail','Hold'}, 'invalid gate design verdict')
        require(row['productRuntimeStatus']=='Not run', 'runtime Pass from S0 design evidence')
        if pr is None:
            require(row['stateAtSnapshot']!='closed', 'closed predecessor without exact reviewed pin')
            if historical_pr is None:
                require(not row['sourcePins'], 'undocumented historical source pin'); continue
            require(row.get('stateReasonAtSnapshot')=='reopened', 'historical merged evidence requires current reopened status')
            historical += 1; pr=historical_pr
        else:
            accepted += 1; require(row['stateAtSnapshot']=='closed' and row.get('stateReasonAtSnapshot')=='completed', 'historical/open predecessor falsely accepted')
        require(pr['mergedInto']=='main' and pr['topicAndMergeAncestors'], 'wrong target branch or ancestry')
        require(row['reviewEvidence'] and row['sourcePins'], 'missing review receipt/source pin')
        head = pr['reviewedGitHubTopicHead']; merge = pr['normalMergeSha']
        require(git('show','-s','--format=%T',head).decode().strip()==pr['topicTreeSha'], 'reviewed topic tree mismatch')
        # Both exact reviewed topic and normal merge are ancestors of the combined revision.
        require(head in ancestor_ids and merge in ancestor_ids,'reviewed topic or merge not an ancestor of exact integration revision')
        for pin in row['sourcePins']:
            path=pin['path']; reviewed=git('show',f'{head}:{path}'); current=git('show',f'{revision}:{path}')
            require((len(reviewed),sha(reviewed))==(pin['reviewedTopicSizeBytes'],pin['reviewedTopicSha256']), 'stale/missing accepted source pin')
            require((len(current),sha(current))==(pin['integrationSizeBytes'],pin['integrationSha256']), 'stale combined source pin')
            require((reviewed==current)==pin['matchesReviewedTopicBytes'] and (reviewed!=current)==pin['laterChangeReviewRequired'], 'changed source needs affected-scope re-review')
    require(accepted==snap['verifiedAcceptedPredecessorCount'] and historical==snap['historicalMergedButReopenedCount'] and snap['requiredPredecessorCount']==37, 'predecessor count not reproducible')
    targets=evidence['criterionTargetMatrix']; actual_ids={x['targetClassId'] for x in targets}
    require(len(actual_ids)==len(targets) and REQUIRED_TARGETS<=actual_ids, 'missing or duplicate mandatory target-plan class')
    require({x['roleId'] for x in evidence['gateRoles']}==ROLES and len(evidence['gateRoles'])==3, 'missing independent reviewer role')
    reviewer_ids=[x.get('assignedReviewerIdentifier') for x in evidence['gateRoles'] if x.get('assignedReviewerIdentifier') is not None]
    require(all(isinstance(i,str) and i.strip() and i.lower() not in {'pending','unknown','placeholder','to be assigned','not run'} for i in reviewer_ids) and len(set(reviewer_ids))==len(reviewer_ids), 'placeholder or duplicate independent reviewer identity')
    plans=plan['planRecords']; planids={x['fixturePlanId'] for x in plans}
    require(len(planids)==len(plans), 'duplicate fixture plan identity')
    covered=set()
    for x in plans:
        require(x['revision']==1 and x['actualProductStatus']=='Not run' and x['observedProductResult'] is None, 'false actual runtime claim or unsupported plan revision')
        require(set(x['targetClassIds'])<=actual_ids, 'missing referenced target')
        require(x['currentlyUnacceptedIssueNumbers']==[n for n in x['issueNumbers'] if n in REQUIRED_ISSUES and not next(r for r in predecessors if r['issueNumber']==n)['acceptedPr']], 'fixture plan misses reopened predecessor')
        if x['sources']:
            require(x['expectedReference'] and x['contrastingExpected'], 'missing required expected reference/negative observation')
        for src in x['sources']:
            require(src['sourceRevision']==revision, 'stale fixture source revision')
            b=git('show',f'{revision}:{src["path"]}'); require((len(b),sha(b))==(src['sizeBytes'],src['sha256']), 'fixture source byte identity mismatch')
        covered.update(x['targetClassIds'])
        if 'generator' in x:
            b=generator.read_bytes(); require((len(b),sha(b))==(x['generator']['sizeBytes'],x['generator']['sha256']), 'benchmark generator byte identity mismatch')
            rows=x['generatedInputs']; expected_ids={f's0-benchmark-{profile}-{n}' for profile in ('plain','rich') for n in (1000,10000,50000)}
            require(len(rows)==6 and {d['revision'] for d in rows}=={1} and {d['fixtureId'] for d in rows}==expected_ids, 'benchmark representatives incomplete or duplicate ID')
            # Execute only the explicitly provided, exact hash-matched local generator.
            # Its default implementation has no product/benchmark activity or external input.
            ident=sha(b)
            if ident not in generated_cache:
                exports=runpy.run_path(str(generator))
                descriptors={}
                for profile in ('plain','rich'):
                    for n in (1000,10000,50000):
                        result=exports['make'](n,profile); data=exports['dump'](result)
                        descriptors[result['fixtureId']]=(len(data),sha(data),result['stats'],result['referenceFirstEdit'])
                generated_cache[ident]=descriptors
            for row in rows:
                require((row['sizeBytes'],row['sha256'],row['statistics'],row['referenceFirstEdit'])==generated_cache[ident][row['fixtureId']], 'benchmark generated byte identity/checkpoint mismatch')
    require(covered==actual_ids, 'target-plan coverage gap')
    for t in targets:
        require(t['productExecutionStatus']=='Not run' and t['actualTargetIdentity'] is None and t['runtimeArtifactSha256'] is None, 'runtime result falsely credited at S0')
        require(t.get('futureFollowupOwnerRole') and t.get('followupIssueNumbers'), 'missing target owner role or follow-up issue')
        if t['targetClassId']=='widened-topology-and-collaboration':
            sub=t.get('collaborationRequiredTargetPlanSubrows',[]);require(len(sub)==5 and len({r['id'] for r in sub})==5 and all(r['productRuntimeStatus']=='Not run' and r['actualIdentity'] is None and set(r['mappedTargets'])<=actual_ids for r in sub),'missing required separate collaboration target subrows')
        require(set(t['designGateCriterionVerdicts'])==CRITERIA and set(t['fixturePlanIds'])<=planids and t['fixturePlanIds'], 'missing criterion × target or fixture plan')
        require(set(t['fixturePlanIds'])=={p['fixturePlanId'] for p in plans if t['targetClassId'] in p['targetClassIds']}, 'target-to-fixture reverse mapping mismatch')
    if require_complete:
        require(accepted==37 and all(x['sources'] for x in plans), 'required predecessor/fixture evidence missing')
        require(len(reviewer_ids)==3 and all(x['verdict']=='Pass' and x['reviewedRevision']==revision and x['reviewEvidenceUrl'] and x.get('reviewedDateUtc') and all(isinstance(x.get(k),str) and re.fullmatch(r'[0-9a-f]{64}',x[k]) for k in ('reviewedEvidenceSha256','reviewedFixturePlanSha256','reviewedCheckerSha256')) for x in evidence['gateRoles']), 'missing distinct independent gate review')
        require(all(r['gateRoleVerdict']=='Pass' for r in predecessors), 'required predecessor not reviewed for exact integrated gate scope')
        require(all(all(v=='Pass' for v in t['designGateCriterionVerdicts'].values()) for t in targets), 'required criterion × target plan review incomplete')
        require(evidence['ownerDecision'].get('scopeApprovalExplicit') is True and evidence['ownerDecision'].get('state')=='Accepted for named S0 design scope' and evidence['ownerDecision']['recordedDecision'] and evidence['ownerDecision']['evidenceUrl'], 'required explicit scoped owner decision not recorded')
    return accepted, len(targets), len(plans)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    candidate=Path(__file__).resolve().parents[1]/'docs/quality'
    default_record_dir=candidate if candidate.is_dir() else Path(__file__).resolve().parent
    p.add_argument('--repo',type=Path,default=Path.cwd())
    p.add_argument('--evidence',type=Path,default=default_record_dir/'sqa-s0-evidence-v1.json')
    p.add_argument('--plan',type=Path,default=default_record_dir/'sqa-s0-fixture-plan-v1.json')
    p.add_argument('--generator',type=Path,default=Path(__file__).with_name('generate-s0-benchmark-inputs.py'))
    a=p.parse_args()
    @functools.lru_cache(maxsize=None)
    def git(*args):
        return subprocess.check_output(['git','-C',str(a.repo),*args],stderr=subprocess.PIPE)
    e=json.loads(a.evidence.read_text()); f=json.loads(a.plan.read_text())
    revision=e['snapshot']['mainRevision']; queries=set()
    for row in e['predecessors']:
        pr=row.get('acceptedPr') or row.get('historicalMergedPr')
        if pr:
            for pin in row['sourcePins']:
                queries.add(pr['reviewedGitHubTopicHead']+':'+pin['path']);queries.add(revision+':'+pin['path'])
    for pin in e.get('policySourcePins',[]):queries.add(revision+':'+pin['path'])
    for row in f['planRecords']:
        for pin in row['sources']:queries.add(pin['sourceRevision']+':'+pin['path'])
    ordered=sorted(queries); raw=subprocess.check_output(['git','-C',str(a.repo),'cat-file','--batch'],input=('\n'.join(ordered)+'\n').encode(),stderr=subprocess.PIPE); stream=io.BytesIO(raw); immutable={}
    for key in ordered:
        header=stream.readline().decode().strip().split();require(len(header)==3 and header[1]=='blob','missing immutable source blob');size=int(header[2]);b=stream.read(size);require(len(b)==size and stream.read(1)==b'\n','truncated immutable source blob');immutable[key]=b
    original_git=git
    def git(*args):
        if len(args)==2 and args[0]=='show' and args[1] in immutable:return immutable[args[1]]
        return original_git(*args)
    generated_cache={}
    accepted,nt,np=evaluate(e,f,a.generator,git,require_complete=False,generated_cache=generated_cache)
    print(f'PASS: {accepted}/37 currently accepted predecessor receipts, {e["snapshot"]["historicalMergedButReopenedCount"]} historical merged/reopened receipts, {nt} target-plan classes, {np} fixture plan families. Not an independent gate or product result.')
    controls=[]
    c=copy.deepcopy(e); c['predecessors'].pop(0); controls.append(('missing-required-predecessor',c,f))
    c=copy.deepcopy(e); c['predecessors'][0]['sourcePins'][0]['integrationSha256']='0'*64; controls.append(('stale-file-or-combined-revision',c,f))
    c=copy.deepcopy(e); c['criterionTargetMatrix']=[t for t in c['criterionTargetMatrix'] if t['targetClassId']!='real-browser-wasm']; controls.append(('missing-required-target',c,f))
    c=copy.deepcopy(e); c['criterionTargetMatrix'][0]['productExecutionStatus']='Pass'; controls.append(('unsupported-scope-as-pass',c,f))
    f_bad=copy.deepcopy(f); bench=next(r for r in f_bad['planRecords'] if 'generator' in r); bench['generatedInputs'][0]['sha256']='0'*64; controls.append(('tampered-benchmark-input',e,f_bad))
    f_dup=copy.deepcopy(f); bench=next(r for r in f_dup['planRecords'] if 'generator' in r); bench['generatedInputs'][1]['fixtureId']=bench['generatedInputs'][0]['fixtureId']; controls.append(('duplicate-benchmark-input-id',e,f_dup))
    c=copy.deepcopy(e); reopened=next((r for r in c['predecessors'] if r.get('historicalMergedPr')),None)
    if reopened:
        reopened['acceptedPr']=reopened['historicalMergedPr']; reopened['historicalMergedPr']=None
    else:
        reopened=next(r for r in c['predecessors'] if r.get('acceptedPr'));reopened['stateAtSnapshot']='open';reopened['stateReasonAtSnapshot']='reopened'
    controls.append(('historical-merged-but-reopened-is-not-accepted',c,f))
    c=copy.deepcopy(e);c['gateRoles'][0]['assignedReviewerIdentifier']='synthetic-duplicate-reviewer';c['gateRoles'][1]['assignedReviewerIdentifier']='synthetic-duplicate-reviewer';controls.append(('duplicate-independent-reviewer-identity',c,f))
    for label,x,y in controls:
        try: evaluate(x,y,a.generator,git,require_complete=False,generated_cache=generated_cache)
        except (Hold,subprocess.CalledProcessError) as ex: print(f'{label}: Hold ({ex})')
        else: raise AssertionError(f'{label}: false acceptance')
    c=copy.deepcopy(e); c['gateRoles'].pop();
    try:evaluate(c,f,a.generator,git,require_complete=False,generated_cache=generated_cache)
    except Hold as ex:print(f'missing-independent-review-role: Hold ({ex})')
    else:raise AssertionError('missing review role accepted')
    # Synthetic negative only: demonstrate owner approval cannot be replaced by
    # structurally present reviewer fields. Do not write this copy or credit it.
    if e['snapshot']['verifiedAcceptedPredecessorCount']==37:
        c=copy.deepcopy(e);c['ownerDecision'].update({'state':'Pending','scopeApprovalExplicit':False,'recordedDecision':None,'evidenceUrl':None})
        for i,r in enumerate(c['gateRoles']):
            r.update({'assignedReviewerIdentifier':f'synthetic-control-reviewer-{i}','verdict':'Pass','reviewedRevision':revision,'reviewEvidenceUrl':'https://example.invalid/synthetic-only','reviewedDateUtc':'synthetic-only','reviewedEvidenceSha256':'0'*64,'reviewedFixturePlanSha256':'0'*64,'reviewedCheckerSha256':'0'*64})
        for r in c['predecessors']:r['gateRoleVerdict']='Pass'
        for t in c['criterionTargetMatrix']:t['designGateCriterionVerdicts']={k:'Pass' for k in t['designGateCriterionVerdicts']}
        try:evaluate(c,f,a.generator,git,require_complete=True,generated_cache=generated_cache)
        except Hold as ex:
            require('explicit scoped owner decision' in str(ex),'owner omission control failed for wrong reason');print(f'explicit-owner-scope-approval-missing: Hold ({ex})')
        else:raise AssertionError('missing owner approval incorrectly accepted')
    try:evaluate(e,f,a.generator,git,require_complete=True,generated_cache=generated_cache)
    except (Hold,subprocess.CalledProcessError) as ex:print(f'Current design gate: Hold ({ex})')
    else:print('All required recorded fields structurally present; independent semantic/owner disposition still authoritative. No release/support approval.')

if __name__=='__main__':
    main()
