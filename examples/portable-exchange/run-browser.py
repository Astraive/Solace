"""Run the standalone example with actual verified ordinary ABI5 in sandboxed Chromium.
Only allowlisted loopback static bytes are served, not a Solace account/server.
"""
import argparse
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import threading
import subprocess

from common import (HERE, ROOT, FILES, Refusal, admitted_inputs, current_source,
                    fresh_receipt_dir, pin, read_bounded, require, write_receipt)

SCOPE = "wasm007-explicit-exchange-v1"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
HTML = (b'<!doctype html><meta charset="utf-8"><title>Solace portable exchange example</title>'
        b'<script type="module">import {runPortableExchange} from "/example/browser.mjs";'
        b'window.runPortableExchange=runPortableExchange;</script>')
SPEC = importlib.util.spec_from_file_location("solace_artifact_verifier",
                                             ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)


def artifact_identity(root, approved_path, producer_path, source):
    plan = V.plan_for_scope(SCOPE)
    proof = V.verify(root, approved_path, plan)
    raw = V.bounded_file(approved_path, V.MAX_METADATA * 2)
    approved = V.exact_json(raw, V.MAX_METADATA * 2)
    manifest = approved["manifest"]
    product_inputs = manifest["buildInputs"]
    product = source["productSource"]
    require(proof["status"] == "Pass" and proof["sourceRevision"] ==
            product_inputs["sourceRevision"] == product["revision"] and
            product_inputs["sourceTree"] == product["tree"], "approved-product-source")
    keys = {"Cargo.lock": "cargoLockSha256", "bun.lock": "bunLockSha256",
            "rust-toolchain.toml": "rustToolchainConfigSha256"}
    require(all(product_inputs[key] == source["rootPins"][name]["sha256"]
                for name, key in keys.items()), "artifact-lock-inputs")
    flags = product_inputs["cargoFlags"]
    require("--release" in flags and "--features" not in flags and manifest["abiRevision"] == 5 and
            manifest["scope"] == SCOPE, "ordinary-product-artifact")
    declarations = V.bounded_file(V.safe_file(root, plan["artifactPaths"]["generated-js-types"]), 131072)
    require(b"run_sealed_parity_fixture_v1" not in declarations and b"parity_fixture_build_metadata" not in declarations,
            "sealed-feature-not-ordinary")
    producer_raw = read_bounded(producer_path, 65536)
    producer = json.loads(producer_raw)
    require(producer["status"] == "Pass" and producer["browserRuntimeStatus"] == "Not run" and
            producer["sourceRevision"] == product["revision"] and producer["sourceTree"] == product["tree"] and
            producer["buildPairId"] == proof["buildPairId"] and producer["manifestSha256"] == proof["manifestSha256"] and
            producer["expectedRecordSha256"] == pin(raw)["sha256"] and len(producer["artifacts"]) == 8,
            "producer-approved-identity")
    require([{k: row[k] for k in ("kind", "sizeBytes", "sha256")} for row in producer["artifacts"][:6]]
            == proof["artifacts"], "producer-emitted-role-identity")
    served = {}
    for row in manifest["artifacts"]:
        name = row["path"]
        data = V.bounded_file(V.safe_file(root, name), row["sizeBytes"])
        require(pin(data) == {"bytes": row["sizeBytes"], "sha256": row["sha256"]}, "served-artifact-pin")
        media = ("application/wasm" if name.endswith(".wasm") else
                 "text/javascript" if name.endswith((".js", ".mjs")) else "application/octet-stream")
        served["/dist/" + name] = (data, media)
    manifest_bytes = V.bounded_file(V.safe_file(root, "artifact-manifest.json"), approved["manifestSizeBytes"])
    require(pin(manifest_bytes) == {"bytes": approved["manifestSizeBytes"], "sha256": approved["manifestSha256"]},
            "served-manifest-pin")
    served["/dist/artifact-manifest.json"] = (manifest_bytes, "application/json")
    return approved, served, {"productSource": product, "scope": SCOPE, "buildPairId": proof["buildPairId"],
                              "manifestSha256": proof["manifestSha256"], "approvedRecord": pin(raw),
                              "originalProducerReceipt": pin(producer_raw), "producerArtifacts": producer["artifacts"],
                              "servedRoles": proof["artifacts"], "cargoFlags": flags}


def validate_observation(actual, declared, values):
    expected = declared["expected"]
    require((actual["initial"]["revision"], actual["edited"]["revision"], actual["fresh"]["revision"]) ==
            (expected["baseRevision"], expected["editedRevision"], expected["freshRevision"]) and
            actual["initial"]["stamp"] == actual["edited"]["stamp"] == "1" and actual["fresh"]["stamp"] == "2" and
            actual["distinctFreshLineage"] is True and actual["caret"] == expected["selection"], "actual-revisions-caret")
    require(actual["affectedIds"] == expected["affectedIds"] and actual["rootListChanged"] is False and
            [(r["kind"], r["id"], r["parent"], r["index"], r["block"]["type"], r["block"]["text"])
             for r in actual["actualOrderedInserts"]] == [
                ("Insert", "G3", "G1", 1, "group", ""), ("Insert", "P3", "G3", 0, "paragraph", "solar ink")],
            "actual-ordered-records")
    patch = bytes.fromhex(actual["patchHex"])
    require(pin(patch) == expected["compact"], "actual-compact-digest")
    edited, reimported = (bytes.fromhex(actual[key]) for key in ("editedHex", "reimportedHex"))
    require(edited == reimported == values["expected"], "actual-canonical-export")
    unsupported = {**expected["unsupported"], "hostAdmission": "not-admitted",
                   "diagnostic": {"code": "portable-rejected", **expected["unsupported"]["diagnostic"]}}
    require(actual["unsupported"] == unsupported and actual["unsupportedPending"] is None and
            actual["warning"] == expected["warning"] and all(actual[k] is True for k in
            ("sourcePreserved", "unsupportedPreserved", "originalRetained", "freshRetained")),
            "unsupported-preview-preservation")
    require(actual["knownPreview"]["outcome"] == "validated-compatible" and
            actual["knownPreview"]["coverage"] == "complete" and
            actual["knownPreview"]["hostAdmission"] == "known-pending" and
            [actual[k] for k in ("liveBefore", "beforeAccept", "liveBeforeRefusal", "liveAfterRefusal",
                                "afterCloseFresh", "afterTeardown")] == [0, 1, 2, 2, 1, 0],
            "actual-preview-accept-lifecycle")
    return {"edited.solace.json": edited, "reimported.solace.json": reimported, "actual-patch.scp1": patch}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root", "approved-record", "producer-receipt", "browser-executable", "receipt-dir"):
        parser.add_argument("--" + name, required=True, type=Path)
    a = parser.parse_args()
    out = fresh_receipt_dir(a.receipt_dir, (a.artifact_root,))
    receipt = {"schema": "solace.codec011-browser-standalone.v1", "actualStatus": "Not run",
               "scope": "Fixed original synthetic known-only ordinary ABI5 source embedding; no installed SDK/server/history.",
               "browserExecuted": False}
    status, result = "Not run", 4
    try:
        require(__debug__, "optimized-python-refused")
        declared, inputs, fixture_pin = admitted_inputs()
        before = current_source(declared["productSource"])
        approved, served, identity = artifact_identity(a.artifact_root.resolve(), a.approved_record.resolve(),
                                                       a.producer_receipt.resolve(), before)
        browser = a.browser_executable.resolve()
        require(pin(read_bounded(browser, 512 * 1024 * 1024))["sha256"] == BROWSER_SHA and
                importlib.metadata.version("playwright") == "1.62.0", "verified-browser-prerequisite")
        receipt.update(source=before, artifact=identity, fixtureManifest=fixture_pin,
                       inputPins={name: pin(data) for name, data in inputs.items()},
                       browserSha256=BROWSER_SHA, playwrightVersion="1.62.0")
        served["/"] = (HTML, "text/html; charset=utf-8")
        served["/example/browser.mjs"] = (read_bounded(HERE / "browser.mjs", 131072), "text/javascript")
        for key, name in FILES.items():
            served["/example/" + name] = (inputs[key], "application/octet-stream")
        requested = []
        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_): pass
            def do_GET(self):
                if self.path not in served:
                    self.send_error(404)
                    return
                data, media = served[self.path]
                requested.append(self.path)
                self.send_response(200)
                self.send_header("Content-Type", media)
                self.send_header("Content-Length", str(len(data)))
                self.send_header("Cache-Control", "no-store")
                self.send_header("Cross-Origin-Opener-Policy", "same-origin")
                self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
                self.end_headers()
                self.wfile.write(data)
        home, cache = out / "home", out / "xdg-cache"
        home.mkdir(); cache.mkdir()
        os.environ.update(HOME=str(home), XDG_CACHE_HOME=str(cache))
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
                    args = loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(loaded.version == "156.0.8078.159" and
                            not any("--no-sandbox" in item or "--disable-setuid-sandbox" in item for item in args),
                            "actual-sandbox-or-version")
                    receipt.update(browserExecuted=True, browserVersion=loaded.version, sandboxActualArgsVerified=True)
                    status, result = "Fail", 1
                    context = loaded.new_context()
                    def local(url):
                        return url.startswith(origin + "/") and url[len(origin):] in served or url.startswith("blob:" + origin + "/")
                    try:
                        context.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = context.new_page()
                        page.on("pageerror", lambda error: errors.append(type(error).__name__))
                        page.on("console", lambda message: console.append(message.type))
                        page.on("request", lambda request: requests.append(request.url))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.wait_for_function("typeof window.runPortableExchange === 'function'", timeout=30000)
                        actual = page.evaluate("arg=>window.runPortableExchange(arg)",
                                              {"approvedRecord": approved, "fixturePins": declared})
                        actual_bytes = V.canonical(actual)
                        require(0 < len(actual_bytes) <= 65536, "bounded-actual-observation")
                        (out / "actual-observation.json").write_bytes(actual_bytes)
                        receipt["actualObservation"] = pin(actual_bytes)
                        receipt.update(allRequestsLocal=all(local(url) for url in requests), pageErrorCount=len(errors),
                                       consoleCount=len(console), actualLocalRoutes=sorted(set(requested)))
                        require(requests and receipt["allRequestsLocal"] and not errors and not console, "browser-local-runtime-errors")
                        outputs = validate_observation(actual, declared, inputs)
                        export = out / "export"; export.mkdir()
                        for name, data in outputs.items():
                            with (export / name).open("xb") as stream:
                                stream.write(data)
                        receipt["actualExports"] = {name: pin(data) for name, data in outputs.items()}
                        receipt["actualWarning"] = actual["warning"]
                    finally:
                        context.close()
                finally:
                    loaded.close()
        finally:
            server.shutdown(); server.server_close(); thread.join(timeout=5)
        after = current_source(declared["productSource"])
        require(after == before and admitted_inputs()[1] == inputs and
                artifact_identity(a.artifact_root.resolve(), a.approved_record.resolve(),
                                  a.producer_receipt.resolve(), after)[2] == identity, "source-input-artifact-changed")
        receipt.update(sourceInputsArtifactUnchanged=True, accountOrSolaceServerRequired=False)
        status, result = "Pass", 0
    except Exception as err:
        receipt["failureCode"] = (str(err) if isinstance(err, Refusal) else
                                  "browser-consumer-failed" if status == "Fail" else "browser-prerequisite-unavailable")
        receipt["observedFailureType"] = type(err).__name__
        # Private local diagnostic only; never copy user paths or loopback
        # identifiers into the public evidence projection.
        (out / "private-diagnostic.txt").write_text(str(err)[:16384])
    receipt["actualStatus"] = status
    write_receipt(out / "browser-receipt.json", receipt)
    if status == "Pass":
        print(json.dumps({"actualStatus": status, "actualExports": receipt["actualExports"],
                          "warning": receipt["actualWarning"]}, indent=2))
    else:
        print(status, receipt.get("failureCode", "unavailable"))
    return result


if __name__ == "__main__":
    raise SystemExit(main())
