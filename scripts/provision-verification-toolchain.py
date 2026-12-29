#!/usr/bin/env python3
"""Provision reviewed, exact Linux toolchain bytes for REL-002.
Install into a fresh external directory only. No settings, global install,
cache fallback or unverified archive execution.
"""
from __future__ import annotations
import argparse,hashlib,json,os,pathlib,platform,shutil,subprocess,sys,tarfile,urllib.request,zipfile
from typing import Any
ROOT=pathlib.Path(__file__).resolve().parent
PINS=json.loads((ROOT/'toolchain-pins-v1.json').read_text())
def hfile(p:pathlib.Path)->str:
 h=hashlib.sha256()
 with p.open('rb') as f:
  while b:=f.read(1024*1024):h.update(b)
 return h.hexdigest()
def checked(p,sha,size):
 if not p.is_file() or p.is_symlink() or p.stat().st_size!=size or hfile(p)!=sha:
  raise RuntimeError('exact-archive-identity-mismatch')
def acquire(url,sha,size,out,caches):
 name=url.rsplit('/',1)[1];dest=out/name
 for directory in caches:
  src=directory/name
  if src.exists():
   checked(src,sha,size)
   shutil.copyfile(src,dest)
   break
 else:
  with urllib.request.urlopen(url,timeout=120) as src,dest.open('xb') as f:
   remaining=size
   while remaining:
    data=src.read(min(1024*1024,remaining))
    if not data:raise RuntimeError('short-toolchain-archive')
    f.write(data);remaining-=len(data)
   if src.read(1):raise RuntimeError('oversized-toolchain-archive')
 checked(dest,sha,size);return dest
def install_rust(archive,prefix,extract):
 # Authenticated immutable archive identities already pinned by reviewed
 # signed-manifest provenance. Python data filter rejects path escapes,
 # external links, device files; actual installer itself is pinned bytes.
 with tarfile.open(archive,'r:xz') as f:f.extractall(extract,filter='data')
 roots=list(extract.iterdir())
 if len(roots)!=1 or not roots[0].is_dir() or not (roots[0]/'install.sh').is_file():
  raise RuntimeError('invalid-rust-component-layout')
 subprocess.run(['sh',str(roots[0]/'install.sh'),f'--prefix={prefix}','--disable-ldconfig'],cwd=roots[0],check=True,timeout=240)
def exec_bytes(argv):
 return subprocess.check_output(argv,stderr=subprocess.STDOUT,timeout=30).decode().strip()
def binary(p,sha):
 if not p.is_file() or p.is_symlink() or hfile(p)!=sha:raise RuntimeError('installed-binary-mismatch')
def main():
 p=argparse.ArgumentParser(description=__doc__)
 p.add_argument('--scope',choices=['bun','cargo','browser'],required=True)
 p.add_argument('--output',type=pathlib.Path,required=True)
 p.add_argument('--archive-cache',type=pathlib.Path,action='append',default=[],help='optional exact preverified read-only archive sources; verifies every file again')
 p.add_argument('--plan-only',action='store_true')
 a=p.parse_args()
 if a.plan_only:print(json.dumps(PINS,indent=2));return
 if sys.version_info<(3,12) or platform.system()!='Linux' or platform.machine()!='x86_64':p.error('reviewed Linux x86_64 and Python 3.12+ required')
 # Never install into source or any preexisting output. The CI checkout and its allowed invocation path are explicit.
 out=a.output.resolve()
 if out.exists() or out.is_relative_to(pathlib.Path.cwd().resolve()):
  p.error('fresh output outside current source checkout required')
 out.mkdir(parents=True)
 dl=out/'downloads';dl.mkdir();extract=out/'extract';extract.mkdir()
 receipt={'schema':'solace.verification-toolchain.v1','scope':a.scope,'status':'Fail','archives':[],'binaries':{}}
 try:
  if a.scope in ('cargo','browser'):
   prefix=out/'rust';prefix.mkdir()
   for i,r in enumerate(PINS['rust']['components']):
    if r['target']=='wasm32-unknown-unknown' and a.scope!='browser':continue
    archive=acquire(r['url'],r['sha256'],r['bytes'],dl,a.archive_cache)
    component=extract/f'rust-{i}';component.mkdir()
    install_rust(archive,prefix,component)
    receipt['archives'].append(r)
   for name,sha in PINS['rust']['binarySha256'].items():
    pth=prefix/'bin'/name;binary(pth,sha);receipt['binaries'][name]={'path':str(pth.relative_to(out)),'sha256':sha}
   receipt['rustcExact']=exec_bytes([str(prefix/'bin/rustc'),'-Vv'])
   receipt['cargoExact']=exec_bytes([str(prefix/'bin/cargo'),'-Vv'])
   host=PINS['browserHostCandidate']
   cc=pathlib.Path('/usr/bin/cc').resolve()
   if hfile(cc)!=host['hostCcBinarySha256'] or exec_bytes(['/usr/bin/cc','--version']).splitlines()[0]!=host['hostCcVersion']:raise RuntimeError('exact-host-cc-mismatch')
   receipt['hostCcBinarySha256']=hfile(cc);receipt['hostCcVersion']=host['hostCcVersion']
   if a.scope=='browser':
    std=pathlib.Path(exec_bytes([str(prefix/'bin/rustc'),'--print','target-libdir','--target','wasm32-unknown-unknown']))
    rows=[{'name':f.name,'bytes':f.stat().st_size,'sha256':hfile(f)} for f in sorted(std.iterdir()) if f.is_file()]
    digest=hashlib.sha256((json.dumps(rows,sort_keys=True,separators=(',',':'))+'\n').encode()).hexdigest()
    if digest!=host['targetStdTreeSha256'] or len(rows)!=host['targetStdFileCount']:raise RuntimeError('exact-target-std-mismatch')
    receipt['targetStdTreeSha256']=digest;receipt['targetStdFileCount']=len(rows)
  if a.scope in ('bun','browser'):
   b=PINS['bun'];archive=acquire(b['url'],b['archiveSha256'],b['archiveBytes'],dl,a.archive_cache)
   dest=out/'bun/bin/bun';dest.parent.mkdir(parents=True)
   with zipfile.ZipFile(archive) as z:
    name='bun-linux-x64/bun'
    with z.open(name) as file,dest.open('xb') as target:shutil.copyfileobj(file,target)
   dest.chmod(0o755);binary(dest,b['binarySha256'])
   if exec_bytes([str(dest),'--revision'])!=b['revision']:raise RuntimeError('exact-bun-revision-mismatch')
   receipt['archives'].append({'url':b['url'],'sha256':b['archiveSha256'],'bytes':b['archiveBytes']})
   receipt['binaries']['bun']={'path':str(dest.relative_to(out)),'sha256':b['binarySha256']}
  if a.scope=='browser':
   b=PINS['wasmBindgen'];archive=acquire(b['url'],b['archiveSha256'],b['archiveBytes'],dl,a.archive_cache)
   dest=out/'wasm-bindgen/bin/wasm-bindgen';dest.parent.mkdir(parents=True)
   with tarfile.open(archive,'r:gz') as t:
    entries=[m for m in t.getmembers() if m.isfile() and pathlib.PurePosixPath(m.name).name=='wasm-bindgen']
    if len(entries)!=1:raise RuntimeError('wasm-bindgen-archive-layout')
    f=t.extractfile(entries[0])
    if f is None:raise RuntimeError('wasm-bindgen-archive-layout')
    with f,dest.open('xb') as target:shutil.copyfileobj(f,target)
   dest.chmod(0o755);binary(dest,b['binarySha256'])
   if exec_bytes([str(dest),'--version'])!=f"wasm-bindgen {b['version']}":raise RuntimeError('exact-wasm-bindgen-version-mismatch')
   receipt['archives'].append({'url':b['url'],'sha256':b['archiveSha256'],'bytes':b['archiveBytes']})
   receipt['binaries']['wasm-bindgen']={'path':str(dest.relative_to(out)),'sha256':b['binarySha256']}
  receipt['status']='Pass'
 finally:
  (out/'toolchain-receipt.json').write_text(json.dumps(receipt,indent=2)+'\n')
 print(json.dumps({'status':receipt['status'],'scope':a.scope,'binaries':len(receipt['binaries'])}))
if __name__=='__main__':main()
