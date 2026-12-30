"""Actual private SDK-004 typed command test against exact ordinary ABI5.

Serves only admitted original fixture, built SDK test bundle and verified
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
FIXTURE = ROOT / "tests/fixtures/sdk/commands-v1/fixture-v1.json"
FIXTURE_SHA = "31698c6031e02596f7dc2f8cbc64be49a034c697260382366d70c4136dd093e8"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
INPUTS = {
    "seed": "examples/portable-exchange/example.solace.json",
    "command": "examples/portable-exchange/insert-nested.bin",
    "expected": "examples/portable-exchange/expected-edited.solace.json",
    "compact": "examples/portable-exchange/evidence/browser-actual-patch.scp1",
    "lateDuplicate": "tests/fixtures/sdk/commands-v1/failed-nested-duplicate-r1.bin",
}
PROCEDURES = (
    "tests/browser/sdk/commands-fixture.ts", "tests/browser/sdk/tsconfig.json",
    "tests/browser/sdk/run-commands-browser.py", "packages/sdk/src/index.ts",
    "packages/sdk/src/session.ts", "packages/sdk/src/commands.ts",
    "packages/sdk/tsconfig.json", "packages/sdk/package.json",
    "packages/sdk/scripts/check-headless.ts", "packages/sdk/test/commands.test.ts",
)
# Use the accepted independent verifier and ordinary artifact identity gate,
# not a copied or weakened artifact admission algorithm.
sys.path.insert(0, str(ROOT / "examples/portable-exchange"))
from common import Refusal, require, pin, read_bounded, fresh_receipt_dir, current_source, git, write_receipt
spec = importlib.util.spec_from_file_location("portable_artifact_identity", ROOT / "examples/portable-exchange/run-browser.py")
require(spec is not None and spec.loader is not None, "artifact-verifier-unavailable")
example = importlib.util.module_from_spec(spec)
spec.loader.exec_module(example)

HTML = (b'<!doctype html><meta charset="utf-8"><title>SDK typed command fixture</title>'
        b'<script type="module">import {runSdkCommands} from "/sdk-command-fixture.mjs";'
        b'window.runSdkCommands=runSdkCommands;</script>')


def admitted():
    data = read_bounded(FIXTURE, 32768)
    require(pin(data)["sha256"] == FIXTURE_SHA, "fixture-admission-digest")
    fixture = json.loads(data)
    require(fixture["fixtureId"] == "sdk004-nested-command-atomicity" and fixture["fixtureRevision"] == 1
            and fixture["abiRevision"] == 5 and set(fixture["inputs"]) == set(INPUTS), "fixture-schema")
    product = fixture["productSource"]
    # All independently reviewed original pins are bound to the actual
    # accepted product/base tree, not potentially modified consumer files.
    for path, expected in fixture["sourcePins"].items():
        require(pin(git("show", product["revision"] + ":" + path)) == expected, "fixture-original-source-pin")
    values = {}
    for key, path in INPUTS.items():
        record = fixture["inputs"][key]
        require(record["path"] == path and type(record["bytes"]) is int and 0 < record["bytes"] <= 2048,
                "fixture-input-scope")
        body = read_bounded(ROOT / path, record["bytes"])
        require(pin(body) == {k: record[k] for k in ("bytes", "sha256")}, "fixture-input-digest")
        values[key] = body
    source = current_source(product)
    source["sdkProcedurePins"] = {path: pin(read_bounded(ROOT / path, 262144)) for path in PROCEDURES}
    return fixture, values, source, pin(data)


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
    positive = fixture["expected"]["positive"]
    negative = fixture["expected"]["lateDuplicate"]
    require(actual["resultKind"] == "changed" and
            [actual[k]["revision"] for k in ("initial", "afterPositive", "afterReject")] == ["0", "1", "1"],
            "actual-revisions")
    require(actual["afterPositive"] == actual["afterReject"] and
            actual["initial"]["stamp"] == actual["afterPositive"]["stamp"] == "1", "actual-scope-preserved")
    require(actual["acceptedTransition"]["baseRevision"] == "0"
            and actual["acceptedTransition"]["revision"] == "1"
            and actual["afterPositive"] == {**actual["acceptedTransition"], "baseRevision": "1"},
            "actual-transition-versus-current-context")
    require(actual["wireObservations"] == [
        {k: fixture["inputs"][name][k] for k in ("bytes", "sha256")} for name in ("command", "lateDuplicate")
    ], "actual-typed-command-byte-identities")
    patch = bytes.fromhex(actual["patchHex"])
    require(patch == values["compact"], "actual-compact-exact")
    changes = actual["compact"]
    require(changes["affectedIds"] == positive["affectedBlockIds"] and
            changes["rootListChanged"] is False and changes["selection"] ==
            {"kind": "mapped-caret", "endpoint": positive["mappedSelection"]}, "actual-compact-context-selection")
    require([(r["kind"], r["id"], r["parent"], r["index"], r["block"]) for r in changes["records"]] ==
            [("Insert", "G3", "G1", 1, {"type": "group", "headingLevel": 0, "text": "", "markRuns": []}),
             ("Insert", "P3", "G3", 0, {"type": "paragraph", "headingLevel": 0, "text": "solar ink", "markRuns": []})],
            "actual-ordered-compact-records")
    require(actual["stale"] == {"kind": "host-refused", "reason": "wrong-revision"} and
            actual["afterStaleCalls"] == 1 and actual["invokes"] == 2, "actual-no-call-stale-and-one-reject")
    require(actual["rejected"]["kind"] == "rejected" and actual["rejected"]["baseRevision"] == "1" and
            actual["rejected"]["context"]["revision"] == "1" and
            actual["rejected"]["diagnostic"] == negative["browserCoreDiagnostic"], "actual-typed-core-refusal")
    outputs = {name: bytes.fromhex(actual[key]) for name, key in {
        "edited.solace.json": "editedHex", "after-stale.solace.json": "staleHex",
        "after-rejected.solace.json": "rejectedHex"}.items()}
    require(all(data == values["expected"] for data in outputs.values()), "actual-canonical-no-partial-mutation")
    require([actual[k] for k in ("releases", "detached", "hostNotifications", "sdkNotificationCount", "liveAfterClose")] ==
            [1, 1, 1, 0, 0], "actual-lifecycle-and-no-optimistic-notification")
    require(actual["browserAuthoritativeHistory"] == "Not exposed" and
            actual["projectionInstalledBySdk"] is False, "scope-no-false-projection-history")
    baseline = actual["baselineObservations"]
    require(len(baseline) == 2 and [b["revision"] for b in baseline] == ["0", "1"] and all(
        0 < b["bytes"] <= 1048576 and b["chunks"] == 1 and len(b["sha256"]) == 64 for b in baseline),
        "actual-two-validated-baselines")
    outputs["actual-compact.scp1"] = patch
    return outputs


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root", "approved-record", "producer-receipt", "browser-executable", "bun-bin", "receipt-dir"):
        parser.add_argument("--" + name, required=True, type=Path)
    args = parser.parse_args()
    out = fresh_receipt_dir(args.receipt_dir, (args.artifact_root,))
    receipt = {"schema": "solace.sdk004-browser-command-receipt.v1",
               "scope": "Actual scoped typed SDK command facade with test-only injected ordinary ABI5 port",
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
        bundle = out / "sdk-command-fixture.mjs"
        steps = []
        for label, argv in (
            ("typed-host-check", [str(bun), "check", "--no-script", "-p", "tests/browser/sdk/tsconfig.json"]),
            ("sdk-fixture-bundle", [str(bun), "build", "tests/browser/sdk/commands-fixture.ts", "--target=browser",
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
        served["/sdk-command-fixture.mjs"] = (bundle_bytes, "text/javascript")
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
                        page.wait_for_function("typeof window.runSdkCommands === 'function'", timeout=30000)
                        actual = page.evaluate("arg=>window.runSdkCommands(arg)", {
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
                        receipt["actualCalls"] = {k: actual[k] for k in ("invokes", "afterStaleCalls", "releases", "detached",
                            "hostNotifications", "sdkNotificationCount", "liveAfterClose")}
                        receipt["actualBaselines"] = actual["baselineObservations"]
                        receipt["authoritativeBrowserHistory"] = "Not exposed"
                        receipt["sdkProjectionInstalled"] = False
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
