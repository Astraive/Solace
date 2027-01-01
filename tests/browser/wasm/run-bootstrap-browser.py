"""Actual narrow product browser fixture; no mocked binding.

Static independently approved byte verification first, then sandboxed
real browser intentional wrapper and actual accepted codec fixtures.
Refuses unavailable prerequisites, not an inferred browser Pass.
"""
from pathlib import Path
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from playwright.sync_api import sync_playwright
import argparse,ast,base64,hashlib,importlib.util,importlib.metadata,json,threading,os,re,subprocess,runpy
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
MOD=importlib.util.spec_from_file_location("bootstrap_artifact_check",HERE.parents[2]/"scripts/verify-wasm-bootstrap-artifacts.py")
V=importlib.util.module_from_spec(MOD);MOD.loader.exec_module(V)
CASES=("positive","missing-module","wrong-module","wrong-glue","wrong-wrapper","invalid-manifest","full-host-required","mutable-expected-record","shared-spoof","intrinsic-getter-read","open-negative-recovery")
HANDLE_CASES=("same-identity-disposal-reuse","foreign-forged","capacity-failed-open","teardown-no-revival","profile-mismatch","opaque-and-transfer")
DISPATCH_CASES=("mixed-revision-and-rollback","lineage-lifecycle","bounded-and-opaque","exact-leading-identity","profile-mismatch")
PATCH_CASES=("locality-gap-ownership","mixed-and-refusal","selection-and-leading-scalar","actual-dense-limit-and-recovery","profile-mismatch")
EXCHANGE_CASES=("canonical-exchange","gap-recovery-and-stale","unsupported-cancel-and-foreign","multi-chunk-transfer","sticky-recovery-capture","profile-mismatch")
KNOWN_SHA="f8c59b456c868107a93934d8143c2a72a47ed99e2d5a981d90f829ce023e36b4"
INSPECTION_SHA="50606ea736f445d63b3f5f38eda3dac641dc0a5b133064769e884c89e8a4f2e5"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"

def h(p:Path)->str:
    d=hashlib.sha256()
    with p.open("rb") as f:
        while chunk:=f.read(1048576):d.update(chunk)
    return d.hexdigest()

def selection_inputs(compact):
    # Exact tracked synthetic source fixture inventory; intentionally not
    # the distinct manifest artifact PATHS allowlist. No arbitrary source
    # file path or symlink is admitted.
    names=("combine-adjust","combine-after","combine-before","delete-ancestor","delete-both",
           "delete-direct","nochange-backward","split-specialized")
    prefix="crates/solace-wasm/tests/independent_selection_fixtures/"
    allowed={"sel-"+name+".bin":prefix+name+".bin" for name in names}
    allowed.update({"sel-"+name+".scp1":prefix+"expected-scp1/"+name+".scp1"
                    for name in names if name!="combine-adjust"})
    records=compact["selectionFiles"]
    assert isinstance(records,list) and len(records)==len(allowed)==15
    assert {row["name"] for row in records}==set(allowed)
    result={}
    for row in records:
        assert set(row)=={"name","path","bytes","sha256"}
        name=row["name"]
        assert row["path"]==allowed[name] and type(row["bytes"]) is int and 0<row["bytes"]<=4096
        candidate=ROOT
        for component in allowed[name].split("/"):
            candidate=candidate/component
            assert not candidate.is_symlink()
        assert candidate.is_file() and ROOT.resolve() in candidate.resolve().parents
        blob=V.bounded_file(candidate,row["bytes"])
        assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
        result[name]=blob
    return result

def main():
    p=argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root","approved-record","browser-executable","receipt-dir"):
        p.add_argument("--"+name,type=Path,required=True)
    p.add_argument("--scope",choices=V.SCOPES[:5],default=V.SCOPES[0])
    a=p.parse_args();plan=V.plan_for_scope(a.scope);handles=a.scope==V.SCOPES[1];dispatch=a.scope==V.SCOPES[2];patches=a.scope==V.SCOPES[3];exchange=a.scope==V.SCOPES[4];cases=EXCHANGE_CASES if exchange else PATCH_CASES if patches else DISPATCH_CASES if dispatch else HANDLE_CASES if handles else CASES;out=a.receipt_dir.resolve()
    if out.exists() or out==a.artifact_root.resolve() or a.artifact_root.resolve() in out.parents:raise SystemExit("fresh receipt-dir outside artifact root required")
    out.mkdir(parents=False)
    receipt={"schema":"solace.wasm-exchange-browser-run-receipt.v1" if exchange else "solace.wasm-patches-browser-run-receipt.v1" if patches else "solace.wasm-dispatch-browser-run-receipt.v1" if dispatch else "solace.wasm-handles-browser-run-receipt.v1" if handles else "solace.wasm-bootstrap-browser-run-receipt.v1","scope":a.scope,"actualStatus":"Not run","productStatus":"Not run","observations":[]}
    # Browser source/fixture/actual runtime checks are assertions. Never
    # allow Python optimization to silently remove those evidence gates.
    if not __debug__:
        receipt["failureCode"]="optimized-python-refused"
        (out/"browser-run-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
        return 4
    try:
        # Does not accept the previous scratch artifact manifest.
        evidence=V.verify(a.artifact_root.resolve(),a.approved_record.resolve(),plan)
        approved=V.exact_json(V.bounded_file(a.approved_record,V.MAX_METADATA*2),V.MAX_METADATA*2)
        assert evidence["status"]=="Pass"
        actual_revision=subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip()
        assert evidence["sourceRevision"]==actual_revision
        assert not subprocess.check_output(["git","status","--porcelain=v1","--untracked-files=all"],cwd=ROOT)
        known=V.bounded_file(ROOT/"tests/fixtures/codec/canonical-v1-expected.json",939)
        assert len(known)==939 and hashlib.sha256(known).hexdigest()==KNOWN_SHA
        # Reuse the accepted independent native InspectionOnly fixture at its
        # actual source, not a second guessed or modified opaque document.
        frozen=V.bounded_file(ROOT/"crates/solace-codec/tests/fixtures/decode-frozen-cases.rs",131072).decode("utf-8")
        match=re.search(r'^pub const OPAQUE_CONTRACT_EXACT: &\[u8\] = (b".*");$',frozen,re.M)
        assert match
        inspection=ast.literal_eval(match.group(1))
        assert len(inspection)==973 and hashlib.sha256(inspection).hexdigest()==INSPECTION_SHA
        assert json.loads(inspection)["optionalFeatures"],"actual inspection fixture prerequisite"
        inputs={};dense=None;exchange_pins=None
        if handles:
            fixture_root=ROOT/"tests/fixtures/wasm/handles-v1"
            provenance=V.bounded_file(fixture_root/"provenance.json",65536)
            records=json.loads(provenance)["fixtures"]
            expected={"A-ink.json","B-sun.json","C-new.json","failed-open-dangling.json"}|{f"capacity-{i:02}.json" for i in range(16)}
            assert len(records)==20 and {r["path"] for r in records}==expected
            for row in records:
                name=row["path"];data=V.bounded_file(fixture_root/name,row["bytes"])
                assert len(data)==row["bytes"] and hashlib.sha256(data).hexdigest()==row["sha256"]
                inputs[name]=base64.b64encode(data).decode()
            receipt["fixtureManifestSha256"]=hashlib.sha256(provenance).hexdigest()
            receipt["fixtureDigests"]={r["path"]:r["sha256"] for r in records}
        if dispatch or patches:
            fixture_root=ROOT/"tests/fixtures/wasm/dispatch-v1"
            provenance=V.bounded_file(fixture_root/"provenance.json",65536)
            records=json.loads(provenance)["fixtures"]
            expected={"a.json","b.json","after.json","mixed-command.bin","late-invalid-command.bin","no-change-command.bin","over-count-command.bin","bom-leading-doc.json","bom-command.bin"}
            assert len(records)==9 and {r["path"] for r in records}==expected
            for row in records:
                name=row["path"];data=V.bounded_file(fixture_root/name,row["bytes"])
                assert len(data)==row["bytes"] and hashlib.sha256(data).hexdigest()==row["sha256"]
                inputs[name]=base64.b64encode(data).decode()
            receipt["fixtureManifestSha256"]=hashlib.sha256(provenance).hexdigest()
            receipt["fixtureDigests"]={r["path"]:r["sha256"] for r in records}
        if patches:
            source_digests=dict(receipt["fixtureDigests"])
            receipt["sourceFixtureManifestSha256"]=receipt["fixtureManifestSha256"]
            fixture_root=ROOT/"tests/fixtures/wasm/compact-v1"
            provenance=V.bounded_file(fixture_root/"provenance.json",65536)
            compact=json.loads(provenance)
            generated=runpy.run_path(str(fixture_root/"fixture_recipe.py"))["generate"]()
            records=compact["generated"]
            assert set(generated)=={r["name"] for r in records} and len(records)==16
            all_rows=[]
            for row in records:
                blob=generated[row["name"]]
                assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
                inputs[row["name"]]=base64.b64encode(blob).decode();all_rows.append(row)
            assert len(compact["expectedResponses"])==8
            for row in compact["expectedResponses"]:
                blob=bytes.fromhex(row["hex"])
                assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
                inputs[row["name"]]=base64.b64encode(blob).decode();all_rows.append(row)
            for name,blob in selection_inputs(compact).items():
                inputs[name]=base64.b64encode(blob).decode()
            all_rows.extend(compact["selectionFiles"])
            assert len({r["name"] for r in all_rows})==len(all_rows)
            receipt["fixtureManifestSha256"]=hashlib.sha256(provenance).hexdigest()
            receipt["fixtureDigests"]={**source_digests,**{r["name"]:r["sha256"] for r in all_rows}}
            dense=compact["dense"]
        if exchange:
            fixture_root=ROOT/"tests/fixtures/wasm/exchange-v1"
            provenance=V.bounded_file(fixture_root/"provenance.json",65536)
            manifest=json.loads(provenance)
            allowed={
                "nested-canonical.json":"tests/fixtures/codec/round-trip-v1/known/nested-canonical.json",
                "nested-input.json":"tests/fixtures/codec/round-trip-v1/known/nested-input.json",
                "unsupported-version-input.json":"tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json",
                "opaque-nested-noncanonical-input.json":"tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json",
            }
            assert len(manifest["sourceFiles"])==len(allowed) and {r["name"] for r in manifest["sourceFiles"]}==set(allowed)
            exchange_pins={}
            for row in manifest["sourceFiles"]:
                assert row["path"]==allowed[row["name"]] and 0<row["bytes"]<=4096
                candidate=ROOT
                for component in row["path"].split("/"):
                    candidate=candidate/component
                    assert not candidate.is_symlink()
                assert ROOT.resolve() in candidate.resolve().parents
                blob=V.bounded_file(candidate,row["bytes"])
                assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
                inputs[row["name"]]=base64.b64encode(blob).decode()
                exchange_pins[row["name"]]={"bytes":row["bytes"],"sha256":row["sha256"]}
            accepted_paths={
                "tests/fixtures/codec/round-trip-v1/provenance.json",
                "tests/fixtures/codec/round-trip-v1/semantic-reference-v1.json",
                "tests/fixtures/wasm/compact-v1/provenance.json",
                "tests/fixtures/wasm/compact-v1/fixture_recipe.py",
                "docs/architecture/contracts/wasm-dispatch.md",
            }
            procedure_paths={
                "tests/fixtures/wasm/exchange-v1/fixture_recipe.py",
                "tests/browser/wasm/exchange-fixture.mjs",
                "tests/browser/wasm/run-bootstrap-browser.py",
                "tests/browser/wasm/bridge-exchange.test.ts",
                "tests/browser/wasm/exchange-error-normalizer.test.ts",
                "crates/solace-wasm/tests/bridge_exchange.rs",
                "crates/solace-wasm/src/bridge_exchange_tests.rs",
            }
            for category,paths in (("acceptedSourcePins",accepted_paths),("procedurePins",procedure_paths)):
                records=manifest[category]
                assert len(records)==len(paths) and {r["path"] for r in records}==paths
                for row in records:
                    candidate=ROOT
                    for component in row["path"].split("/"):
                        candidate=candidate/component
                        assert not candidate.is_symlink()
                    assert ROOT.resolve() in candidate.resolve().parents and 0<row["bytes"]<=131072
                    blob=V.bounded_file(candidate,row["bytes"])
                    assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
            generated,expected=runpy.run_path(str(fixture_root/"fixture_recipe.py"))["generate"]()
            assert set(generated)=={r["name"] for r in manifest["generated"]} and set(expected)=={r["name"] for r in manifest["expected"]}
            for section,items in (("generated",generated),("expected",expected)):
                for row in manifest[section]:
                    blob=items[row["name"]]
                    assert len(blob)==row["bytes"] and hashlib.sha256(blob).hexdigest()==row["sha256"]
                    exchange_pins[row["name"]]={"bytes":row["bytes"],"sha256":row["sha256"]}
                    if section=="generated":inputs[row["name"]]=base64.b64encode(blob).decode()
            dense=json.loads(V.bounded_file(ROOT/"tests/fixtures/wasm/compact-v1/provenance.json",65536))["dense"]
            receipt["fixtureManifestSha256"]=hashlib.sha256(provenance).hexdigest()
            receipt["fixtureDigests"]={k:v["sha256"] for k,v in exchange_pins.items()}
        assert h(a.browser_executable)==BROWSER_SHA and importlib.metadata.version("playwright")=="1.62.0"
        home=out/"home";cache=out/"xdg-cache";home.mkdir();cache.mkdir()
        os.environ["HOME"]=str(home);os.environ["XDG_CACHE_HOME"]=str(cache)
        root=a.artifact_root.resolve()
        extents={x["path"]:x["sizeBytes"] for x in approved["manifest"]["artifacts"]};extents["artifact-manifest.json"]=approved["manifestSizeBytes"]
        files=set(extents)
        fixture_js=(HERE/("exchange-fixture.mjs" if exchange else "patches-fixture.mjs" if patches else "dispatch-fixture.mjs" if dispatch else "handles-fixture.mjs" if handles else "bootstrap-fixture.mjs")).read_bytes()
        html=b'<!doctype html><meta charset=utf-8><title>Solace bootstrap test fixture</title><script type=module src="/fixture.mjs"></script>'
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*args):pass
            def do_GET(self):
                if self.path=="/":data=html;typ="text/html; charset=utf-8"
                elif self.path=="/fixture.mjs":data=fixture_js;typ="text/javascript"
                else:
                    parts=self.path.lstrip("/").split("/",3)
                    if len(parts)!=4 or parts[0]!="case" or parts[1] not in cases or parts[2]!="dist" or parts[3] not in files:
                        self.send_error(404);return
                    mode,rel=parts[1],parts[3]
                    if mode=="missing-module" and rel=="generated/solace_wasm_bg.wasm":self.send_error(404);return
                    data=V.bounded_file(V.safe_file(root,rel),extents[rel]);assert len(data)==extents[rel]
                    flip={"wrong-module":"generated/solace_wasm_bg.wasm","wrong-glue":"generated/solace_wasm.js","wrong-wrapper":"solace-bootstrap.mjs","invalid-manifest":"artifact-manifest.json"}
                    if flip.get(mode)==rel:data=bytes([data[0]^1])+data[1:]
                    typ="application/wasm" if rel.endswith(".wasm") else "text/javascript" if rel.endswith((".js",".mjs")) else "application/json"
                self.send_response(200);self.send_header("Content-Type",typ);self.send_header("Content-Length",str(len(data)));self.send_header("Cross-Origin-Opener-Policy","same-origin");self.send_header("Cross-Origin-Embedder-Policy","require-corp");self.end_headers();self.wfile.write(data)
        srv=ThreadingHTTPServer(("127.0.0.1",0),Handler);thread=threading.Thread(target=srv.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{srv.server_address[1]}"
        try:
            with sync_playwright() as pw:
                browser=pw.chromium.launch(executable_path=str(a.browser_executable),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
                try:
                    args=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    assert not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args)
                    assert browser.version=="156.0.8078.159"
                    receipt.update({"actualStatus":"Fail","browserVersion":browser.version,"playwrightVersion":"1.62.0","sandboxActualArgsVerified":True,
                                    "browserSha256":BROWSER_SHA,"sourceRevision":evidence["sourceRevision"],"manifestSha256":evidence["manifestSha256"],
                                    "buildPairId":evidence["buildPairId"],"knownFixtureSha256":KNOWN_SHA,"inspectionFixtureSha256":INSPECTION_SHA})
                    for mode in cases:
                        ctx=browser.new_context()
                        try:
                            ctx.route("**/*",lambda route:route.continue_() if route.request.url.startswith((origin+"/","blob:"+origin+"/")) else route.abort())
                            page=ctx.new_page();errors=[];console=[];requests=[]
                            page.on("pageerror",lambda e:errors.append(str(e)[:512]))
                            page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:512]}))
                            page.on("request",lambda e:requests.append(e.url))
                            page.goto(origin+"/",wait_until="load",timeout=60000)
                            entry="runExchangeCase" if exchange else "runPatchesCase" if patches else "runDispatchCase" if dispatch else "runHandlesCase" if handles else "runBootstrapCase"
                            page.wait_for_function(f"typeof window.{entry} === 'function'",timeout=30000)
                            selected_inputs=inputs
                            if patches:
                                if mode=="locality-gap-ownership":selected_inputs={k:v for k,v in inputs.items() if k.startswith(("small-","large-"))}
                                elif mode=="mixed-and-refusal":selected_inputs={k:inputs[k] for k in ("a.json","b.json","after.json","mixed-command.bin","mixed.scp1","late-invalid-command.bin","over-count-command.bin")}
                                elif mode=="selection-and-leading-scalar":selected_inputs={k:v for k,v in inputs.items() if k=="a.json" or k.startswith(("sel-","bom-text"))}
                                elif mode=="actual-dense-limit-and-recovery":selected_inputs={k:inputs[k] for k in ("dense-empty.json","small-before.json","small-first.bin")}
                                else:selected_inputs={}
                            if exchange:
                                if mode=="canonical-exchange":selected_inputs={k:inputs[k] for k in ("nested-canonical.json","nested-input.json")}
                                elif mode=="gap-recovery-and-stale":selected_inputs={k:v for k,v in inputs.items() if k.startswith("small-")}
                                elif mode=="unsupported-cancel-and-foreign":selected_inputs={k:inputs[k] for k in ("nested-canonical.json","unsupported-version-input.json","opaque-nested-noncanonical-input.json")}
                                elif mode=="multi-chunk-transfer":selected_inputs={"multi.json":inputs["multi.json"]}
                                elif mode=="sticky-recovery-capture":selected_inputs={"dense-empty.json":inputs["dense-empty.json"]}
                                else:selected_inputs={}
                            observed=page.evaluate(f"input=>window.{entry}(input)",{"mode":mode,"approved":approved,
                                "knownBase64":base64.b64encode(known).decode(),"inspectionBase64":base64.b64encode(inspection).decode(),"inputs":selected_inputs,"dense":dense,"exchangePins":exchange_pins})
                            assert not errors and all(x.startswith((origin+"/","blob:"+origin+"/")) for x in requests)
                            receipt["observations"].append({"case":mode,"actual":observed,"console":console,"pageErrors":errors,"allRequestsLocal":True})
                        except Exception as error:
                            labels=re.findall(r"fixture-[a-zA-Z0-9-]+|caller-getter-was-read",str(error))
                            receipt["observations"].append({"case":mode,"actualStatus":"Fail","failureClass":type(error).__name__,"fixtureLabel":labels[0] if labels else None})
                        finally:ctx.close()
                    assert len(receipt["observations"])==len(cases)
                    if any(x.get("actualStatus")=="Fail" for x in receipt["observations"]):
                        raise AssertionError("one or more actual browser cases failed")
                    receipt["actualStatus"]="Pass";receipt["productStatus"]="Pass scoped explicit known snapshot/recovery and portable exchange only" if exchange else "Pass scoped compact patch and held-context continuity only" if patches else "Pass scoped bounded dispatch control only" if dispatch else "Pass scoped handle lifecycle only" if handles else "Pass scoped bootstrap only"
                finally:browser.close()
        finally:srv.shutdown();srv.server_close();thread.join(5)
    except Exception as e:
        # No caller strings/digests or private paths reflected in refusal.
        # Preserve finite stage classification; actual runner remains unpassed.
        receipt["failureClass"]=type(e).__name__
        if isinstance(e,V.Refusal):receipt["failureCode"]=e.code
        (out/"browser-run-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
        return 4 if receipt["actualStatus"]=="Not run" else 2
    (out/"browser-run-receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
    return 0
if __name__=="__main__":raise SystemExit(main())
