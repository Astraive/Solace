"""Actual private SDK-007 portable exchange fixture against exact ordinary ABI5.

Serves only admitted original fixture, built SDK document I/O test bundle and verified
actual artifact bytes over loopback. No product server or real user data.
"""
from __future__ import annotations

import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import sys
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FIXTURE = ROOT / "tests/fixtures/sdk/document-io-v1/independent-expectation-v1.json"
ADMISSION = ROOT / "tests/fixtures/sdk/document-io-v1/browser-admission-v1.json"
FIXTURE_SHA = "33a73c7a61c718563fabd2cc2494deafdff98d884f0dcd2dba0a618789247772"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
INPUTS = {
    "initial": "tests/fixtures/codec/round-trip-v1/known/nested-canonical.json",
    "edited": "tests/fixtures/sdk/document-io-v1/nested-after-edit.json",
    "unsupported": "tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json",
    "opaque": "tests/fixtures/codec/import-preview-v1/qa-independent/opaque-nested-noncanonical-input.json",
    "bank": "tests/fixtures/sdk/document-io-v1/independent-expectation-v1.json",
}
PROCEDURES = (
    "tests/browser/sdk/document-io-fixture.ts", "tests/browser/sdk/tsconfig.document-io.json",
    "tests/browser/sdk/tsconfig.json", "tests/browser/sdk/run-document-io-browser.py",
    "tests/fixtures/sdk/document-io-v1/browser-admission-v1.json",
    "packages/sdk/src/index.ts", "packages/sdk/src/session.ts", "packages/sdk/src/commands.ts",
    "packages/sdk/src/changes.ts", "packages/sdk/src/document-io.ts", "packages/sdk/test/document-io.test.ts",
    "packages/sdk/test/document-io-owner.test.ts", "tests/fixtures/sdk/document-io-v1/owner-scope-expectations-v1.json",
    "packages/sdk/tsconfig.json", "packages/sdk/package.json", "packages/sdk/scripts/check-headless.ts",
)
# Existing accepted verifier; no copy or weakening of actual product source
# and exact artifact admission. The producer must be reviewed and recorded.
sys.path.insert(0, str(ROOT / "examples/portable-exchange"))
from common import Refusal, require, pin, read_bounded, fresh_receipt_dir, current_source, git, write_receipt
spec = importlib.util.spec_from_file_location("portable_artifact_identity", ROOT / "examples/portable-exchange/run-browser.py")
require(spec is not None and spec.loader is not None, "artifact-verifier-unavailable")
example = importlib.util.module_from_spec(spec)
spec.loader.exec_module(example)

HTML = (b'<!doctype html><meta charset="utf-8"><title>SDK document exchange fixture</title>'
        b'<script type="module">import {runSdkDocumentIO} from "/sdk-document-io.mjs";'
        b'window.runSdkDocumentIO=runSdkDocumentIO;</script>')


def admitted():
    data = read_bounded(FIXTURE, 32768)
    require(pin(data)["sha256"] == FIXTURE_SHA, "fixture-admission-digest")
    fixture = json.loads(data)
    require(fixture["schema"] == "solace.qa.sdk007-portable-document-io-independent-v1" and
            fixture["fixtureId"] == "sdk007-nested-unicode-one-keystroke@1", "fixture-schema")
    historical = fixture["reviewSource"]
    require(git("rev-parse", historical["revision"] + "^{tree}").decode().strip() ==
            historical["tree"], "fixture-original-tree")
    for row in historical["sourcePins"]:
        require(pin(git("show", historical["revision"] + ":" + row["path"])) ==
                {k: row[k] for k in ("bytes", "sha256")}, "fixture-original-source-pin")
    # This exact tracked admission is deliberately absent during isolated
    # preparation. It must name the accepted, reviewed actual producer source
    # before the browser lane is eligible; never guess a source revision.
    require(ADMISSION.is_file() and not ADMISSION.is_symlink(), "current-product-admission-missing")
    admission_raw = read_bounded(ADMISSION, 32768)
    admission = json.loads(admission_raw)
    require(admission["schema"] == "solace.sdk007-browser-admission.v1" and
            admission["fixtureSha256"] == FIXTURE_SHA and
            admission["scope"] == "wasm007-explicit-exchange-v1" and admission["abiRevision"] == 5,
            "current-product-admission-shape")
    product = admission["productSource"]
    source = current_source(product)
    source["sdkProcedurePins"] = {path:pin(read_bounded(ROOT/path,262144)) for path in PROCEDURES}
    records = {
        "initial":fixture["N0"], "edited":fixture["Nplus"],
        "unsupported":fixture["previousActualContrastExpectations"]["badVersion"]["input"],
        "opaque":fixture["previousActualContrastExpectations"]["opaque"]["input"],
        "bank":pin(data),
    }
    inputs = {}
    for name,path in INPUTS.items():
        wanted = {k:records[name][k] for k in ("bytes","sha256")}
        value = read_bounded(ROOT/path,32768)
        require(pin(value)==wanted, "fixture-input-digest")
        inputs[name]=value
    require(inputs["edited"] == fixture["Nplus"]["canonicalUtf8Exact"].encode("utf-8"),
            "exact-independent-edited-portable")
    fixture["inputs"] = {name:pin(value) for name,value in inputs.items()}
    return fixture,inputs,source,{"bank":pin(data),"currentAdmission":pin(admission_raw)}


def exact_artifact(args, source):
    approved, served, identity = example.artifact_identity(
        args.artifact_root.resolve(), args.approved_record.resolve(), args.producer_receipt.resolve(), source)
    product_dir = args.artifact_root.resolve().parent
    for row in identity["producerArtifacts"]:
        path = product_dir / row["path"]
        require(path.resolve().is_relative_to(product_dir) and pin(read_bounded(path, row["sizeBytes"])) ==
                {"bytes": row["sizeBytes"], "sha256": row["sha256"]}, "actual-producer-role-bytes")
    return approved, served, identity


def run_tool(out, label, args, env):
    result = subprocess.run(args, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
    log = out / (label + ".log")
    log.write_bytes(result.stdout)
    return {"id": label, "exitCode": result.returncode, "log": pin(result.stdout)}


def validate(actual, fixture, values):
    c=actual["initialContext"];e=actual["editContext"];f=actual["freshContext"]
    require(c=={"documentId":fixture["identity"]["documentId"],"lineageId":"1","revision":"0"} and
            e=={**c,"revision":"1"} and f=={**c,"lineageId":"2"} and actual["distinctFreshLineage"],
            "actual-lineage-revision")
    before={"snapshots":1,"exports":0,"previews":0,"accepts":0,"cancels":0,"invokes":0,
            "opens":1,"closes":0,"detaches":0,"adoptions":1,"carries":0}
    edited={**before,"invokes":1,"carries":1}
    explicit={**edited,"snapshots":2,"exports":1,"adoptions":2}
    negative={**explicit,"previews":1,"cancels":1}
    after={**negative,"previews":3,"exports":2}
    final={**after,"snapshots":3,"exports":3,"previews":4,"accepts":1,"opens":2,
           "closes":2,"detaches":2,"adoptions":3}
    require(actual["beforeEdit"]==before and actual["afterEdit"]==edited and
            actual["afterExplicit"]==explicit and actual["beforeNegative"]==negative and
            actual["afterNegative"]==after and actual["finalLedger"]==final,
            "actual-call-ledger-no-ordinary-capture")
    require(actual["events"]==["snapshot","delta","snapshot"] and
            actual["actualCompact"]==fixture["Nplus"]["typedExpectedCompact"],"actual-one-delta")
    frames=fixture["wireExpectations"]["frames"]
    outputs={}
    for name,key in (("command.sdp1","append_P1_stamp1_base0_SDP1"),("compact.scp1","append_P1_stamp1_base0_r1_SCP1_predicted")):
        field="commandHex" if name.endswith("sdp1") else "compactHex"
        data=bytes.fromhex(actual[field]);row=frames[key]
        require(pin(data)=={k:row[k] for k in ("bytes","sha256")} and data.hex()==row["hex"],"actual-independent-wire")
        outputs[name]=data
    snapshots=actual["snapshots"]
    require(len(snapshots)==3,"actual-snapshot-count")
    for index,(name,key) in enumerate((("initial.sps1","N0_stamp1_r0"),("edited.sps1","Nplus_stamp1_r1"),("fresh.sps1","Nplus_stamp2_r0"))):
        row=frames[key];observed=snapshots[index];data=bytes.fromhex(observed["bytesHex"])
        require(pin(data)=={k:row[k] for k in ("bytes","sha256")} and data.hex()==row["hex"],"actual-independent-snapshot")
        expected_stamp="2" if index==2 else "1"
        expected_revision="1" if index==1 else "0"
        require(observed["context"]["stamp"]==expected_stamp and observed["context"]["revision"]==expected_revision,
                "actual-snapshot-context")
        outputs[name]=data
    for name,field in (("exported.solace.json","exportedHex"),("after-negative.solace.json","afterNegativeHex"),("fresh.solace.json","freshExportHex")):
        data=bytes.fromhex(actual[field]);require(data==values["edited"],"actual-canonical-portable")
        outputs[name]=data
    require(actual["unsupported"]=={"assessment":fixture["previousActualContrastExpectations"]["badVersion"]["expectedOriginalAbi5Summary"],
            "lossDisposition":"not-assessed"} and
            actual["opaque"]=={"assessment":fixture["previousActualContrastExpectations"]["opaque"]["expectedOriginalAbi5Summary"],
            "lossDisposition":"opaque-preserved-inspection-only"}, "actual-typed-negative-reports")
    known=actual["knownPreview"]
    requires=fixture["previousActualContrastExpectations"]["knownPreview"]
    assessment=known["assessment"]
    require(known["lossDisposition"]=="none" and all(assessment[k]==requires[k] for k in
            ("outcome","coverage","hostAdmission","digestStatus","findingCount","diagnostic","reportLimit","sourceByteLength"))
            and all(assessment["identity"][k]==v for k,v in requires["identityFeatureCounts"].items()),
            "actual-complete-known-preview")
    require(actual["sourcePreserved"] and actual["oldProjectionUnchanged"] and actual["liveAfterClose"]==0,
            "actual-atomic-no-replacement")
    return outputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root", "approved-record", "producer-receipt", "browser-executable", "bun-bin", "receipt-dir"):
        parser.add_argument("--" + name, required=True, type=Path)
    args = parser.parse_args()
    out = fresh_receipt_dir(args.receipt_dir, (args.artifact_root,))
    receipt = {"schema": "solace.sdk007-browser-document-io-receipt.v1",
               "scope": "Actual scoped SDK document I/O with test-only ordinary ABI5 port",
               "actualStatus": "Not run", "browserExecuted": False}
    status, result = "Not run", 4
    try:
        require(__debug__, "optimized-python-refused")
        fixture, inputs, source, fixture_pin = admitted()
        approved, served, artifact = exact_artifact(args, source)
        browser = args.browser_executable.resolve()
        bun = args.bun_bin.resolve()
        require(pin(read_bounded(browser, 512 * 1024 * 1024))["sha256"] == BROWSER_SHA and
                importlib.metadata.version("playwright") == "1.62.0", "verified-browser-prerequisite")
        require(pin(read_bounded(bun, 256 * 1024 * 1024))["sha256"] == BUN_SHA, "verified-bun-prerequisite")
        home, cache = out / "home", out / "xdg-cache"
        home.mkdir(); cache.mkdir()
        os.environ.update(HOME=str(home), XDG_CACHE_HOME=str(cache))
        env = {"HOME": str(home), "XDG_CACHE_HOME": str(cache), "PATH": str(bun.parent) + ":/usr/bin:/bin",
               "CI": "1", "NO_COLOR": "1", "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null"}
        bundle = out / "sdk-document-io.mjs"
        steps = []
        for label, argv in (
            ("typed-host-check", [str(bun), "check", "--no-script", "-p", "tests/browser/sdk/tsconfig.document-io.json"]),
            ("sdk-fixture-bundle", [str(bun), "build", "tests/browser/sdk/document-io-fixture.ts", "--target=browser",
                                   "--format=esm", "--packages=external", "--outfile", str(bundle)]),
        ):
            step = run_tool(out, label, argv, env)
            steps.append(step); receipt["buildSteps"] = steps
            require(step["exitCode"] == 0, "sdk-browser-bundle-failed")
        bundle_bytes = read_bounded(bundle, 262144)
        receipt.update(source=source, artifact=artifact, fixtureManifest=fixture_pin,
                       inputPins={name: pin(data) for name, data in inputs.items()},
                       bundle=pin(bundle_bytes), browserSha256=BROWSER_SHA, bunSha256=BUN_SHA,
                       playwrightVersion="1.62.0")
        served["/"] = (HTML, "text/html; charset=utf-8")
        served["/sdk-document-io.mjs"] = (bundle_bytes, "text/javascript")
        for key, body in inputs.items():
            served["/input/" + key] = (body, "application/octet-stream")
        requested = []

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass
            def do_GET(self):
                if self.path not in served:
                    self.send_error(404)
                    return
                data, media = served[self.path]
                requested.append(self.path)
                self.send_response(200)
                for key, value in (("Content-Type", media), ("Content-Length", str(len(data))),
                                   ("Cache-Control", "no-store"), ("Cross-Origin-Opener-Policy", "same-origin"),
                                   ("Cross-Origin-Embedder-Policy", "require-corp")):
                    self.send_header(key, value)
                self.end_headers()
                self.wfile.write(data)

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        origin = f"http://127.0.0.1:{server.server_address[1]}"
        errors, console, requests = [], [], []
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                loaded = pw.chromium.launch(executable_path=str(browser), headless=True, chromium_sandbox=True,
                                            timeout=60000, args=["--enable-automation"])
                try:
                    actual_args = loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(loaded.version == "156.0.8078.159" and not any("--no-sandbox" in x or
                            "--disable-setuid-sandbox" in x for x in actual_args), "actual-sandbox-or-version")
                    receipt.update(browserExecuted=True, browserVersion=loaded.version, sandboxActualArgsVerified=True)
                    status, result = "Fail", 1
                    context = loaded.new_context()
                    def local(url):
                        return (url.startswith(origin + "/") and url[len(origin):] in served
                                or url.startswith("blob:" + origin + "/"))
                    try:
                        context.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = context.new_page()
                        page.on("pageerror", lambda error: errors.append(type(error).__name__))
                        page.on("console", lambda message: console.append(message.type))
                        page.on("request", lambda request: requests.append(request.url))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.wait_for_function("typeof window.runSdkDocumentIO === 'function'", timeout=30000)
                        actual = page.evaluate("arg=>window.runSdkDocumentIO(arg)", {
                            "approvedRecord": approved,
                            "inputs": {name: {k: fixture["inputs"][name][k] for k in ("bytes", "sha256")} for name in INPUTS},
                        })
                        actual_bytes = example.V.canonical(actual)
                        require(0 < len(actual_bytes) <= 65536, "actual-observation-bound")
                        (out / "actual-observation.json").write_bytes(actual_bytes)
                        receipt["actualObservation"] = pin(actual_bytes)
                        receipt.update(allRequestsLocal=all(local(url) for url in requests),
                                       pageErrorCount=len(errors), consoleCount=len(console),
                                       servedRoutes=sorted(set(requested)))
                        require(requests and receipt["allRequestsLocal"] and not errors and not console, "actual-local-runtime-errors")
                        outputs = validate(actual, fixture, inputs)
                        export = out / "export"; export.mkdir()
                        for name, data in outputs.items():
                            (export / name).write_bytes(data)
                        receipt["actualExports"] = {name: pin(data) for name, data in outputs.items()}
                        receipt["actualCalls"] = actual["finalLedger"]
                        receipt["beforeEdit"] = actual["beforeEdit"]
                        receipt["afterEdit"] = actual["afterEdit"]
                        receipt["actualSnapshotCount"] = len(actual["snapshots"])
                        receipt["authoritativeBrowserHistory"] = "Not exposed"
                        receipt["sdkProjectionInstalled"] = True
                    finally:
                        context.close()
                finally:
                    loaded.close()
        finally:
            server.shutdown(); server.server_close(); thread.join(timeout=5)
        _, final_inputs, final_source, final_pin = admitted()
        require(final_inputs == inputs and final_pin == fixture_pin and final_source == source and
                exact_artifact(args, source)[2] == artifact, "source-input-artifact-changed")
        receipt["sourceInputsArtifactUnchanged"] = True
        status, result = "Pass", 0
    except Exception as error:
        receipt["failureCode"] = str(error) if isinstance(error, Refusal) else (
            "actual-browser-assertion" if status == "Fail" else "browser-prerequisite-unavailable")
        receipt["observedFailureType"] = type(error).__name__
        (out / "private-diagnostic.txt").write_text(str(error)[:16384])
    receipt["actualStatus"] = status
    write_receipt(out / "browser-receipt.json", receipt)
    print(json.dumps({"actualStatus": status, "browserExecuted": receipt["browserExecuted"],
                      "reason": receipt.get("failureCode"), "actualCalls": receipt.get("actualCalls")}))
    return result


if __name__ == "__main__":
    raise SystemExit(main())
