"""WASM-013: real emitted ABI5 cancellation with deterministic local host gates."""
from __future__ import annotations
import argparse
import base64
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("ordinary_artifact_support", HERE / "packaged-consumer-support.py")
P = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(P)
require, pin = P.require, P.pin
BASE = "8f7d2e4d2576cacc38de720390a21dd9d9128021"
TREE = "23b497594f8f5d928020c786f2b303b0f389144e"
BROWSER = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
REFERENCE = "tests/fixtures/wasm/initialize-cancel-v1/fixture-v1.json"
REF_SHA = "cb44a3ea6f6e8cc653bd7abecddbdb0dcd406dc1aa43146e139f82716ab38bd7"
PROCEDURES = (
    "tests/browser/wasm/initialize-cancel-fixture.mjs",
    "tests/browser/wasm/run-initialize-cancel-browser.py",
    "tests/browser/wasm/initialize-cancel.test.ts",
    "tests/browser/wasm/initialize-cancel-cleanup.mjs",
    "tests/browser/wasm/initialize-cancel-cleanup.test.ts",
    "tests/browser/wasm/packaged-consumer-support.py",
    REFERENCE,
)
ALLOWED_CHANGES = set(PROCEDURES) - {"tests/browser/wasm/packaged-consumer-support.py"} | {
    "docs/guides/wasm-initialize-cancel.md", "tests/fixtures/wasm/initialize-cancel-v1/qualification-v1.json",
}
MODES = ("cancel-before-handle", "cancel-after-handle", "fresh-repeat")
FIXTURES = {"A": "A-ink.json", "B": "B-sun.json", "C": "C-new.json"}
SERVED = ("artifact-manifest.json", "generated/solace_wasm.js", "generated/solace_wasm_bg.wasm")


def source_bytes(rel: str, cap=262144) -> bytes:
    require(isinstance(rel, str) and all(s not in ("", ".", "..") for s in rel.split("/")), "source-path")
    path = ROOT
    for name in rel.split("/"):
        path /= name
        require(not path.is_symlink(), "source-path")
    require(path.is_file() and path.resolve().is_relative_to(ROOT), "source-path")
    return P.read_exact(path, cap)


def admitted_sources(producer: Path) -> tuple[dict, dict]:
    actual, later = P.source_state(producer), P.source_state(ROOT)
    require(actual["sourceRevision"] == BASE and actual["sourceTree"] == TREE, "producer-source-identity")
    require(P.git(ROOT, "rev-parse", BASE + "^{tree}") == TREE and
            P.git(ROOT, "merge-base", "--is-ancestor", BASE, later["sourceRevision"]) == "", "consumer-source-identity")
    paths = set(P.git(ROOT, "diff", "--name-only", BASE, later["sourceRevision"]).splitlines())
    require(paths <= ALLOWED_CHANGES, "producer-source-changed")
    require(all(actual[k] == later[k] for k in ("cargoLockSha256", "bunLockSha256", "rustToolchainConfigSha256")),
            "producer-lock-changed")
    return actual, later


def fixture_bank():
    raw = source_bytes(REFERENCE)
    require(pin(raw)["sha256"] == REF_SHA, "fixture-manifest-identity")
    reference = json.loads(raw)
    require(reference["schema"] == "solace.wasm013-initialize-cancel-fixtures.v1" and
            reference["fixtureRevision"] == 1 and reference["fixtureId"] == "wasm013-initialize-cancel-original-handles" and
            reference["target"] == "sandboxed-chromium-wasm013-initialize-cancellation" and
            reference["productSource"] == {"revision": BASE, "tree": TREE} and
            reference["artifactScope"] == P.SCOPE and reference["abiRevision"] == 5, "fixture-identity")
    require(len(reference["sourcePins"]) == 19 and set(reference["fixtures"]) == set(FIXTURES), "fixture-inventory")
    for path, expected in reference["sourcePins"].items():
        require(pin(source_bytes(path)) == expected, "fixture-source-pin")
    inputs = {}
    for name, filename in FIXTURES.items():
        row = reference["fixtures"][name]
        require(row["path"] == "tests/fixtures/wasm/handles-v1/" + filename, "fixture-path")
        data = source_bytes(row["path"], 4096)
        require(pin(data) == {k: row[k] for k in ("bytes", "sha256")}, "fixture-pin")
        inputs[name] = data
    return reference, inputs


def event_proof(mode, actual, ref):
    # Recheck the real browser's finite ordered receipt independently of
    # JS assertions. In particular, wrapper live count after teardown is
    # labeled separately; native count zero is observed before teardown.
    prefix = ["initialize-start", "ready", "native-live-after-ready", "handle-emitted", "native-live-after-open"]
    dispose = ["canceled", "before-close", "close-ack", "native-live-after-close", "retired-before-teardown", "teardown-ack", "closed-facade-count"]
    fresh = prefix + ["published"] + dispose
    events = actual["events"]
    require([e["sequence"] for e in events] == list(range(1, len(events)+1)), "event-sequence")
    per = {n: [e["event"] for e in events if e["attempt"] == n] for n in range(1, 4 if mode == "fresh-repeat" else 3)}
    if mode == "cancel-before-handle":
        require(per == {1: ["initialize-start", "canceled", "ready", "native-live-after-ready",
            "native-live-without-open", "teardown-ack", "closed-facade-count", "late-completion-ignored"], 2: fresh},
            "before-handle-event-order")
    elif mode == "cancel-after-handle":
        require(per == {1: prefix + dispose + ["late-completion-ignored"], 2: fresh}, "after-handle-event-order")
    else:
        require(per == {1:fresh, 2:fresh, 3:fresh}, "fresh-repeat-event-order")
    for e in events:
        stage = e["event"]
        if stage in {"native-live-after-ready", "native-live-without-open", "native-live-after-close"}:
            require(e["actualNativeLive"] == 0, "native-live-zero")
        if stage in {"native-live-after-open", "before-close"}:
            require(e["actualNativeLive"] == 1, "native-live-one")
        if stage in {"close-ack", "teardown-ack"}:
            require(e["result"] == {"kind": "closed"}, "cleanup-result")
        if stage == "closed-facade-count":
            require(e["value"] == 0, "closed-facade")
        if stage == "retired-before-teardown":
            require(e["result"] == {"kind": "refused", "diagnostic": ref["expected"]["foreignOrRetiredHandleDiagnostic"]}, "retired-token")
        if stage == "handle-emitted":
            expected = ref["fixtures"][e["input"]]["expected"]
            require(e["actualKind"] == "opened" and e["read"] == {"metadata": {"documentId": "doc-w",
                "initialRevision": True, "rootCount": 1}, "root": "P1", "blockType": "paragraph",
                "text": expected["text"], "context": expected["freshOpenedContext"]}, "actual-emitted-state")
    def seq(attempt, kind):
        matches = [e["sequence"] for e in events if e["attempt"] == attempt and e["event"] == kind]
        require(len(matches) == 1, "event-order-cardinality")
        return matches[0]
    if mode != "fresh-repeat":
        require(seq(1, "canceled") < seq(2, "published") < seq(1, "late-completion-ignored") < seq(2, "canceled"),
                "late-completion-interleave")
        require(actual["currentTextAfterLateCompletion"] == "new" and actual["sameCurrentHandleAndLineage"] and
                actual["freshBefore"] == actual["freshAfter"] and actual["oldCompletion"] == "canceled" and not actual["oldPublished"],
                "late-publication-refusal")
        if mode == "cancel-before-handle":
            require(seq(2, "published") < seq(1,"ready") and actual["canceledOpenCount"] == 0, "late-ready-order")
        else:
            require(seq(1,"handle-emitted") < seq(1,"canceled") < seq(1,"teardown-ack") < seq(2,"published") and
                    actual["canceledOpenCount"] == 1 and actual["canceledNativeLiveAfterClose"] == 0 and actual["distinctOwnerAuthority"],
                    "cancel-emitted-handle-order")
            for result in ("foreign","retired"):
                require(actual[result] == {"kind":"refused","diagnostic":ref["expected"]["foreignOrRetiredHandleDiagnostic"]}, "foreign-token")
    else:
        require(seq(1,"teardown-ack") < seq(2,"initialize-start") and seq(2,"teardown-ack") < seq(3,"initialize-start") and
                actual["closedAttempts"] == 3 and actual["distinctHandlesAndLineages"], "fresh-repeat")
    kinds = Counter(e["event"] for e in events)
    ready, opened = ((2,1) if mode == "cancel-before-handle" else (2,2) if mode == "cancel-after-handle" else (3,3))
    require(kinds["ready"] == kinds["teardown-ack"] == actual["actualReadyBindings"] == actual["actualTeardownAcks"] == ready and
            kinds["handle-emitted"] == kinds["close-ack"] == actual["actualOpenedHandles"] == actual["actualCloseAcks"] == opened and
            actual["currentSlotEmpty"], "actual-resource-ledger")


def browser_case(browser, mode, approved, artifacts, reference, inputs):
    html = b'<!doctype html><meta charset="utf-8"><title>Actual WASM initialization cancellation</title><script type="module" src="/fixture.mjs"></script>'
    fixture = source_bytes(PROCEDURES[0])
    cleanup = source_bytes("tests/browser/wasm/initialize-cancel-cleanup.mjs")
    roles = {"/": (html, "text/html"), "/fixture.mjs": (fixture, "text/javascript"), "/cleanup.mjs": (cleanup, "text/javascript"),
             "/dist/solace-bootstrap.mjs": (artifacts["solace-bootstrap.mjs"], "text/javascript")}
    attempts = 3 if mode == "fresh-repeat" else 2
    for attempt in range(1, attempts+1):
        for rel in SERVED:
            mime = "application/wasm" if rel.endswith(".wasm") else "application/json" if rel.endswith(".json") else "text/javascript"
            roles[f"/attempt/{attempt}/dist/{rel}"] = (artifacts[rel], mime)
    gate_path = "/attempt/1/dist/generated/solace_wasm_bg.wasm"
    arrived, release = threading.Event(), threading.Event()
    gate_events, served = [], []
    mutex = threading.Lock()
    def gate_event(event):
        with mutex:
            gate_events.append({"sequence":len(gate_events)+1, "event":event})

    class Handler(BaseHTTPRequestHandler):
        def log_message(self,*_): pass
        def do_GET(self):
            status = 200
            if mode == "cancel-before-handle" and self.path == gate_path:
                gate_event("actual-wasm-request-blocked"); arrived.set()
                if not release.wait(35):
                    status,body,mime=503,b"gate timeout","text/plain"
                else:
                    gate_event("actual-wasm-response-released")
                    body,mime=roles[self.path]
            elif mode == "cancel-before-handle" and self.path == "/control/arrived":
                ok=arrived.wait(35)
                status,body,mime=(200,b"arrived","text/plain") if ok else (503,b"gate timeout","text/plain")
                if ok: gate_event("arrival-observed")
            elif mode == "cancel-before-handle" and self.path == "/control/release":
                gate_event("host-release-command"); release.set(); body,mime=b"released","text/plain"
            elif self.path in roles:
                body,mime=roles[self.path]
            else:
                status,body,mime=404,b"unlisted path","text/plain"
            with mutex: served.append({"path":self.path,"status":status,"mime":mime,**pin(body)})
            self.send_response(status); self.send_header("Content-Type",mime)
            self.send_header("Content-Length",str(len(body)));self.send_header("Cache-Control","no-store")
            self.send_header("Cross-Origin-Opener-Policy","same-origin")
            self.send_header("Cross-Origin-Embedder-Policy","require-corp")
            self.end_headers();self.wfile.write(body)

    server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
    thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
    origin=f"http://127.0.0.1:{server.server_address[1]}"
    requests,errors,console=[],[],[]
    try:
        context=browser.new_context()
        try:
            local=lambda url: url.startswith((origin+"/","blob:"+origin+"/"))
            context.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
            page=context.new_page()
            page.on("request",lambda request:requests.append(request.url))
            page.on("pageerror",lambda error:errors.append(type(error).__name__))
            page.on("console",lambda item:console.append(item.type))
            page.goto(origin+"/",wait_until="load",timeout=30000)
            page.wait_for_function("typeof window.runInitializeCancel === 'function'",timeout=30000)
            require(page.evaluate("crossOriginIsolated"),"browser-isolation")
            actual=page.evaluate("arg=>window.runInitializeCancel(arg)",{"mode":mode,"approved":approved,"reference":reference,
                "encodedInputs":{k:base64.b64encode(v).decode() for k,v in inputs.items()}})
        finally:
            release.set();context.close()
    finally:
        release.set();server.shutdown();server.server_close();thread.join(timeout=3)
    require(all(local(url) for url in requests) and not errors and not console,"browser-errors-or-nonlocal")
    expected=set(roles)
    if mode == "cancel-before-handle":
        expected|={"/control/arrived","/control/release"}
        require([e["event"] for e in gate_events]==["actual-wasm-request-blocked","arrival-observed","host-release-command",
            "actual-wasm-response-released"],"actual-http-gate-order")
    else: require(not gate_events,"unexpected-http-gate")
    paths=[url[len(origin):] for url in requests if url.startswith(origin+"/")]
    require(Counter(paths)==Counter({p:1 for p in expected}) and Counter(row["path"] for row in served)==Counter(paths),
            "request-inventory")
    require(all(row["status"]==200 for row in served),"http-status")
    for row in served:
        if row["path"] in roles:
            body,mime=roles[row["path"]]
            require(row["mime"]==mime and {k:row[k] for k in ("bytes","sha256")}==pin(body),"http-identity")
    event_proof(mode,actual,reference)
    return {"case":mode,"allRequestsLocal":True,"requestCounts":dict(Counter(paths)),"actualHttp":served,
        "actualHttpGateEvents":gate_events,"console":console,"pageErrorCount":0,"actual":actual}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("producer-root","artifact-build","browser-executable","receipt-dir"):
        parser.add_argument("--"+name,type=Path,required=True)
    a=parser.parse_args()
    out,producer,build=a.receipt_dir.resolve(),a.producer_root.resolve(),a.artifact_build.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT) and
            all(not out.is_relative_to(p) and not p.is_relative_to(out) for p in (producer,build)), "fresh-external-receipt-dir")
    out.mkdir()
    receipt={"schema":"solace.wasm013-initialize-cancel-receipt.v1","actualStatus":"Not run","productStatus":"Not run",
        "scope":"Real ordinary known-only ABI5 binding lifecycle; test-only caller publication/cancellation owner, not a new product API",
        "browserExecuted":False,"observations":[]}
    def seal():
        (out/"browser-run-receipt.json").write_text(json.dumps(receipt,indent=2,allow_nan=False)+"\n")
    if not __debug__:
        receipt["failureCode"]="optimized-python-refused";seal();return 4
    try:
        source,later=admitted_sources(producer)
        approved,identity,artifacts=P.verified_artifact(build,source)
        reference,inputs=fixture_bank()
        procedures=[{"path":p,**pin(source_bytes(p))} for p in PROCEDURES]
        binary=a.browser_executable.resolve()
        require(pin(P.read_exact(binary,300*1024*1024))["sha256"]==BROWSER and
                importlib.metadata.version("playwright")=="1.62.0","browser-prerequisite")
        receipt.update({"producer":identity,"consumerSource":later,"fixtureId":reference["fixtureId"],"fixtureRevision":1,
            "fixtureManifestSha256":REF_SHA,"inputPins":{k:pin(v) for k,v in inputs.items()},
            "procedurePins":procedures,"browserSha256":BROWSER,"playwrightVersion":"1.62.0"})
        home,cache=out/"browser-home",out/"browser-cache";home.mkdir();cache.mkdir()
        os.environ.update(HOME=str(home),XDG_CACHE_HOME=str(cache))
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            browser=pw.chromium.launch(executable_path=str(binary),headless=True,chromium_sandbox=True,timeout=60000,
                args=["--enable-automation"])
            try:
                args=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args),
                        "sandbox-browser")
                receipt.update({"browserExecuted":True,"browserVersion":browser.version,"sandboxActualArgsVerified":True})
                for mode in MODES:
                    receipt["observations"].append(browser_case(browser,mode,approved,artifacts,reference,inputs))
            finally: browser.close()
        require(admitted_sources(producer)==(source,later) and P.verified_artifact(build,source)[1]==identity and
                procedures==[{"path":p,**pin(source_bytes(p))} for p in PROCEDURES],"post-source-identity")
        receipt.update({"identityUnchanged":True,"actualStatus":"Pass",
            "productStatus":"Pass scoped actual ordinary binding cancellation and cleanup, with explicit test caller ownership"})
        seal();return 0
    except Exception as error:
        receipt["actualStatus"]="Fail" if receipt["browserExecuted"] else "Not run"
        receipt["failureClass"]=type(error).__name__
        receipt["failureCode"]=str(error) if isinstance(error,(P.Refusal,P.V.Refusal)) and re.fullmatch(r"[a-z0-9-]{1,128}",str(error)) else "prerequisite-or-runtime-unavailable"
        # Only expose a finite original fixture assertion, not raw private
        # paths, arbitrary runtime exception strings or browser contents.
        detail=re.search(r"cancel-fixture:([a-zA-Z0-9-]{1,90})",str(error))
        if detail:receipt["fixtureAssertion"]=detail.group(1)
        seal();return 4


if __name__=="__main__":
    raise SystemExit(main())
