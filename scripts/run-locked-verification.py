#!/usr/bin/env python3
"""REL002 cold dependency seed, lock-drift refusal and scoped verification.
No hosted runtime, deployment, or publishing claim.
"""
from __future__ import annotations
import argparse,hashlib,importlib.util,json,os,pathlib,platform,re,shutil,subprocess,sys,tomllib
HERE=pathlib.Path(__file__).resolve().parent
VERIFIER=HERE/'verify-locked-receipts.py'
_spec=importlib.util.spec_from_file_location('solace_rel002_receipts',VERIFIER)
if _spec is None or _spec.loader is None:raise RuntimeError('receipt-verifier-unavailable')
R=importlib.util.module_from_spec(_spec);_spec.loader.exec_module(R)
# Expose exact receipt helpers for the focused synthetic controls.
PINS=R.PINS;IDENTITY_KEYS=R.IDENTITY_KEYS;SOURCE_KEYS=R.SOURCE_KEYS
hfile=R.hfile;canonical=R.canonical;write=R.write;verify=R.verify
strict_json=R.strict_json;exact_file=R.exact_file;check_artifact=R.check_artifact
native_test_observations=R.native_test_observations;bun_test_observations=R.bun_test_observations
verify_provisioned_tools=R.verify_provisioned_tools
verify_locked_archive_records=R.verify_locked_archive_records
verify_browser=R.verify_browser;verify_preflight=R.verify_preflight
def command(argv,cwd,env):
 return subprocess.check_output(argv,cwd=cwd,env=env,stderr=subprocess.STDOUT,timeout=120).decode().strip()
def source_git_bytes(root,base,*args):
 # Source observation is deliberately independent of user/system Git trust.
 # Preserve Git's ownership protection; classify only finite failure
 # classes without returning its raw diagnostic, command, or machine path.
 env={**base,'GIT_OPTIONAL_LOCKS':'0','GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':os.devnull}
 try:
  return subprocess.check_output(['/usr/bin/git','-c','core.fsmonitor=false','-c','core.untrackedCache=false',*args],cwd=root,env=env,stderr=subprocess.STDOUT,timeout=120)
 except subprocess.CalledProcessError as error:
  if b'detected dubious ownership' in (error.output or b''):
   raise RuntimeError('source-git-ownership') from None
  raise RuntimeError('source-git-query') from None
 except (OSError,subprocess.TimeoutExpired):
  raise RuntimeError('source-git-query') from None
def source_state(root,base):
 def git(*args):return source_git_bytes(root,base,*args).decode().strip()
 top=pathlib.Path(git('rev-parse','--show-toplevel')).resolve()
 verify(top==root.resolve() and not git('status','--porcelain=v1','--untracked-files=all'),'dirty-or-wrong-source')
 return {'sourceRevision':git('rev-parse','HEAD'),'sourceTree':git('rev-parse','HEAD^{tree}'),
 'cargoLockSha256':hfile(root/'Cargo.lock'),'bunLockSha256':hfile(root/'bun.lock'),'rustToolchainConfigSha256':hfile(root/'rust-toolchain.toml'),
 'cargoManifestSha256':hfile(root/'Cargo.toml'),'bunManifestSha256':hfile(root/'package.json')}
def git_config_identity(root,env):
 return hashlib.sha256(source_git_bytes(root,env,'config','--local','--null','--list')).hexdigest()
def clone(root,dst,expected,env):
 git=['/usr/bin/git','-c','core.hooksPath='+os.devnull,'-c','core.fsmonitor=false','-c','core.untrackedCache=false']
 isolated={**env,'GIT_CONFIG_NOSYSTEM':'1','GIT_CONFIG_GLOBAL':os.devnull}
 subprocess.run([*git,'clone','--quiet','--no-hardlinks','--no-tags','--no-checkout',str(root),str(dst)],cwd=root,env=isolated,check=True,timeout=120)
 subprocess.run([*git,'checkout','--quiet','--detach',expected['sourceRevision']],cwd=dst,env=isolated,check=True,timeout=60)
 subprocess.run([*git,'remote','remove','origin'],cwd=dst,env=isolated,check=True,timeout=60)
 verify(source_state(dst,env)==expected,'clone-source-identity')
def step(out,label,argv,cwd,env,timeout=1800):
 path=out/(label+'.log')
 with path.open('xb') as f:
  p=subprocess.run(argv,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=timeout)
 return {'id':label,'exitCode':p.returncode,'log':path.name,'logSha256':hfile(path),'logBytes':path.stat().st_size}
def require_step(row):
 verify(row['exitCode']==0,row['id']+'-failed')
def fresh_env(parent,label):
 home=parent/(label+'-home');home.mkdir();cache=parent/(label+'-xdg');cache.mkdir()
 return {'HOME':str(home),'XDG_CACHE_HOME':str(cache),'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','LC_ALL':'C.UTF-8','PYTHONDONTWRITEBYTECODE':'1'}
def seed_network(base):
 # Preserve only the normal approved network transport for cold dependency
 # seed. Never pass user registry config, credentials, or these variables
 # to locked offline build/verification or emit proxy values in receipts.
 names=('HTTP_PROXY','HTTPS_PROXY','ALL_PROXY','NO_PROXY','http_proxy','https_proxy','all_proxy','no_proxy')
 return {**base,**{k:os.environ[k] for k in names if k in os.environ}}
def rust_env(base,bin_dir,cache,target):
 return {**base,'PATH':str(bin_dir)+':'+base['PATH'],'CARGO_HOME':str(cache),'CARGO_TARGET_DIR':str(target),'RUSTC':str(bin_dir/'rustc'),'RUSTDOC':str(bin_dir/'rustdoc'),'CARGO_TERM_COLOR':'never'}
def bun_env(base,bun,cache):
 return {**base,'PATH':str(bun.parent)+':'+base['PATH'],'BUN_INSTALL_CACHE_DIR':str(cache),'BUN_RUNTIME_TRANSPILER_CACHE_PATH':'0'}
def rust_tools(tools):
 b=tools/'rust/bin'
 for name,sha in PINS['rust']['binarySha256'].items():
  p=exact_file(tools,'rust/bin/'+name);verify(hfile(p)==sha,'rust-binary-pinned-identity')
 return b
def bun_tool(tools):
 p=exact_file(tools,'bun/bin/bun');verify(hfile(p)==PINS['bun']['binarySha256'],'bun-binary-pinned-identity');return p
def bindgen_tool(tools):
 p=exact_file(tools,'wasm-bindgen/bin/wasm-bindgen');verify(hfile(p)==PINS['wasmBindgen']['binarySha256'],'wasm-bindgen-pinned-identity');return p
def registry_archives(repo,cache):
 rows=[]
 for package in tomllib.loads((repo/'Cargo.lock').read_text())['package']:
  if 'source' not in package:continue
  verify(package['source']=='registry+https://github.com/rust-lang/crates.io-index','unapproved-registry-source')
  paths=list(cache.glob(f"registry/cache/*/{package['name']}-{package['version']}.crate"))
  verify(len(paths)==1 and paths[0].is_file() and not paths[0].is_symlink() and hfile(paths[0])==package['checksum'],'registry-package-lock-identity')
  rows.append({'name':package['name'],'version':package['version'],'sizeBytes':paths[0].stat().st_size,'sha256':package['checksum']})
 verify(rows,'empty-registry-cache')
 return rows
def bun_cache_digest(root):
 rows=[]
 for p in sorted(root.rglob('*')):
  path=p.relative_to(root).as_posix()
  if p.is_symlink():
   target=p.resolve(strict=True);verify(root in target.parents,'bun-cache-escape')
   rows.append({'path':path,'linkTarget':target.relative_to(root).as_posix()})
  elif p.is_file():rows.append({'path':path,'sizeBytes':p.stat().st_size,'sha256':hfile(p)})
  else:verify(p.is_dir(),'bun-cache-special-file')
 verify(rows,'bun-cache-empty');return {'fileAndLinkCount':len(rows),'treeSha256':hashlib.sha256(canonical(rows)).hexdigest()}
def expected_fnd_bun_cache(root):
 # FND006 copies internal symlinks as relative links. Predict that exact
 # normalized inventory from the independently seeded input, without
 # copying or using its own receipt fields as the oracle.
 rows=[];root=root.resolve()
 for p in sorted(root.rglob('*')):
  rel=p.relative_to(root).as_posix()
  if p.is_symlink():
   target=p.resolve(strict=True);verify(root in target.parents,'bun-cache-escape')
   rows.append({'path':rel,'relativeLink':os.path.relpath(target,p.parent)})
  elif p.is_file():rows.append({'path':rel,'sizeBytes':p.stat().st_size,'sha256':hfile(p)})
  else:verify(p.is_dir(),'bun-cache-special-file')
 raw=json.dumps(rows,sort_keys=True,separators=(',',':')).encode()
 verify(bool(rows),'bun-cache-empty')
 return {'observedInputTreeSha256':hashlib.sha256(raw).hexdigest(),'entries':len(rows),'scope':'exact copied local cache identity; not independent registry-package qualification'}
def copy_cargo_seed(source,destination):
 destination.mkdir()
 for namespace in ('cache','index'):
  p=source/'registry'/namespace
  verify(p.is_dir() and not p.is_symlink() and not any(x.is_symlink() for x in p.rglob('*')),'cargo-seed-unsafe-cache')
  shutil.copytree(p,destination/'registry'/namespace)
def copy_bun_seed(source,destination):
 source=source.resolve()
 bun_cache_digest(source)
 shutil.copytree(source,destination,symlinks=True)
 for p in destination.rglob('*'):
  if p.is_symlink():
   old=source/p.relative_to(destination)
   target=destination/old.resolve(strict=True).relative_to(source)
   p.unlink();p.symlink_to(os.path.relpath(target,p.parent))
def cargo_drift(out,repo,before,tool,cache,base):
 drift=out/'drift-source';clone(repo,drift,before,base)
 p=drift/'crates/solace-core/Cargo.toml'
 text=p.read_text();changed,n=re.subn(r'(?m)^unicode-segmentation\s*=\s*[^\n]+\n','',text)
 verify(n==1 and 'unicode-segmentation' not in tomllib.loads(changed).get('dependencies',{}),'cargo-drift-recipe')
 p.write_text(changed);target=out/'drift-target'
 neg_cache=out/'drift-cache';copy_cargo_seed(cache,neg_cache)
 row=step(out,'cargo-lock-drift',[str(tool/'cargo'),'metadata','--format-version','1','--locked','--offline'],drift,rust_env(base,tool,neg_cache,target))
 msg=(out/row['log']).read_text(errors='replace').lower()
 verify(row['exitCode']!=0 and ('lock file' in msg or 'lockfile' in msg) and '--locked' in msg and ('updated' in msg or 'update' in msg),'cargo-lock-drift-not-explicitly-refused')
 verify(hfile(drift/'Cargo.lock')==before['cargoLockSha256'] and not target.exists(),'cargo-drift-lock-or-artifact-changed')
 row['verdict']='Expected refusal';row['artifactPaths']=[];return row
def bun_drift(out,repo,before,bun,cache,base):
 drift=out/'drift-source';clone(repo,drift,before,base)
 p=drift/'package.json';manifest=json.loads(p.read_text())
 verify('@types/bun' in manifest['devDependencies'],'bun-drift-recipe')
 del manifest['devDependencies']['@types/bun'];write(p,manifest)
 neg_cache=out/'drift-cache';copy_bun_seed(cache,neg_cache)
 row=step(out,'bun-lock-drift',[str(bun),'install','--offline','--frozen-lockfile','--ignore-scripts'],drift,bun_env(base,bun,neg_cache))
 msg=(out/row['log']).read_text(errors='replace').lower()
 verify(row['exitCode']!=0 and ('lockfile' in msg or 'lock file' in msg) and 'frozen' in msg,'bun-lock-drift-not-explicitly-refused')
 verify(hfile(drift/'bun.lock')==before['bunLockSha256'],'bun-drift-lock-changed')
 row['verdict']='Expected refusal';row['artifactPaths']=[];return row
def cargo_build_artifacts(out,log,target,seed):
 found={}
 for line in log.read_text(errors='replace').splitlines():
  if not line.startswith('{'):continue
  try:record=json.loads(line)
  except ValueError:continue
  if record.get('reason')!='compiler-artifact':continue
  manifest=record.get('manifest_path')
  if not manifest or seed.resolve() not in pathlib.Path(manifest).resolve().parents:continue
  for filename in record.get('filenames',[]):
   p=pathlib.Path(filename)
   verify(target.resolve() in p.resolve().parents and p.is_file() and not p.is_symlink(),'compiler-artifact-path')
   if p.suffix not in ('.rlib','.rmeta','.so','.a','.dll','.dylib','.wasm',''):continue
   rel=p.relative_to(out).as_posix()
   found[rel]={'path':rel,'sizeBytes':p.stat().st_size,'sha256':hfile(p)}
 verify(found,'native-compiler-artifacts-unavailable')
 return [found[k] for k in sorted(found)]
class ScopedUnavailable(Exception):pass
def demote_unadmitted_outcome(receipt):
 # Preserve actual step observations, but a lane whose final identity
 # admission fails cannot retain promoted profile or artifact claims.
 if receipt['status']=='Pass':return
 receipt['artifacts']=[]
 receipt.pop('scopedVerification',None)
 for key in ('fullNativeDebugTestsStatus','fullNativeReleaseTestsStatus','scopedDebugTestsAdmissionStatus'):
  if receipt.get(key)=='Pass':
   receipt['observed'+key[0].upper()+key[1:]]='Pass'
   receipt[key]='Fail'
def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--lane',choices=['bun','native','browser'],required=True);p.add_argument('--repo',type=pathlib.Path,default=pathlib.Path.cwd());p.add_argument('--tools-dir',type=pathlib.Path,required=True);p.add_argument('--receipt-dir',type=pathlib.Path,required=True)
 p.add_argument('--native-profile',choices=['both','release'],default='both',help='Default full debug + release; explicit local release-only fallback retains full debug Not run, with named debug tests')
 p.add_argument('--expected-source-revision',help='Exact expected checked-out Git revision; hosted verification passes the triggering GITHUB_SHA')
 a=p.parse_args()
 if a.native_profile!='both' and a.lane!='native':p.error('--native-profile requires native lane')
 if a.expected_source_revision is not None and re.fullmatch(r'[0-9a-f]{40}',a.expected_source_revision) is None:p.error('expected source revision must be a full lowercase Git SHA')
 repo=a.repo.resolve();out=a.receipt_dir.resolve();tools=a.tools_dir.resolve()
 if out.exists() or repo==out or repo in out.parents:p.error('fresh output outside checkout required')
 out.mkdir()
 receipt={'schema':'solace.locked-verification-lane.v1','lane':a.lane,'status':'Fail','browserRuntimeStatus':'Not run','steps':[],'artifacts':[],
          'originalSourceAndLocksUnchanged':False,'originalLocalGitConfigUnchanged':False}
 original=None;original_config=None
 try:
  # No user Cargo/Bun/Git config or credential passed into tools.
  base=fresh_env(out,'seed');original=source_state(repo,base);receipt.update(original)
  original_config=git_config_identity(repo,base)
  if a.expected_source_revision is not None:
   receipt['expectedSourceRevision']=a.expected_source_revision
   verify(original['sourceRevision']==a.expected_source_revision,'source-revision-mismatch')
  procedure_sha=hfile(pathlib.Path(__file__).resolve())
  receipt['verificationProcedureSha256']=procedure_sha
  verifier_sha=hfile(VERIFIER);receipt['receiptVerifierSha256']=verifier_sha
  receipt['toolchainPinsSha256']=hfile(HERE/'toolchain-pins-v1.json')
  toolreceipt=exact_file(tools,'toolchain-receipt.json')
  tr=strict_json(toolreceipt,262144)
  receipt['verifiedToolchain']=verify_provisioned_tools(tools,tr,a.lane)
  receipt['toolchainReceiptSha256']=hfile(toolreceipt)
  release=platform.freedesktop_os_release()
  receipt['host']={'os':platform.system(),'architecture':platform.machine(),'kernel':platform.release(),'python':platform.python_version(),'distribution':release.get('ID','unknown'),'distributionVersion':release.get('VERSION_ID','unknown'),'git':command(['/usr/bin/git','--version'],repo,base)}
  if a.lane in ('native','browser'):
   cc=pathlib.Path('/usr/bin/cc').resolve();ld=pathlib.Path('/usr/bin/ld').resolve();pins=PINS['browserHostCandidate']
   receipt['host']['compiler']={'version':command(['/usr/bin/cc','--version'],repo,base).splitlines()[0],'resolvedVersion':command([str(cc),'--version'],repo,base).splitlines()[0],'sha256':hfile(cc)}
   receipt['host']['linker']={'version':command(['/usr/bin/ld','--version'],repo,base).splitlines()[0],'sha256':hfile(ld)}
   verify(cc.name==pins['resolvedHostCcName'] and receipt['host']['compiler']=={'version':pins['hostCcVersion'],'resolvedVersion':pins['resolvedHostCcVersion'],'sha256':pins['hostCcBinarySha256']},'lane-host-cc-identity')
  seed=out/'seed';clone(repo,seed,original,base)
  cache=out/'dependency-cache';cache.mkdir()
  receipt['emptyDependencyCacheAtStart']=not bool(list(cache.iterdir()))
  receipt['seedTransport']='standard network proxy transport only' if seed_network(base)!=base else 'direct runtime transport'
  if a.lane=='bun':
   bun=bun_tool(tools)
   r=step(out,'seed-bun-frozen',[str(bun),'install','--frozen-lockfile','--ignore-scripts'],seed,bun_env(seed_network(base),bun,cache))
   receipt['steps'].append(r);require_step(r)
   verify(source_state(seed,base)==original,'seed-bun-source-changed')
   receipt['dependencyCacheIdentity']=bun_cache_digest(cache)
   drift=bun_drift(out,repo,original,bun,cache,base);receipt['steps'].append(drift)
   # Explicit package project for strict .ts import/type configuration.
   # The editor fixture verifier is a separate root runtime test; do not
   # accidentally use unsupported root tsc defaults or weaken package checks.
   for label,argv,cwd in [
      ('bun-testkit-types',[str(bun),'check','--no-script','-p','packages/test-kit/tsconfig.json'],seed),
      ('bun-testkit-tests',[str(bun),'test','--check','--timeout','60000','test'],seed/'packages/test-kit'),
      ('bun-editor-receipt-tests',[str(bun),'test','--timeout','60000','tests/editor/receipt-validator.test.ts'],seed)]:
    r=step(out,label,argv,cwd,bun_env(base,bun,cache));receipt['steps'].append(r);require_step(r)
    if label.endswith('-tests'):r['testObservations']=bun_test_observations(out/r['log'])
   args=['--bun-bin',str(bun),'--bun-cache-dir',str(cache)]
  else:
   rust=rust_tools(tools)
   r=step(out,'seed-cargo-fetch',[str(rust/'cargo'),'fetch','--locked'],seed,rust_env(seed_network(base),rust,cache,out/'seed-target'))
   receipt['steps'].append(r);require_step(r)
   verify(source_state(seed,base)==original,'seed-cargo-source-changed')
   rows=registry_archives(seed,cache)
   receipt['dependencyCacheIdentity']={'archives':rows,'archiveManifestSha256':hashlib.sha256(canonical(rows)).hexdigest()}
   drift=cargo_drift(out,repo,original,rust,cache,base);receipt['steps'].append(drift)
   args=['--toolchain-dir',str(rust),'--cargo-cache-dir',str(cache)]
   if a.lane=='native':
    receipt['nativeProfileSelection']=a.native_profile
    receipt['fullNativeDebugTestsStatus']='Not run'
    receipt['fullNativeReleaseTestsStatus']='Not run'
    receipt['scopedDebugTestsAdmissionStatus']='Not run'
    args+=['--native-profile',a.native_profile]
    target=out/'seed-target'
    r=step(out,'native-cargo-build',[str(rust/'cargo'),'build','--workspace','--locked','--offline','--jobs','2','--message-format=json'],seed,rust_env(base,rust,cache,target))
    receipt['steps'].append(r);require_step(r)
    receipt['artifacts']=cargo_build_artifacts(out,out/r['log'],target,seed)
    if a.native_profile=='release':
     for crate,test in [('solace-wasm','build_and_load'),('solace-wasm','handles'),('solace-codec','opaque_extensions')]:
      r=step(out,'native-debug-'+test,[str(rust/'cargo'),'test','-p',crate,'--test',test,'--locked','--offline','--jobs','2','--message-format=json'],seed,rust_env(base,rust,cache,target))
      receipt['steps'].append(r);require_step(r)
      r['testObservations']=native_test_observations(out/r['log'])
     receipt['scopedDebugTestsAdmissionStatus']='Pass'
   else:
    args+=['--wasm-bindgen-bin',str(bindgen_tool(tools)),'--bun-bin',str(bun_tool(tools))]
  verify(source_state(seed,base)==original,'seed-lock-or-source-changed')
  receipt['dependencyCacheIdentityBeforeScope']=bun_cache_digest(cache) if a.lane=='bun' else {'archives':registry_archives(seed,cache)}
  if a.lane=='bun':receipt['expectedScopedCacheInput']=expected_fnd_bun_cache(cache)
  if a.lane!='bun':verify(receipt['dependencyCacheIdentityBeforeScope']['archives']==receipt['dependencyCacheIdentity']['archives'],'seed-registry-archive-changed')
  scope_env=fresh_env(out,'scoped')
  # FND006 is accepted owner of clean clone and actual scoped execution;
  # offer only explicit tool/cache args and no parent Cargo/Bun overrides.
  scope_root=out/'scoped'
  r=step(out,'scoped-preflight',[sys.executable,'scripts/run-scoped-preflight.py','--scope',a.lane,'--receipt-dir',str(scope_root),*args],repo,scope_env)
  receipt['steps'].append(r)
  if r['exitCode']==4:
   missing=strict_json(exact_file(scope_root,'preflight-summary.json'))
   verify(missing.get('status')=='Not run' and all(missing.get(k)==original[k] for k in IDENTITY_KEYS),'scoped-unavailable-identity')
   verify(len(missing.get('rows',[]))==1 and missing['rows'][0].get('status')=='Not run' and not missing['rows'][0].get('artifacts'),'scoped-unavailable-artifacts')
   receipt['status']='Not run';receipt['reason']='scoped-prerequisite-unavailable';receipt['artifacts']=[]
   receipt['scopedReceiptSha256']=hfile(exact_file(scope_root,'preflight-summary.json'))
   # Preserve explicit unavailable status in the final receipt, never Pass.
   raise ScopedUnavailable()
  require_step(r)
  receipt['scopedReceiptSha256']=hfile(exact_file(scope_root,'preflight-summary.json'))
  receipt['scopedVerification']=verify_preflight(scope_root,a.lane,original,repo,a.native_profile)
  if a.lane=='native':
   receipt['fullNativeDebugTestsStatus']=receipt['scopedVerification']['testProfiles']['debug']['status']
   receipt['fullNativeReleaseTestsStatus']=receipt['scopedVerification']['testProfiles']['release']['status']
   verify(receipt['scopedVerification']['hostCompiler']==receipt['host']['compiler'],'scoped-host-cc-identity')
  if a.lane!='bun':verify(receipt['scopedVerification']['lockedArchives']==receipt['dependencyCacheIdentity']['archives'],'scoped-registry-archive-changed')
  else:verify(receipt['scopedVerification']['cacheInput']==receipt['expectedScopedCacheInput'],'scoped-bun-cache-input-mismatch')
  verify(source_state(repo,base)==original and git_config_identity(repo,base)==original_config,'original-lock-or-source-changed')
  verify(hfile(pathlib.Path(__file__).resolve())==procedure_sha and hfile(VERIFIER)==verifier_sha,'verification-procedure-changed')
  receipt['originalSourceAndLocksUnchanged']=True;receipt['originalLocalGitConfigUnchanged']=True;receipt['status']='Pass'
 except ScopedUnavailable:
  pass
 except (RuntimeError,OSError,ValueError,KeyError,subprocess.SubprocessError) as e:
  receipt['reason']=str(e) if isinstance(e,RuntimeError) else type(e).__name__
  receipt['artifacts']=[]
  receipt.pop('scopedVerification',None)
 finally:
  if original is not None:
   try:
    receipt['originalSourceAndLocksUnchanged']=source_state(repo,base)==original
    receipt['originalLocalGitConfigUnchanged']=git_config_identity(repo,base)==original_config
   except (RuntimeError,OSError,subprocess.SubprocessError):
    receipt['originalSourceAndLocksUnchanged']=False;receipt['originalLocalGitConfigUnchanged']=False
   if not receipt['originalSourceAndLocksUnchanged'] or not receipt['originalLocalGitConfigUnchanged']:
    receipt['status']='Fail';receipt['artifacts']=[];receipt.pop('scopedVerification',None)
  demote_unadmitted_outcome(receipt)
  write(out/'lane-receipt.json',receipt)
 # Public-safe scoped summary only: relative artifact/log names, exact
 # digests/counts/status; no raw commands, captured logs, auth or private paths.
 print(json.dumps({'receiptSha256':hfile(out/'lane-receipt.json'),'verification':receipt},sort_keys=True))
 return 0 if receipt['status']=='Pass' else 4 if receipt['status']=='Not run' else 2
if __name__=='__main__':raise SystemExit(main())
