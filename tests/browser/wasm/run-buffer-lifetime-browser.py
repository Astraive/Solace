"""Actual WASM-009 local sandbox lifetime proof. No alternate runtime or public memory API."""
import argparse
import base64
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.util
import importlib.metadata
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location('artifact_verifier',ROOT/'scripts/verify-wasm-bootstrap-artifacts.py')
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)
SCOPE = 'wasm007-explicit-exchange-v1'
BROWSER_SHA = 'fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11'
FIXTURES = ROOT/'tests/fixtures/wasm/buffer-lifetime-v1'
PROCEDURES = (
    'tests/fixtures/wasm/buffer-lifetime-v1/reference-v1.json',
    'tests/fixtures/wasm/buffer-lifetime-v1/fixture_recipe.py',
    'tests/fixtures/wasm/buffer-lifetime-v1/test_reference.py',
    'tests/browser/wasm/buffer-lifetime-fixture.mjs',
    'tests/browser/wasm/run-buffer-lifetime-browser.py',
    'tests/browser/wasm/buffer-lifetime.test.ts',
)
def require(condition, label):
    if not condition:
        raise ValueError(label)
def sha(data):
    return hashlib.sha256(data).hexdigest()
def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as stream:
        while block:=stream.read(1048576):h.update(block)
    return h.hexdigest()
def git(*args):
    return subprocess.check_output(['git',*args],cwd=ROOT,text=True).strip()
def seal(path,receipt):
    path.write_text(json.dumps(receipt,indent=2,allow_nan=False)+'\n')
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ('artifact-root','approved-record','browser-executable','receipt-dir'):
        parser.add_argument('--'+name,type=Path,required=True)
    a=parser.parse_args();out=a.receipt_dir.resolve();art=a.artifact_root.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT) and not out.is_relative_to(art) and not art.is_relative_to(out),'fresh-external-receipt-dir')
    out.mkdir(parents=False)
    receipt={'schema':'solace.wasm009-buffer-lifetime-browser-run-receipt.v1','scope':SCOPE,
             'actualStatus':'Not run','productStatus':'Not run',
             'testScope':'Owned known-only ABI5 patch/exchange buffers; actual same-module private view length invalidation; no public borrowed memory API, general memory/performance or S1 claim.'}
    path=out/'browser-run-receipt.json'
    if not __debug__:
        receipt['failureCode']='optimized-python-refused';seal(path,receipt);return 4
    try:
        evidence=V.verify(art,a.approved_record.resolve(),V.plan_for_scope(SCOPE))
        approved=V.exact_json(V.bounded_file(a.approved_record.resolve(),V.MAX_METADATA*2),V.MAX_METADATA*2)
        source=git('rev-parse','HEAD');tree=git('rev-parse','HEAD^{tree}')
        require(evidence['status']=='Pass' and evidence['sourceRevision']==source and not git('status','--porcelain=v1','--untracked-files=all'),'exact-clean-source')
        api=runpy.run_path(str(FIXTURES/'fixture_recipe.py'))
        ref=api['load_reference']();raw_inputs=api['generate'](ref)
        require(git('merge-base','--is-ancestor',ref['acceptedBase'],source)=='' and git('rev-parse',ref['acceptedBase']+'^{tree}')==ref['acceptedTree'],'accepted-base')
        require(digest(a.browser_executable)==BROWSER_SHA and importlib.metadata.version('playwright')=='1.62.0','verified-browser-prerequisite')
        procedure=[]
        for rel in PROCEDURES:
            candidate=ROOT/rel
            require(not candidate.is_symlink() and candidate.is_file() and candidate.stat().st_size<=131072,'procedure-source')
            procedure.append({'path':rel,'bytes':candidate.stat().st_size,'sha256':digest(candidate)})
        receipt.update({'sourceRevision':source,'sourceTree':tree,'acceptedBase':ref['acceptedBase'],
                        'manifestSha256':evidence['manifestSha256'],'buildPairId':evidence['buildPairId'],
                        'approvedRecordSha256':digest(a.approved_record),'fixtureReferenceSha256':digest(FIXTURES/'reference-v1.json'),
                        'inputDigests':{n:{'bytes':len(data),'sha256':sha(data)} for n,data in raw_inputs.items()},
                        'procedurePins':procedure,'acceptedSourcePins':ref['acceptedSourcePins'],
                        'browserSha256':BROWSER_SHA,'playwrightVersion':'1.62.0'})
        home=out/'home';cache=out/'xdg-cache';home.mkdir();cache.mkdir()
        os.environ.update(HOME=str(home),XDG_CACHE_HOME=str(cache))
        extents={r['path']:r['sizeBytes'] for r in approved['manifest']['artifacts']}
        extents['artifact-manifest.json']=approved['manifestSizeBytes']
        fixture=(HERE/'buffer-lifetime-fixture.mjs').read_bytes()
        html=b'<!doctype html><meta charset=utf-8><title>Solace isolated buffer ownership fixture</title><script type=module src="/fixture.mjs"></script>'
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path=='/':data=html;kind='text/html; charset=utf-8'
                elif self.path=='/fixture.mjs':data=fixture;kind='text/javascript'
                elif self.path.startswith('/dist/') and self.path[6:] in extents:
                    rel=self.path[6:];data=V.bounded_file(V.safe_file(art,rel),extents[rel])
                    require(len(data)==extents[rel],'served-artifact-extent')
                    kind='application/wasm' if rel.endswith('.wasm') else 'text/javascript' if rel.endswith(('.js','.mjs')) else 'application/json'
                else:self.send_error(404);return
                self.send_response(200);self.send_header('Content-Type',kind);self.send_header('Content-Length',str(len(data)))
                self.send_header('Cross-Origin-Opener-Policy','same-origin');self.send_header('Cross-Origin-Embedder-Policy','require-corp')
                self.end_headers();self.wfile.write(data)
        server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin=f'http://127.0.0.1:{server.server_address[1]}'
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                browser=pw.chromium.launch(executable_path=str(a.browser_executable),headless=True,chromium_sandbox=True,timeout=60000,args=['--enable-automation'])
                try:
                    args=browser.new_browser_cdp_session().send('Browser.getBrowserCommandLine')['arguments']
                    require(not any('--no-sandbox' in x or '--disable-setuid-sandbox' in x for x in args) and browser.version=='156.0.8078.159','sandbox-browser')
                    receipt.update({'actualStatus':'Fail','browserVersion':browser.version,'sandboxActualArgsVerified':True,'browserExecuted':True})
                    ctx=browser.new_context()
                    try:
                        local=lambda url:url.startswith((origin+'/', 'blob:'+origin+'/'))
                        ctx.route('**/*',lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=ctx.new_page();errors=[];console=[];requests=[]
                        page.on('pageerror',lambda e:errors.append(type(e).__name__))
                        page.on('console',lambda e:console.append(e.type))
                        page.on('request',lambda e:requests.append(e.url))
                        page.goto(origin+'/',wait_until='load',timeout=60000)
                        page.wait_for_function("typeof window.runBufferLifetime === 'function'",timeout=30000)
                        payload={'approved':approved,'reference':ref,'inputs':{n:base64.b64encode(data).decode() for n,data in raw_inputs.items()}}
                        actual=page.evaluate('input=>window.runBufferLifetime(input)',payload)
                        require(not errors and not console and all(local(url) for url in requests),'local-clean-actual-browser')
                        receipt['observation']={'case':'actual-growth-owned-exchange-and-detached-input','actual':actual,
                                                'allRequestsLocal':True,'pageErrorCount':len(errors),'consoleCount':len(console)}
                    finally:ctx.close()
                finally:browser.close()
        finally:server.shutdown();server.server_close();thread.join(5)
        # Revalidate artifact, exact source and fixture procedure after actual run.
        after=V.verify(art,a.approved_record.resolve(),V.plan_for_scope(SCOPE))
        require(after['status']=='Pass' and after['sourceRevision']==source and after['manifestSha256']==evidence['manifestSha256']
                and after['buildPairId']==evidence['buildPairId'] and not git('status','--porcelain=v1','--untracked-files=all')
                and git('rev-parse','HEAD')==source and all(digest(ROOT/x['path'])==x['sha256'] for x in procedure),'post-run-identity')
        receipt.update({'actualStatus':'Pass','productStatus':'Pass scoped actual owned-buffer lifetime and private invalidation witness only',
                        'identityUnchanged':True})
    except Exception as error:
        # No raw exception/caller strings, private paths, memory data or addresses.
        receipt['failureClass']=type(error).__name__
        labels=re.findall(r'fixture-[a-zA-Z0-9-]+',str(error))
        if labels:
            receipt['failureCode']=labels[0]
            if labels[0] in ('fixture-probe-unavailable','fixture-probe-nonshared','fixture-probe-growth-unavailable'):
                receipt['actualStatus']='Not run'
                receipt['productStatus']='Hold: actual memory growth observation unavailable'
        elif isinstance(error,V.Refusal):receipt['failureCode']=error.code
        seal(path,receipt);return 4 if receipt['actualStatus']=='Not run' else 2
    seal(path,receipt);return 0
if __name__=='__main__':raise SystemExit(main())
