"""Read-only receipt admission for REL-002 locked verification.

These helpers verify exact declared bytes and actual observed log metadata.
No subprocess execution or hosted/installation/release acceptance.
"""
from __future__ import annotations
import hashlib,json,pathlib,re,tomllib
HERE=pathlib.Path(__file__).resolve().parent
PINS=json.loads((HERE/'toolchain-pins-v1.json').read_text())
IDENTITY_KEYS=('sourceRevision','sourceTree','cargoLockSha256','bunLockSha256','rustToolchainConfigSha256')
SOURCE_KEYS=IDENTITY_KEYS+('cargoManifestSha256','bunManifestSha256')
def hfile(p:pathlib.Path)->str:
 h=hashlib.sha256()
 with p.open('rb') as f:
  while b:=f.read(1024*1024):h.update(b)
 return h.hexdigest()
def canonical(x):return (json.dumps(x,ensure_ascii=False,sort_keys=True,separators=(',',':'),allow_nan=False)+'\n').encode()
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def verify(condition,reason):
 if not condition:raise RuntimeError(reason)
def strict_json(p,maximum=16*1024*1024):
 verify(p.is_file() and p.stat().st_size<=maximum,'json-extent')
 def object_pairs(rows):
  out={}
  for k,v in rows:
   verify(k not in out,'duplicate-json-key');out[k]=v
  return out
 def reject(v):raise RuntimeError('nonfinite-json')
 return json.loads(p.read_text(),object_pairs_hook=object_pairs,parse_constant=reject)
def exact_file(root,path):
 verify(isinstance(path,str) and path and '\\' not in path,'unsafe-relative-path')
 parts=path.split('/');verify(all(x not in ('','.','..') for x in parts),'unsafe-relative-path')
 p=root
 for seg in parts:
  p=p/seg
  verify(not p.is_symlink(),'artifact-symlink')
 verify(p.is_file() and root.resolve() in p.resolve().parents,'artifact-missing-or-outside')
 return p
def check_artifact(root,row,maximum=None):
 p=exact_file(root,row['path'])
 verify(type(row.get('sizeBytes')) is int and row['sizeBytes']>0 and (maximum is None or row['sizeBytes']<=maximum) and p.stat().st_size==row['sizeBytes'] and hfile(p)==row['sha256'],'artifact-digest-or-size')
 return p
def native_test_observations(path):
 observed={'suites':0,'passed':0,'failed':0,'ignored':0}
 pattern=re.compile(r'^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;')
 with path.open(errors='replace') as f:
  for line in f:
   verify(not line.startswith('test result: FAILED'),'native-test-failure-observed')
   if m:=pattern.match(line):
    observed['suites']+=1
    for k,n in zip(('passed','failed','ignored'),m.groups()):observed[k]+=int(n)
 verify(observed['suites']>0 and observed['passed']>0 and observed['failed']==observed['ignored']==0,'native-test-observations-unavailable')
 return observed
def bun_test_observations(path):
 text=path.read_text(errors='replace')
 passed=re.findall(r'(?m)^\s*(\d+) pass\s*$',text)
 failed=re.findall(r'(?m)^\s*(\d+) fail\s*$',text)
 verify(len(passed)==len(failed)==1 and int(passed[0])>0 and int(failed[0])==0,'bun-test-observations-unavailable')
 return {'passed':int(passed[0]),'failed':int(failed[0])}
def verify_provisioned_tools(tools,receipt,lane):
 allowed={'bun':{'bun','browser'},'native':{'cargo','browser'},'browser':{'browser'}}[lane]
 scope=receipt.get('scope')
 verify(receipt.get('schema')=='solace.verification-toolchain.v1' and receipt.get('status')=='Pass' and scope in allowed,'toolchain-receipt-identity')
 archives=[];binaries={}
 if scope in ('cargo','browser'):
  archives.extend(r for r in PINS['rust']['components'] if scope=='browser' or r['target']!='wasm32-unknown-unknown')
  binaries.update({k:{'path':'rust/bin/'+k,'sha256':v} for k,v in PINS['rust']['binarySha256'].items()})
  c=PINS['browserHostCandidate'];verify(all(receipt.get(k)==c[k] for k in ('hostCcVersion','hostCcBinarySha256')),'toolchain-host-cc-record')
 if scope in ('bun','browser'):
  b=PINS['bun'];archives.append({'url':b['url'],'sha256':b['archiveSha256'],'bytes':b['archiveBytes']});binaries['bun']={'path':'bun/bin/bun','sha256':b['binarySha256']}
 if scope=='browser':
  b=PINS['wasmBindgen'];archives.append({'url':b['url'],'sha256':b['archiveSha256'],'bytes':b['archiveBytes']});binaries['wasm-bindgen']={'path':'wasm-bindgen/bin/wasm-bindgen','sha256':b['binarySha256']}
  c=PINS['browserHostCandidate'];verify(all(receipt.get(k)==c[k] for k in ('hostCcVersion','hostCcBinarySha256','targetStdFileCount','targetStdTreeSha256')),'toolchain-browser-host-record')
 verify(receipt.get('archives')==archives and receipt.get('binaries')==binaries,'toolchain-exact-receipt-inventory')
 for archive in archives:
  verify(check_artifact(tools,{'path':'downloads/'+archive['url'].rsplit('/',1)[1],'sizeBytes':archive['bytes'],'sha256':archive['sha256']}).is_file(),'toolchain-archive-identity')
 for binary in binaries.values():verify(hfile(exact_file(tools,binary['path']))==binary['sha256'],'toolchain-binary-identity')
 return {'scope':scope,'archiveCount':len(archives),'binaryCount':len(binaries)}
def verify_locked_archive_records(repo,rows):
 verify(isinstance(rows,list),'locked-archive-records-shape')
 expected=[]
 for package in tomllib.loads((repo/'Cargo.lock').read_text())['package']:
  if 'source' not in package:continue
  verify(package['source']=='registry+https://github.com/rust-lang/crates.io-index','unapproved-registry-source')
  expected.append((package['name'],package['version'],package['checksum']))
 actual=[]
 for row in rows:
  verify(set(row)=={'name','version','sizeBytes','sha256'} and type(row['sizeBytes']) is int and row['sizeBytes']>0,'locked-archive-record-shape')
  actual.append((row['name'],row['version'],row['sha256']))
 verify(actual==expected and len(set(actual))==len(actual) and bool(actual),'locked-archive-records-mismatch')
 return rows
def verify_browser(root,expected,repo,summary_row):
 receipt_path=exact_file(root,'browser-build-receipt.json')
 verify(hfile(receipt_path)==summary_row.get('receiptSha256'),'browser-receipt-projection-digest')
 receipt=strict_json(receipt_path,262144)
 verify(receipt.get('schema')=='solace.browser-build-receipt.v1' and receipt.get('mode')=='browser-artifact-build' and receipt.get('status')=='Pass' and receipt.get('targetTriple')=='wasm32-unknown-unknown' and receipt.get('browserRuntimeStatus')=='Not run','browser-status-or-target')
 verify(all(receipt.get(k)==expected[k] for k in IDENTITY_KEYS),'browser-source-lock-identity')
 child=exact_file(root,receipt['producerReceiptPath'])
 verify(receipt['producerReceiptPath']=='browser-build/browser-build-receipt.json' and hfile(child)==receipt['producerReceiptSha256'],'producer-receipt-identity')
 original=strict_json(child,262144)
 projected={**original,'artifacts':[{**x,'path':'browser-build/'+x['path']} for x in original['artifacts']],
 'steps':[{**x,'log':'browser-build/'+x['log']} for x in original['steps']],
 'producerReceiptPath':'browser-build/browser-build-receipt.json','producerReceiptSha256':hfile(child),
 'approvedRecordPath':'browser-build/approved-build-candidate.json'}
 verify(projected==receipt,'browser-projection-not-original')
 verify(summary_row.get('receiptPath')=='browser-build-receipt.json' and summary_row.get('artifacts')==receipt['artifacts'] and summary_row.get('buildPairId')==receipt.get('buildPairId') and summary_row.get('manifestSha256')==receipt.get('manifestSha256') and summary_row.get('browserRuntimeStatus')=='Not run','browser-summary-projection-mismatch')
 archives=verify_locked_archive_records(repo,receipt.get('lockedArchives'))
 plan=strict_json(repo/'crates/solace-wasm/browser/bootstrap-contract.json')
 wanted={**{k:'browser-build/dist/'+v for k,v in plan['artifactPaths'].items()},'artifact-manifest':'browser-build/dist/artifact-manifest.json','raw-rust-wasm':'browser-build/producer/raw-solace-wasm.wasm'}
 maxbytes=plan['staticManifest']['limits']['initializationAggregateBinaryBytes']
 metabytes=plan['staticManifest']['limits']['metadataBytes']
 seen={}
 for row in receipt['artifacts']:
  verify(set(row)=={'kind','path','sizeBytes','sha256'} and row['kind'] not in seen and wanted.get(row['kind'])==row['path'],'browser-artifact-role-path')
  p=check_artifact(root,row,metabytes if row['kind']=='artifact-manifest' else maxbytes);seen[row['kind']]=row
  if row['kind'] in ('raw-rust-wasm','wasm-module'):
   with p.open('rb') as f:verify(f.read(8)==b'\x00asm\x01\x00\x00\x00','wasm-header')
 verify(set(seen)==set(wanted),'browser-artifact-inventory')
 verify(sum(seen[k]['sizeBytes'] for k in plan['artifactPaths'])<=maxbytes,'manifest-total-extent')
 manifest_file=check_artifact(root,seen['artifact-manifest'],metabytes);manifest=strict_json(manifest_file,metabytes)
 verify(manifest_file.read_bytes()==canonical(manifest),'manifest-noncanonical-bytes')
 verify(manifest.get('buildPairId')==receipt.get('buildPairId') and hfile(manifest_file)==receipt['manifestSha256'],'manifest-pair-digest')
 static=plan['staticManifest'];inputs=manifest.get('buildInputs')
 verify(set(manifest)==set(static)|{'buildPairId','buildInputs','artifacts'} and all(manifest.get(k)==v for k,v in static.items()),'manifest-scope')
 verify(isinstance(inputs,dict) and set(inputs)==set(plan['buildInputKeys']) and all(inputs.get(k)==v for k,v in plan['expectedToolIdentity'].items()),'manifest-exact-producer')
 verify(inputs['cargoFlags']==plan['cargoFlags'] and inputs['generatorFlags']==plan['generatorFlags'] and inputs['generatorMode']=='web','manifest-build-flags')
 verify(all(inputs[k]==static[v] for k,v in [('bootstrapScope','scope'),('abiRevision','abiRevision'),('wireKind','wireKind'),('wireRevision','wireRevision'),('actualFamilies','actualFamilies')]),'manifest-build-scope')
 verify(hashlib.sha256(canonical(inputs)).hexdigest()==manifest['buildPairId'],'manifest-pair-input-digest')
 verify(receipt.get('targetStdFileCount')==PINS['browserHostCandidate']['targetStdFileCount'],'target-std-inventory')
 verify(receipt.get('buildTools')=={'bun':'1.5.0','rustc':'1.101.0','cargo':'1.101.0','wasmBindgenCli':'0.2.131'},'browser-build-tool-versions')
 verify(all(manifest['buildInputs'].get(k)==expected[k] for k in IDENTITY_KEYS),'manifest-source-lock-identity')
 actual={r['kind']:r for r in manifest['artifacts']}
 verify(len(actual)==len(manifest['artifacts']) and set(actual)==set(plan['artifactPaths']),'manifest-distribution-inventory')
 for k,path in plan['artifactPaths'].items():
  row=seen[k]
  verify(actual[k]=={**row,'path':path},'manifest-dist-byte-identity')
 bytecheck=receipt.get('independentByteCheck',{})
 verify(bytecheck.get('status')=='Pass' and bytecheck.get('browserRuntimeStatus')=='Not run' and bytecheck.get('sourceRevision')==expected['sourceRevision'] and bytecheck.get('buildPairId')==receipt['buildPairId'] and bytecheck.get('manifestSha256')==receipt['manifestSha256'],'browser-independent-bytecheck-identity')
 independent={r['kind']:r for r in bytecheck.get('artifacts',[])}
 verify(len(independent)==len(bytecheck.get('artifacts',[])) and independent=={k:{'kind':k,'sizeBytes':r['sizeBytes'],'sha256':r['sha256']} for k,r in actual.items()},'browser-independent-bytecheck-inventory')
 approved=exact_file(root,receipt['approvedRecordPath'])
 verify(hfile(approved)==receipt['expectedRecordSha256'],'approved-record-sha')
 approved_obj=strict_json(approved,262144)
 verify(approved.read_bytes()==canonical(approved_obj),'approved-record-noncanonical-bytes')
 verify(set(approved_obj)=={'schema','manifest','manifestSha256','manifestSizeBytes'} and approved_obj['schema']=='solace.wasm-bootstrap-approved-build.v1' and approved_obj.get('manifest')==manifest and approved_obj.get('manifestSha256')==hfile(manifest_file) and approved_obj.get('manifestSizeBytes')==manifest_file.stat().st_size,'approved-record-manifest')
 dist=manifest_file.parent
 inventory=set()
 for file in dist.rglob('*'):
  verify(not file.is_symlink(),'dist-symlink')
  if file.is_file():inventory.add(file.relative_to(dist).as_posix())
  else:verify(file.is_dir(),'dist-special-file')
 verify(inventory==set(plan['artifactPaths'].values())|{'artifact-manifest.json'},'dist-inventory-drift')
 verify(len(original.get('steps',[]))==2,'producer-step-count')
 for step,name in zip(original['steps'],('cargo-build.log','wasm-bindgen.log')):
  verify(step.get('log')==name and step.get('exitCode')==0 and hfile(exact_file(child.parent,name))==step.get('logSha256'),'producer-log-identity')
 return {'status':'Pass','browserRuntimeStatus':'Not run','buildPairId':receipt['buildPairId'],'manifestSha256':receipt['manifestSha256'],'producerReceiptSha256':receipt['producerReceiptSha256'],'lockedArchives':archives,'artifacts':receipt['artifacts']}
def native_artifacts_from_log(root,log,profile):
 target=root.resolve()/'cargo-target';seen={}
 with log.open(errors='replace') as f:
  for line in f:
   if not line.startswith('{'):continue
   row=json.loads(line)
   if row.get('reason')!='compiler-artifact':continue
   executable=row.get('executable')
   for raw in [*row.get('filenames',[]),executable]:
    if not isinstance(raw,str):continue
    p=pathlib.Path(raw)
    verify(p.is_absolute() and target in p.parents and target in p.resolve().parents,'native-log-artifact-path')
    rel=p.relative_to(root.resolve()).as_posix();exact_file(root,rel)
    kind='test-executable' if raw==executable and row.get('profile',{}).get('test') is True else 'compiler-output'
    seen.setdefault(rel,set()).add(kind)
 verify(bool(seen),'native-log-artifacts-empty')
 return {rel:sorted(kinds) for rel,kinds in seen.items()}
def verify_preflight(root,scope,expected,repo,native_profile='both'):
 summary=strict_json(exact_file(root,'preflight-summary.json'))
 verify(summary.get('schema')=='solace.scoped-preflight.v1' and summary.get('scope')==scope and summary.get('status')=='Pass','scoped-preflight-not-pass')
 verify(summary.get('cleanStatusSha256')==hashlib.sha256(b'').hexdigest() and all(summary.get(k)==expected[k] for k in SOURCE_KEYS) and summary.get('originalGitAndSourceUnchanged') is True and summary.get('disposableGitAndSourceUnchanged') is True,'scoped-source-unverified')
 rows=summary['rows'];verify(len(rows)==1 and rows[0]['id']==scope and rows[0]['status']=='Pass','scoped-row')
 row=rows[0]
 required={'native':['native-fmt','native-clippy','native-debug','native-release','native-metadata','manifest-graph','repository-check'],'bun':['bun-frozen-install','bun-root-check','bun-bootstrap'],'browser':['browser-build','browser-verify']}[scope]
 if scope=='native' and native_profile=='release':required.remove('native-debug')
 verify([s['id'] for s in row['steps']]==required,'missing-or-extra-scoped-step')
 for s in row['steps']:
  verify(s['exitCode']==0 and s['status']=='Pass' and hfile(exact_file(root,s['log']))==s['logSha256'],'scoped-step-log-identity')
 if scope=='browser':
  result=verify_browser(root,expected,repo,row)
  independent=strict_json(exact_file(root,row['steps'][1]['log']),262144)
  projected=strict_json(exact_file(root,row['receiptPath']),262144)
  verify(independent==projected['independentByteCheck'] and summary.get('browserArtifactBuildStatus')=='Pass' and summary.get('browserRuntimeStatus')=='Not run','browser-independent-step-disagrees')
  return result
 if scope=='native':
  verify(row['artifacts'],'missing-native-artifacts')
  cc=row.get('tools',{}).get('hostCc',{});c=PINS['browserHostCandidate']
  verify(pathlib.Path(cc.get('path','')).name==c['resolvedHostCcName'] and cc.get('version')==c['resolvedHostCcVersion'] and cc.get('sha256')==c['hostCcBinarySha256'],'native-host-cc-identity')
  verify(native_profile in ('both','release') and row.get('nativeProfileSelection')==native_profile and set(row.get('testProfiles',{}))=={'debug','release'},'native-profile-selection-mismatch')
  if native_profile=='release':verify(row['testProfiles']['debug']=={'status':'Not run','reason':'not-selected'},'native-unselected-debug-not-run')
  verify_locked_archive_records(repo,row.get('lockedArchives'))
  verify(len({r['path'] for r in row['artifacts']})==len(row['artifacts']),'duplicate-native-artifact-path')
  profiles={k:False for k in ('debug','release') if native_profile=='both' or k=='release'}
  for r in row['artifacts']:
   check_artifact(root,r)
   verify(r.get('profile') in profiles and isinstance(r.get('kinds'),list),'native-artifact-profile')
   if 'test-executable' in r['kinds']:profiles[r['profile']]=True
  verify(all(profiles.values()),'native-both-profile-test-artifacts-required')
  for step in row['steps']:
   if step['id'] in ('native-debug','native-release'):
    profile=step['id'].removeprefix('native-')
    verify(native_artifacts_from_log(root,exact_file(root,step['log']),profile)=={r['path']:r['kinds'] for r in row['artifacts'] if r['profile']==profile},'native-compiler-artifact-inventory-mismatch')
    obs=step.get('testObservations',{})
    verify(obs==native_test_observations(exact_file(root,step['log'])) and all(type(v) is int for v in obs.values()) and row['testProfiles'][step['id'].removeprefix('native-')]=={'status':'Pass','testObservations':obs},'native-required-test-observations')
 if scope=='bun':
  step=next(s for s in row['steps'] if s['id']=='bun-bootstrap')
  step['testObservations']=bun_test_observations(exact_file(root,step['log']))
 return {'status':'Pass','rowId':scope,'artifacts':row.get('artifacts',[]),**({'lockedArchives':row['lockedArchives'],'nativeProfileSelection':native_profile,'testProfiles':row['testProfiles'],'hostCompiler':{'version':c['hostCcVersion'],'resolvedVersion':cc['version'],'sha256':cc['sha256']}} if scope=='native' else {'cacheInput':row.get('cacheInput')} if scope=='bun' else {}),'steps':[{'id':s['id'],'exitCode':s['exitCode'],'logSha256':s['logSha256'],**({'testObservations':s['testObservations']} if 'testObservations' in s else {})} for s in row['steps']]}
