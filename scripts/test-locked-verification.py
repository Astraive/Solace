"""Synthetic fixture admission calibration only; never a valid product artifact."""
import copy,hashlib,importlib.util,json,pathlib,sys,tempfile,unittest
HERE=pathlib.Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('rel',HERE/'run-locked-verification.py')
rel=importlib.util.module_from_spec(spec);spec.loader.exec_module(rel)
PLAN_SOURCE=pathlib.Path(sys.argv.pop(1)).resolve()
identity={'sourceRevision':'1'*40,'sourceTree':'2'*40,'cargoLockSha256':'3'*64,'bunLockSha256':'4'*64,'rustToolchainConfigSha256':'5'*64}
source_identity={**identity,'cargoManifestSha256':'6'*64,'bunManifestSha256':'7'*64}
SYNTHETIC_ARCHIVES=[{'name':'synthetic-calibration','version':'1.0.0','sha256':'a'*64,'sizeBytes':11}]
def synthetic_lock(repo):
 (repo/'Cargo.lock').write_text('[[package]]\nname = "synthetic-calibration"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\nchecksum = "'+'a'*64+'"\n')
def row(root,kind,path):
 p=root/path
 return {'kind':kind,'path':path,'sizeBytes':p.stat().st_size,'sha256':rel.hfile(p)}
def fixture(root,repo,alternate_static=None):
 plan=rel.strict_json(PLAN_SOURCE)
 synthetic_lock(repo)
 p=repo/'crates/solace-wasm/browser/bootstrap-contract.json';p.parent.mkdir(parents=True);rel.write(p,plan)
 if alternate_static is not None:plan={**plan,'staticManifest':alternate_static}
 build=root/'browser-build';dist=build/'dist';dist.mkdir(parents=True)
 for kind,path in plan['artifactPaths'].items():
  f=dist/path;f.parent.mkdir(parents=True,exist_ok=True);f.write_bytes(b'\x00asm\x01\x00\x00\x00' if kind=='wasm-module' else ('original synthetic checker calibration '+kind).encode())
 raw=build/'producer/raw-solace-wasm.wasm';raw.parent.mkdir();raw.write_bytes(b'\x00asm\x01\x00\x00\x00')
 static=plan['staticManifest']
 inputs={**identity,**plan['expectedToolIdentity'],'cargoFlags':plan['cargoFlags'],'generatorFlags':plan['generatorFlags'],'generatorMode':'web','bootstrapScope':static['scope'],'abiRevision':static['abiRevision'],'wireKind':static['wireKind'],'wireRevision':static['wireRevision'],'actualFamilies':static['actualFamilies']}
 pair=hashlib.sha256(rel.canonical(inputs)).hexdigest()
 manifest={**static,'buildPairId':pair,'buildInputs':inputs,'artifacts':[row(dist,k,p)for k,p in plan['artifactPaths'].items()]}
 mf=dist/'artifact-manifest.json';mf.write_bytes(rel.canonical(manifest))
 approved={'schema':'solace.wasm-handles-approved-build.v1' if alternate_static is not None else 'solace.wasm-bootstrap-approved-build.v1','manifest':manifest,'manifestSha256':rel.hfile(mf),'manifestSizeBytes':mf.stat().st_size}
 ap=build/'approved-build-candidate.json';ap.write_bytes(rel.canonical(approved))
 for name in ('cargo-build.log','wasm-bindgen.log'):(build/name).write_text('synthetic receipt-admission calibration only\n')
 independent={'status':'Pass','browserRuntimeStatus':'Not run','sourceRevision':identity['sourceRevision'],'buildPairId':pair,'manifestSha256':rel.hfile(mf),'artifacts':[{k:v for k,v in r.items() if k!='path'} for r in manifest['artifacts']]}
 receipt={**identity,'independentByteCheck':independent,'schema':'solace.browser-build-receipt.v1','mode':'browser-artifact-build','targetTriple':'wasm32-unknown-unknown','browserRuntimeStatus':'Not run','status':'Pass','buildTools':{'bun':'1.5.0','rustc':'1.101.0','cargo':'1.101.0','wasmBindgenCli':'0.2.131'},'targetStdFileCount':54,'lockedArchives':SYNTHETIC_ARCHIVES,'buildPairId':pair,'manifestSha256':rel.hfile(mf),'expectedRecordSha256':rel.hfile(ap),'artifacts':[row(build,k,'dist/'+p)for k,p in plan['artifactPaths'].items()]+[row(build,'artifact-manifest','dist/artifact-manifest.json'),row(build,'raw-rust-wasm','producer/raw-solace-wasm.wasm')],'steps':[{'log':name,'exitCode':0,'logSha256':rel.hfile(build/name)}for name in ('cargo-build.log','wasm-bindgen.log')]}
 rel.write(build/'browser-build-receipt.json',receipt)
 projection={**receipt,'artifacts':[{**x,'path':'browser-build/'+x['path']}for x in receipt['artifacts']], 'steps':[{**x,'log':'browser-build/'+x['log']}for x in receipt['steps']], 'producerReceiptPath':'browser-build/browser-build-receipt.json','producerReceiptSha256':rel.hfile(build/'browser-build-receipt.json'),'approvedRecordPath':'browser-build/approved-build-candidate.json'}
 rel.write(root/'browser-build-receipt.json',projection)
 return {'receiptPath':'browser-build-receipt.json','receiptSha256':rel.hfile(root/'browser-build-receipt.json'),'manifestSha256':projection['manifestSha256'],'artifacts':projection['artifacts'],'buildPairId':pair,'browserRuntimeStatus':'Not run'}
class ArtifactAdmission(unittest.TestCase):
 def test_synthetic_receipt_negative_controls(self):
  def attempt(mutate=None):
   with tempfile.TemporaryDirectory() as tmp:
    root=pathlib.Path(tmp)/'receipt';root.mkdir();repo=pathlib.Path(tmp)/'repo';repo.mkdir()
    row=fixture(root,repo)
    if mutate is None:
     self.assertEqual(rel.verify_browser(root,identity,repo,row)['status'],'Pass')
    else:
     mutate(root,row)
     with self.assertRaises((RuntimeError,KeyError,ValueError)):rel.verify_browser(root,identity,repo,row)
  attempt()
  for mutate in [
   lambda r,s:(r/'browser-build/dist/solace-bootstrap.mjs').write_text('wrong artifact'),
   lambda r,s:(r/'browser-build/dist/generated/solace_wasm_bg.wasm').unlink(),
   lambda r,s:(r/'browser-build/dist/unexpected.txt').write_text('unexpected'),
   lambda r,s:(r/'browser-build/approved-build-candidate.json').write_text('{}'),
   lambda r,s:(r/'browser-build/browser-build-receipt.json').write_text('{}'),
   lambda r,s:(r/'browser-build/cargo-build.log').write_text('stale log'),
   lambda r,s:s.update(receiptSha256='0'*64),
   lambda r,s:s.update(buildPairId='0'*64),
   lambda r,s:s.update(artifacts=[]),
   lambda r,s:s.update(browserRuntimeStatus='Pass'),
   lambda r,s:rel.write(r/'browser-build-receipt.json',{'status':'Pass','browserRuntimeStatus':'Pass'}),
  ]:attempt(mutate)
 def test_default_bootstrap_refuses_coherent_handles_family(self):
  # Original synthetic bytes calibrated against two actual reviewed static
  # contracts. All alternative receipt digests agree; this must fail scope,
  # not merely fail a missing/mismatched byte check. No product runtime.
  alternate=rel.strict_json(PLAN_SOURCE.with_name('handles-contract.json'))
  self.assertEqual(alternate['scope'],'wasm004-handles-v1')
  self.assertEqual(alternate['abiRevision'],2)
  with tempfile.TemporaryDirectory() as tmp:
   root=pathlib.Path(tmp)/'receipt';root.mkdir();repo=pathlib.Path(tmp)/'repo';repo.mkdir()
   row=fixture(root,repo,alternate)
   with self.assertRaisesRegex(RuntimeError,'^manifest-scope$'):
    rel.verify_browser(root,identity,repo,row)
 def test_scoped_bun_summary_requires_complete_steps_and_source(self):
  with tempfile.TemporaryDirectory() as tmp:
   root=pathlib.Path(tmp)
   steps=[]
   for label in ('bun-frozen-install','bun-root-check','bun-bootstrap'):
    log=root/(label+'.log');log.write_text(' 15 pass\n 0 fail\n')
    steps.append({'id':label,'status':'Pass','exitCode':0,'log':log.name,'logSha256':rel.hfile(log)})
   summary={**source_identity,'cleanStatusSha256':hashlib.sha256(b'').hexdigest(),'schema':'solace.scoped-preflight.v1','scope':'bun','status':'Pass','originalGitAndSourceUnchanged':True,'disposableGitAndSourceUnchanged':True,'rows':[{'id':'bun','status':'Pass','steps':steps}]}
   p=root/'preflight-summary.json';rel.write(p,summary)
   self.assertEqual(rel.verify_preflight(root,'bun',source_identity,root)['status'],'Pass')
   for changed in [
    {**summary,'disposableGitAndSourceUnchanged':False},
    {**summary,'rows':[{'id':'bun','status':'Pass','steps':steps[:2]}]},
    {**summary,'rows':[{'id':'bun','status':'Pass','steps':[*steps[:2],{**steps[2],'logSha256':'0'*64}]}]},
   ]:
    rel.write(p,changed)
    with self.assertRaises(RuntimeError):rel.verify_preflight(root,'bun',source_identity,root)
 def test_native_requires_exact_logs_archives_and_both_test_profiles(self):
  with tempfile.TemporaryDirectory() as tmp:
   root=pathlib.Path(tmp);synthetic_lock(root)
   steps=[];artifacts=[]
   for label in ('native-fmt','native-clippy','native-debug','native-release','native-metadata','manifest-graph','repository-check'):
    log=root/(label+'.log');log.write_text('test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n')
    step={'id':label,'status':'Pass','exitCode':0,'log':log.name,'logSha256':rel.hfile(log)}
    if label in ('native-debug','native-release'):
     step['testObservations']={'suites':1,'passed':12,'failed':0,'ignored':0}
     f=root/'cargo-target'/(label+'-synthetic-test-exe');f.parent.mkdir(exist_ok=True);f.write_bytes(b'original synthetic admission calibration')
     # Synthetic calibration of compiler-artifact metadata parsing, not an executable.
     with log.open('a') as out:out.write(json.dumps({'reason':'compiler-artifact','profile':{'test':True},'filenames':[str(f)],'executable':str(f)})+'\n')
     step['logSha256']=rel.hfile(log)
     artifacts.append({'profile':label.removeprefix('native-'),'path':f.relative_to(root).as_posix(),'sizeBytes':f.stat().st_size,'sha256':rel.hfile(f),'kinds':['test-executable']})
    steps.append(step)
   native={'id':'native','status':'Pass','steps':steps,'artifacts':artifacts,'lockedArchives':SYNTHETIC_ARCHIVES,'nativeProfileSelection':'both','tools':{'hostCc':{'path':'/usr/bin/'+rel.PINS['browserHostCandidate']['resolvedHostCcName'],'version':rel.PINS['browserHostCandidate']['resolvedHostCcVersion'],'sha256':rel.PINS['browserHostCandidate']['hostCcBinarySha256']}},'testProfiles':{x['id'].removeprefix('native-'):{'status':'Pass','testObservations':x['testObservations'].copy()} for x in steps if 'testObservations' in x}}
   summary={**source_identity,'cleanStatusSha256':hashlib.sha256(b'').hexdigest(),'schema':'solace.scoped-preflight.v1','scope':'native','status':'Pass','originalGitAndSourceUnchanged':True,'disposableGitAndSourceUnchanged':True,'rows':[native]}
   p=root/'preflight-summary.json';rel.write(p,summary)
   self.assertEqual(rel.verify_preflight(root,'native',source_identity,root)['status'],'Pass')
   for mutate in [
    lambda n:n.update(artifacts=n['artifacts'][:1]),
    lambda n:n.update(nativeProfileSelection='debug'),
    lambda n:n['tools']['hostCc'].update(sha256='0'*64),
    lambda n:n['tools']['hostCc'].update(version=rel.PINS['browserHostCandidate']['hostCcVersion']),
    lambda n:n['testProfiles']['release'].update(status='Not run'),
    lambda n:n['artifacts'][1].update(profile='debug'),
    lambda n:n['artifacts'].append(n['artifacts'][0]),
    lambda n:n.update(lockedArchives=[]),
    lambda n:n['lockedArchives'][0].update(sha256='0'*64),
    lambda n:n['steps'][2]['testObservations'].update(passed=13),
    lambda n:n['steps'][3]['testObservations'].update(ignored=1),
   ]:
    changed=copy.deepcopy(native);mutate(changed);rel.write(p,{**summary,'rows':[changed]})
    with self.assertRaises(RuntimeError):rel.verify_preflight(root,'native',source_identity,root)
   narrowed=copy.deepcopy(native);narrowed.update(nativeProfileSelection='release',artifacts=narrowed['artifacts'][1:])
   narrowed['testProfiles']['debug']={'status':'Not run','reason':'not-selected'}
   narrowed['steps']=[x for x in narrowed['steps'] if x['id']!='native-debug']
   rel.write(p,{**summary,'rows':[narrowed]})
   explicit=rel.verify_preflight(root,'native',source_identity,root,'release')
   self.assertEqual(explicit['testProfiles']['debug']['status'],'Not run')
   self.assertEqual(explicit['testProfiles']['release']['status'],'Pass')
   with self.assertRaises(RuntimeError):rel.verify_preflight(root,'native',source_identity,root)
 def test_late_source_failure_demotes_promoted_profile_claims(self):
  actual={'status':'Pass','artifacts':[{'path':'synthetic'}],'scopedVerification':{'status':'Pass'},
          'fullNativeDebugTestsStatus':'Not run','fullNativeReleaseTestsStatus':'Pass','scopedDebugTestsAdmissionStatus':'Pass',
          'steps':[{'id':'synthetic-observed-test','exitCode':0}]}
  before=copy.deepcopy(actual)
  rel.demote_unadmitted_outcome(actual)
  self.assertEqual(actual,before)
  actual['status']='Fail'
  rel.demote_unadmitted_outcome(actual)
  self.assertEqual(actual['fullNativeDebugTestsStatus'],'Not run')
  self.assertEqual(actual['fullNativeReleaseTestsStatus'],'Fail')
  self.assertEqual(actual['observedFullNativeReleaseTestsStatus'],'Pass')
  self.assertEqual(actual['scopedDebugTestsAdmissionStatus'],'Fail')
  self.assertEqual(actual['observedScopedDebugTestsAdmissionStatus'],'Pass')
  self.assertEqual(actual['artifacts'],[])
  self.assertNotIn('scopedVerification',actual)
  self.assertEqual(actual['steps'],before['steps'])
if __name__=='__main__':unittest.main()
