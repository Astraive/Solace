"""Post-run static artifact/source/lock binding. Never executes WASM or measures runtime."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[3]
api=runpy.run_path(str(HERE/'fixture_recipe.py'))
parse=api['parse']
sha=lambda raw:hashlib.sha256(raw).hexdigest()

def require(condition,label):
    if not condition:raise ValueError(label)

def git(*args):
    return subprocess.check_output(['git',*args],cwd=ROOT)

def record(path):
    raw=path.read_bytes()
    return {'bytes':len(raw),'sha256':sha(raw)}

def checked_file(root,rel,limit):
    parts=rel.split('/')
    require(all(x not in ('','.','..') for x in parts),'artifact-relative-path')
    path=root
    for part in parts:
        path=path/part
        require(not path.is_symlink(),'artifact-symlink')
    require(path.is_file() and root.resolve() in path.resolve().parents and path.stat().st_size<=limit,'artifact-path')
    return path

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--producer-dir',required=True,type=Path)
    p.add_argument('--browser-receipt',required=True,type=Path)
    p.add_argument('--browser-executable',required=True,type=Path)
    p.add_argument('--source-commit',required=True,help='Actual measured commit or independently verified Git equivalent with identical tree')
    a=p.parse_args();root=a.producer_dir.resolve()
    build_path=root/'browser-build-receipt.json';approved_path=root/'approved-build-candidate.json';manifest_path=root/'dist/artifact-manifest.json'
    pr=parse(build_path.read_bytes());run=parse(a.browser_receipt.read_bytes());approved=parse(approved_path.read_bytes());manifest=parse(manifest_path.read_bytes())
    require(pr['status']=='Pass' and pr['browserRuntimeStatus']=='Not run' and run['actualStatus']=='Pass' and run['identityUnchanged'] is True,'actual-status')
    require(approved['manifest']==manifest and manifest['abiRevision']==5 and manifest['scope']==run['scope']=='wasm007-explicit-exchange-v1','exact-profile')
    approved_sha=record(approved_path)['sha256'];manifest_record=record(manifest_path)
    require(approved_sha==pr['expectedRecordSha256']==run['approvedRecordSha256'],'approved-record')
    require(manifest_record=={'bytes':approved['manifestSizeBytes'],'sha256':approved['manifestSha256']}
            and manifest_record['sha256']==pr['manifestSha256']==run['manifestSha256'],'manifest')
    pair=sha((json.dumps(manifest['buildInputs'],ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)+'\n').encode('utf-8'))
    require(pair==manifest['buildPairId']==pr['buildPairId']==run['buildPairId'],'pair')
    rev=git('rev-parse','--verify',a.source_commit+'^{commit}').decode().strip()
    tree=git('rev-parse',rev+'^{tree}').decode().strip()
    subprocess.check_call(['git','merge-base','--is-ancestor',rev,'HEAD'],cwd=ROOT)
    inp=manifest['buildInputs']
    require(inp['sourceRevision']==pr['sourceRevision']==run['sourceRevision'] and inp['sourceTree']==pr['sourceTree']==run['sourceTree']==tree,'actual-measured-tree')
    locks={}
    for path,key in [('Cargo.lock','cargoLockSha256'),('bun.lock','bunLockSha256'),('rust-toolchain.toml','rustToolchainConfigSha256')]:
        raw=git('show',rev+':'+path); got=sha(raw)
        require(got==inp[key]==pr[key] and raw==(ROOT/path).read_bytes(),'source-lock')
        locks[path]=got
    known={x['kind']:x for x in manifest['artifacts']}
    require(len(known)==len(manifest['artifacts'])==6 and set(known)=={'wasm-module','generated-glue','generated-js-types','generated-wasm-types','js-wrapper','js-wrapper-types'},'manifest-roles')
    producer={x['kind']:x for x in pr['artifacts']}
    require(len(producer)==len(pr['artifacts'])==8 and set(producer)==set(known)|{'artifact-manifest','raw-rust-wasm'},'producer-roles')
    require(producer['artifact-manifest']['path']=='dist/artifact-manifest.json' and producer['raw-rust-wasm']['path']=='producer/raw-solace-wasm.wasm','producer-special-paths')
    for kind,x in producer.items():
        path=checked_file(root,x['path'],134217728)
        require(record(path)=={'bytes':x['sizeBytes'],'sha256':x['sha256']},'actual-artifact-bytes')
        if kind in known:
            k=known[kind]
            require(x['path']=='dist/'+k['path'] and x['sizeBytes']==k['sizeBytes'] and x['sha256']==k['sha256'],'manifest-role')
    require(record(a.browser_executable)['sha256']==run['browserSha256'] and run['sandboxActualArgsVerified'] is True,'browser-identity')
    procedures={'tests/fixtures/wasm/buffer-lifetime-v1/reference-v1.json','tests/fixtures/wasm/buffer-lifetime-v1/fixture_recipe.py','tests/fixtures/wasm/buffer-lifetime-v1/test_reference.py','tests/browser/wasm/buffer-lifetime-fixture.mjs','tests/browser/wasm/run-buffer-lifetime-browser.py','tests/browser/wasm/buffer-lifetime.test.ts'}
    require(len(run['procedurePins'])==len(procedures) and {r['path'] for r in run['procedurePins']}==procedures,'procedure-inventory')
    for row in run['procedurePins']:
        raw=git('show',rev+':'+row['path'])
        require(len(raw)==row['bytes'] and sha(raw)==row['sha256'] and raw==(ROOT/row['path']).read_bytes(),'procedure-git-identity')
    ref=api['load_reference']()
    for row in run['acceptedSourcePins']:
        require(sha(git('show',rev+':'+row['path']))==row['sha256'],'accepted-source-pin')
    require(run['acceptedSourcePins']==ref['acceptedSourcePins'] and run['fixtureReferenceSha256']==sha((HERE/'reference-v1.json').read_bytes()),'reference')
    require(run['inputDigests']=={n:{'bytes':len(b),'sha256':sha(b)} for n,b in api['generate'](ref).items()},'input-digests')
    # The runtime receipt independently bound pre-run approved digest and
    # reverified unchanged source/procedure/artifact pair after execution.
    # This further post-run comparison reads actual retained bytes against
    # that pre-run digest and actual producer/approved/Git tree and locks.
    proof={'schema':'solace.wasm009-static-qualification-binding.v1','status':'Pass','scope':'post-run static source/artifact/lock identity verification only, not a new runtime observation',
           'actualMeasuredRevision':pr['sourceRevision'],'verifiedGitRevision':rev,'measuredSourceTree':tree,'locks':locks,
           'producerReceipt':record(build_path),'browserReceipt':record(a.browser_receipt),'approvedRecord':record(approved_path),
           'artifactManifest':manifest_record,'buildPairId':manifest['buildPairId'],'artifactRolesVerified':len(producer),
           'procedurePinsVerified':len(run['procedurePins']),'acceptedPinsVerified':len(run['acceptedSourcePins']),
           'inputPinsVerified':len(run['inputDigests']),'runtimePreRunApprovedDigestMatchesRetainedProducerRecord':True,
           'runtimePostRunIdentityUnchanged':run['identityUnchanged']}
    print(json.dumps(proof,indent=2,allow_nan=False))
if __name__=='__main__':main()
