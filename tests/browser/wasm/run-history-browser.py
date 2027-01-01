"""Actual explicit ABI6 history-only browser proof, not a broad runtime claim."""
from __future__ import annotations
import argparse
import base64
import hashlib
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import threading
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
SPEC=importlib.util.spec_from_file_location("artifact_verifier",ROOT/"scripts/verify-wasm-bootstrap-artifacts.py")
V=importlib.util.module_from_spec(SPEC);SPEC.loader.exec_module(V)
SCOPE="wasm015-history-replay-v1"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
INPUTS={
    "A":("tests/fixtures/wasm/parity-v1/portable-A.json",750,"36448700a5a6996a1be5fbdb12e5234848593dd581bf94a8575b9b4bcea9a81b"),
    "B":("examples/portable-exchange/expected-edited.solace.json",920,"d1e346b888c20dc5b0b188025c1f31ac260f10032a1376bf57f79a3cf7633048"),
    "edit":("tests/fixtures/wasm/parity-v1/insert-nested.bin",199,"8fe6baee48ca6b45ab9b0e4d845626c8da160cda91d681693e6d8b4159aa7f75"),
    "patch":("examples/portable-exchange/evidence/browser-actual-patch.scp1",234,"47ac8e61d6bd5f67e2b186653d612d7b90b1a815117cf98e48ade9d67d46a467"),
    "bank":("tests/fixtures/wasm/history-v1/independent-raw-oracle.json",15850,"5dec84c684197edb683d0e742780cc417f0d2309a56588984c4a298daa25a19d"),
    "typing":("tests/fixtures/wasm/history-v1/independent-active-typing.json",24900,"2e29fdb540a150a6cb2df99f01aefbda2d9dee381a21309891ad1ce9450c82c4")
}
SPS={
    "A0":(248,"d6938dfe2e2b14d52f243443bc00a6a18ca70c06a1a489efc4e781ea6f0b3e74"),
    "B1":(301,"96ab46c0b75c1046dc10db79d50e8c2f33687b8190146a22558250148ab0cce0"),
    "A2":(248,"b63ded5c6d6096b6dd01dac76921fc97eac5768f247db97b35ff5f8fde4d0cb4"),
    "B3":(301,"e115aba890fbd1745e618af011fc0e1dba61af07a219f1eb135f5ed911ee6732"),
}
PROCEDURES=(
    "tests/browser/wasm/history-fixture.mjs","tests/browser/wasm/run-history-browser.py",
    "tests/browser/wasm/test-history-artifacts.py","scripts/derive-wasm-history-wrapper.py",
    "scripts/build-wasm-bootstrap.py","scripts/verify-wasm-bootstrap-artifacts.py",
    "crates/solace-wasm/browser/bootstrap.mjs","crates/solace-wasm/browser/exchange.d.mts",
    "crates/solace-wasm/browser/history-contract.json","Cargo.lock","bun.lock","rust-toolchain.toml",
)
def digest(raw):return hashlib.sha256(raw).hexdigest()
def file(relative,maximum):
    candidate=ROOT
    for part in relative.split("/"):
        candidate/=part
        assert not candidate.is_symlink()
    assert ROOT in candidate.resolve().parents and candidate.is_file()
    raw=V.bounded_file(candidate,maximum)
    assert subprocess.check_output(["git","show",f"HEAD:{relative}"],cwd=ROOT)==raw
    return raw
def source():
    def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT).decode().strip()
    assert Path(git("rev-parse","--show-toplevel")).resolve()==ROOT
    assert git("status","--porcelain=v1","--untracked-files=all")==""
    return {"sourceRevision":git("rev-parse","HEAD"),"sourceTree":git("rev-parse","HEAD^{tree}")}
def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root","approved-record","browser-executable","receipt-dir"):
        p.add_argument("--"+name,type=Path,required=True)
    a=p.parse_args();root=a.artifact_root.resolve();out=a.receipt_dir.resolve()
    if out.exists() or out==ROOT or ROOT in out.parents or out==root or root in out.parents:
        raise SystemExit("fresh-receipt-dir-required")
    out.mkdir()
    receipt={"schema":"solace.wasm-history-browser-run-receipt.v1","scope":SCOPE,
             "actualStatus":"Not run","productStatus":"Not run","browserClosed":False,"contextClosed":False,
             "cases":[{"case":name,"status":"Not run","contextClosed":False} for name in ("nested-history","active-typing")]}
    def finish(code):
        (out/"browser-run-receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
        return code
    if not __debug__:
        receipt["failureCode"]="optimized-python-refused";return finish(4)
    try:
        from playwright.sync_api import sync_playwright
        before=source();receipt.update(before)
        plan=V.plan_for_scope(SCOPE)
        verified=V.verify(root,a.approved_record.resolve(),plan)
        approved=V.exact_json(V.bounded_file(a.approved_record,V.MAX_METADATA*2),V.MAX_METADATA*2)
        assert approved["manifest"]["buildInputs"]["sourceRevision"]==before["sourceRevision"]
        assert approved["manifest"]["buildInputs"]["sourceTree"]==before["sourceTree"]
        receipt.update({"sourceBefore":before,"buildPairId":verified["buildPairId"],"manifestSha256":verified["manifestSha256"],"approvedRecordSha256":digest(a.approved_record.read_bytes()),"artifactRows":approved["manifest"]["artifacts"]})
        lock_keys={"Cargo.lock":"cargoLockSha256","bun.lock":"bunLockSha256","rust-toolchain.toml":"rustToolchainConfigSha256"}
        for path,key in lock_keys.items():assert digest(file(path,1048576))==approved["manifest"]["buildInputs"][key]
        receipt["procedure"]={path:{"bytes":len(raw),"sha256":digest(raw)} for path in PROCEDURES if (raw:=file(path,1048576))}
        assert len(receipt["procedure"])==len(PROCEDURES)
        raw={};inputs={};pins={}
        for key,(path,n,sha) in INPUTS.items():
            data=file(path,n);assert len(data)==n and digest(data)==sha
            raw[key]=data;pins[key]={"bytes":n,"sha256":sha}
            if key not in ("bank","typing"):inputs[key]=base64.b64encode(data).decode()
        pins.update({k:{"bytes":n,"sha256":sha} for k,(n,sha) in SPS.items()})
        bank=json.loads(raw["bank"])
        assert len(bank["rows"])==11 and all(row["status"]=="Not run" for row in bank["rows"])
        for row in bank["rows"]:
            for role in ("request","response"):
                expected=row[role];data=bytes.fromhex(expected["hex"]);assert len(data)==expected["bytes"] and digest(data)==expected["sha256"]
        typing=json.loads(raw["typing"])
        assert typing["status"]=="Not run" and len(typing["rows"])==10 and len(typing["snapshots"])==8 and len(typing["commandSequence"])==3
        for row in typing["rows"]:
            assert row["status"]=="Not run"
            for role in ("request","response"):
                expected=row[role];data=bytes.fromhex(expected["hex"]);assert len(data)==expected["bytes"] and digest(data)==expected["sha256"]
        for i,row in enumerate(typing["snapshots"]):
            assert row["revision"]==i
            expected=row["sps1"];data=bytes.fromhex(expected["hex"]);assert len(data)==expected["bytes"] and digest(data)==expected["sha256"]
        receipt["fixturePins"]=pins
        receipt["browserSha256"]=digest(a.browser_executable.read_bytes())
        assert receipt["browserSha256"]==BROWSER_SHA and importlib.metadata.version("playwright")=="1.62.0"
        home=out/"home";cache=out/"cache";home.mkdir();cache.mkdir()
        os.environ.update({"HOME":str(home),"XDG_CACHE_HOME":str(cache)})
        extents={x["path"]:x["sizeBytes"] for x in approved["manifest"]["artifacts"]}
        extents["artifact-manifest.json"]=approved["manifestSizeBytes"]
        fixture=file("tests/browser/wasm/history-fixture.mjs",1048576)
        html=b'<!doctype html><meta charset=utf-8><title>Solace scoped history fixture</title><script type=module src="/fixture.mjs"></script>'
        traffic=[]
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):
                relative=self.path
                if relative=="/":data=html;typ="text/html; charset=utf-8"
                elif relative=="/fixture.mjs":data=fixture;typ="text/javascript"
                elif relative=="/favicon.ico":data=b"";typ="image/x-icon"
                elif relative.startswith("/dist/") and relative[6:] in extents:
                    path=relative[6:];data=V.bounded_file(V.safe_file(root,path),extents[path]);assert len(data)==extents[path]
                    typ="application/wasm" if path.endswith(".wasm") else "text/javascript" if path.endswith((".js",".mjs")) else "application/json"
                else:self.send_error(404);return
                traffic.append({"path":relative,"bytes":len(data)})
                self.send_response(200);self.send_header("Content-Type",typ);self.send_header("Content-Length",str(len(data)));self.send_header("Cross-Origin-Opener-Policy","same-origin");self.send_header("Cross-Origin-Embedder-Policy","require-corp");self.end_headers();self.wfile.write(data)
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{server.server_address[1]}"
        errors=[];console=[];blocked=[];requests=[]
        try:
            with sync_playwright() as pw:
                browser=pw.chromium.launch(executable_path=str(a.browser_executable),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
                try:
                    receipt["actualStatus"]="Fail"
                    args=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    assert browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args)
                    receipt.update({"browserVersion":browser.version,"playwrightVersion":"1.62.0","sandboxActualArgsVerified":True})
                    for case,entry,payload in (
                      ("nested-history","runHistory",{"approved":approved,"bank":bank,"inputs":inputs,"pins":pins}),
                      ("active-typing","runActiveTyping",{"approved":approved,"typing":typing,"inputs":inputs}),
                    ):
                        current=next(x for x in receipt["cases"] if x["case"]==case)
                        ctx=browser.new_context()
                        current["status"]="Fail"
                        try:
                            def route(r):
                                if r.request.url.startswith((origin+"/","blob:"+origin+"/")):r.continue_()
                                else:blocked.append("nonlocal");r.abort()
                            ctx.route("**/*",route)
                            page=ctx.new_page();page.on("pageerror",lambda e:errors.append(str(e)[:512]))
                            page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:512]}))
                            page.on("request",lambda e:requests.append(e.url))
                            page.goto(origin+"/",wait_until="load",timeout=60000)
                            page.wait_for_function(f"typeof window.{entry}==='function'",timeout=30000)
                            try:
                                observed=page.evaluate(f"input=>window.{entry}(input)",payload)
                            except Exception:
                                try:current["cleanupAttempts"]=page.evaluate("window.historyCleanupAttempts??[]")
                                except Exception:current["cleanupAttemptsUnavailable"]=True
                                raise
                            current["cleanupAttempts"]=observed["cleanupAttempts"]
                            assert len(current["cleanupAttempts"])==4 and all(x["kind"]=="closed" for x in current["cleanupAttempts"])
                            output=out/f"{case}-actual-observation.json"
                            output.write_text(json.dumps(observed,indent=2,sort_keys=True)+"\n")
                            current["observationSha256"]=digest(output.read_bytes());current["observationBytes"]=output.stat().st_size
                            assert len(observed["history"])==11 and observed["liveAfterClose"]==0 and observed["closed"]
                            if case=="active-typing":assert len(observed["snapshots"])==8 and len(observed["ordinary"])==3
                            assert not errors and not blocked and all(x.startswith((origin+"/","blob:"+origin+"/")) for x in requests)
                            assert not any(x["type"]=="error" for x in console)
                            current["status"]="Pass"
                        finally:ctx.close();current["contextClosed"]=True
                    receipt["contextClosed"]=all(x["contextClosed"] for x in receipt["cases"] if x["status"]!="Not run")
                finally:browser.close();receipt["browserClosed"]=True
        finally:
            server.shutdown();server.server_close();thread.join(5)
            receipt.update({"localTraffic":traffic,"pageErrors":errors,"console":console,"blockedNonlocalCount":len(blocked),"allRequestsLocal":not blocked and all(x.startswith((origin+"/","blob:"+origin+"/")) for x in requests)})
        after=source();assert after==before;receipt["sourceAfter"]=after;receipt["sourcePreserved"]=True
        assert V.verify(root,a.approved_record.resolve(),plan)==verified
        receipt["artifactPreserved"]=True
        receipt["actualStatus"]="Pass";receipt["productStatus"]="Pass scoped ordinary history state/replay/explicit resnapshot only"
        return finish(0)
    except Exception as error:
        receipt["failureClass"]=type(error).__name__
        receipt["contextClosed"]=all(x["contextClosed"] for x in receipt["cases"] if x["status"]!="Not run") and any(x["status"]!="Not run" for x in receipt["cases"])
        if "sourceBefore" in receipt:
            try:
                after=source();receipt["sourceAfter"]=after;receipt["sourcePreserved"]=after==receipt["sourceBefore"]
                receipt["artifactPreserved"]=V.verify(root,a.approved_record.resolve(),plan)==verified
            except Exception:
                receipt["artifactPreserved"]=False
        if isinstance(error,V.Refusal):receipt["failureCode"]=error.code
        matches=re.findall(r"fixture-[a-zA-Z0-9-]+",str(error))
        if matches:receipt["fixtureLabel"]=matches[0]
        (out/"failure-local.log").write_text(str(error)+"\n")
        return finish(4 if receipt["actualStatus"]=="Not run" else 2)
if __name__=="__main__":raise SystemExit(main())
