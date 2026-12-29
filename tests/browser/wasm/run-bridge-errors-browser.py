"""Actual ABI4 ordinary diagnostic browser cases, with explicit Not run setup.

Uses the existing strict paired-artifact checker and original local synthetic
inputs. No internal fault or arbitrary error objects are injected into product.
"""
from pathlib import Path
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from playwright.sync_api import sync_playwright
import argparse
import base64
import hashlib
import importlib.metadata
import importlib.util
import json
import os
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("accepted_browser_recipe", HERE / "run-bootstrap-browser.py")
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)
V = BASE.V
SCOPE = "wasm006-compact-patches-v1"
CASES = ("model-stale-wire-disposed", "known-portable-refusal", "profile-abi-mismatch")
INPUTS = {name: "tests/fixtures/wasm/dispatch-v1/" + name for name in (
    "a.json", "b.json", "after.json", "mixed-command.bin", "late-invalid-command.bin",
    "over-count-command.bin", "no-change-command.bin",
)}
INPUTS["unsupported-format-v2.json"] = "tests/fixtures/wasm/diagnostics-v1/unsupported-format-v2.json"
PROCEDURES = {
    "tests/browser/wasm/bridge-errors-fixture.mjs",
    "tests/browser/wasm/run-bridge-errors-browser.py",
    "tests/browser/wasm/bridge-errors.test.ts",
    "tests/browser/wasm/bridge-error-normalizer.test.ts",
    "tests/browser/wasm/run-bridge-errors-pure-browser.py",
}
SOURCE_PINS = {
    "docs/architecture/contracts/wasm-boundary.md",
    "docs/architecture/contracts/wasm-versioning.md",
    "docs/architecture/contracts/wasm-dispatch.md",
    "docs/architecture/contracts/wasm-patches.md",
    "crates/solace-core/src/public_errors.rs",
    "tests/fixtures/wasm/dispatch-v1/provenance.json",
    "tests/fixtures/wasm/compact-v1/provenance.json",
}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def tracked_file(relative, extent):
    # Distinct approved tracked synthetic paths, not the actual dist artifact
    # inventory. Keep the accepted dist verifier's strict allowlist unchanged.
    candidate = ROOT
    for component in relative.split("/"):
        candidate = candidate / component
        assert not candidate.is_symlink()
    assert ROOT.resolve() in candidate.resolve().parents and candidate.is_file()
    data = V.bounded_file(candidate, extent)
    assert len(data) == extent
    return data


def fixture_inputs():
    path = "tests/fixtures/wasm/diagnostics-v1/provenance.json"
    blob = V.bounded_file(ROOT / path, 65536)
    manifest = json.loads(blob)
    assert manifest["fixtureId"] == "wasm008-normal-diagnostics-original"
    records = manifest["fixtures"]
    assert len(records) == len(INPUTS) and {r["name"] for r in records} == set(INPUTS)
    inputs = {}
    for row in records:
        assert set(row) == {"name", "path", "bytes", "sha256", "expectation"}
        name = row["name"]
        assert row["path"] == INPUTS[name] and type(row["bytes"]) is int and 0 < row["bytes"] <= 4096
        data = tracked_file(row["path"], row["bytes"])
        assert digest(data) == row["sha256"]
        inputs[name] = data
    a, version = inputs["a.json"], inputs["unsupported-format-v2.json"]
    assert len(a) == len(version) == 785 and a.count(b'"formatVersion":1') == 1
    assert a.replace(b'"formatVersion":1', b'"formatVersion":2') == version
    assert sum(x != y for x, y in zip(a, version)) == 1
    procedures = manifest["procedurePins"]
    assert len(procedures) == len(PROCEDURES) and {r["path"] for r in procedures} == PROCEDURES
    for row in procedures:
        assert digest(tracked_file(row["path"], row["bytes"])) == row["sha256"]
    assert manifest["ordinaryEmptyCommand"]["bytes"] == 0 and manifest["ordinaryEmptyCommand"]["sha256"] == digest(b"")
    sources = manifest["acceptedSourcePins"]
    assert len(sources) == len(SOURCE_PINS) and {row["path"] for row in sources} == SOURCE_PINS
    for row in sources:
        assert row["base"] == "3294b8372e1436971d2d1b960e9968589563e7af"
        data = subprocess.check_output(["git", "show", row["base"] + ":" + row["path"]], cwd=ROOT)
        assert len(data) == row["bytes"] and digest(data) == row["sha256"]
    return {name: base64.b64encode(data).decode() for name, data in inputs.items()}, digest(blob), {name: digest(data) for name, data in inputs.items()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root", "approved-record", "browser-executable", "receipt-dir"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    out = args.receipt_dir.resolve()
    root = args.artifact_root.resolve()
    if out.exists() or out == root or root in out.parents:
        raise SystemExit("fresh receipt-dir outside artifact root required")
    out.mkdir(parents=False)
    receipt = {"schema": "solace.wasm-bridge-errors-browser-run-receipt.v1", "scope": SCOPE,
               "actualStatus": "Not run", "productStatus": "Not run", "observations": []}
    stage = "optimized-python-refused"
    try:
        if not __debug__:
            raise RuntimeError("optimized-python-refused")
        stage = "artifact-verification-unavailable"
        evidence = V.verify(root, args.approved_record.resolve(), V.plan_for_scope(SCOPE))
        assert evidence["status"] == "Pass"
        approved = V.exact_json(V.bounded_file(args.approved_record, V.MAX_METADATA * 2), V.MAX_METADATA * 2)
        revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
        assert evidence["sourceRevision"] == revision
        assert not subprocess.check_output(["git", "status", "--porcelain=v1", "--untracked-files=all"], cwd=ROOT)
        receipt.update({"sourceRevision": revision, "manifestSha256": evidence["manifestSha256"], "buildPairId": evidence["buildPairId"]})
        stage = "fixture-verification-unavailable"
        inputs, manifest_sha, fixture_digests = fixture_inputs()
        receipt.update({"fixtureManifestSha256": manifest_sha, "fixtureDigests": fixture_digests})
        stage = "browser-unavailable"
        assert args.browser_executable.is_file()
        stage = "browser-identity-mismatch"
        assert BASE.h(args.browser_executable) == BASE.BROWSER_SHA
        assert importlib.metadata.version("playwright") == "1.62.0"
        stage = "browser-setup-unavailable"
        home, cache = out / "home", out / "xdg-cache"
        home.mkdir()
        cache.mkdir()
        os.environ["HOME"], os.environ["XDG_CACHE_HOME"] = str(home), str(cache)
        extents = {row["path"]: row["sizeBytes"] for row in approved["manifest"]["artifacts"]}
        extents["artifact-manifest.json"] = approved["manifestSizeBytes"]
        fixture = (HERE / "bridge-errors-fixture.mjs").read_bytes()
        html = b'<!doctype html><meta charset=utf-8><title>Solace bridge diagnostics</title><script type=module src="/fixture.mjs"></script>'

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *unused):
                pass

            def do_GET(self):
                if self.path == "/":
                    data, kind = html, "text/html; charset=utf-8"
                elif self.path == "/fixture.mjs":
                    data, kind = fixture, "text/javascript"
                else:
                    pieces = self.path.lstrip("/").split("/", 3)
                    if len(pieces) != 4 or pieces[0] != "case" or pieces[1] not in CASES or pieces[2] != "dist" or pieces[3] not in extents:
                        self.send_error(404)
                        return
                    rel = pieces[3]
                    data = V.bounded_file(V.safe_file(root, rel), extents[rel])
                    assert len(data) == extents[rel]
                    kind = "application/wasm" if rel.endswith(".wasm") else "text/javascript" if rel.endswith((".js", ".mjs")) else "application/json"
                self.send_response(200)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(data)))
                self.send_header("Cross-Origin-Opener-Policy", "same-origin")
                self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
                self.end_headers()
                self.wfile.write(data)

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        origin = f"http://127.0.0.1:{server.server_address[1]}"
        try:
            with sync_playwright() as pw:
                browser = pw.chromium.launch(executable_path=str(args.browser_executable), headless=True, chromium_sandbox=True, timeout=60000, args=["--enable-automation"])
                try:
                    command = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    assert not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in command)
                    assert browser.version == "156.0.8078.159"
                    receipt.update({"actualStatus": "Fail", "browserVersion": browser.version, "playwrightVersion": "1.62.0",
                                    "sandboxActualArgsVerified": True, "browserSha256": BASE.BROWSER_SHA})
                    stage = "actual-case-failed"
                    for mode in CASES:
                        context = browser.new_context()
                        try:
                            context.route("**/*", lambda route: route.continue_() if route.request.url.startswith((origin + "/", "blob:" + origin + "/")) else route.abort())
                            page = context.new_page()
                            requests, errors, console = [], [], []
                            page.on("request", lambda request: requests.append(request.url))
                            # Retain counts only; no message, path or stack copied.
                            page.on("pageerror", lambda unused: errors.append(1))
                            page.on("console", lambda unused: console.append(1))
                            page.goto(origin + "/", wait_until="load", timeout=60000)
                            page.wait_for_function("typeof window.runBridgeErrorsCase === 'function'", timeout=30000)
                            observed = page.evaluate("input=>window.runBridgeErrorsCase(input)", {"mode": mode, "approved": approved, "inputs": inputs})
                            local = bool(requests) and all(x.startswith((origin + "/", "blob:" + origin + "/")) for x in requests)
                            assert local and not errors and not console
                            receipt["observations"].append({"case": mode, "actual": observed, "allRequestsLocal": local,
                                                            "requestCount": len(requests), "pageErrorCount": len(errors), "consoleCount": len(console)})
                        except Exception:
                            receipt["observations"].append({"case": mode, "actualStatus": "Fail", "failureCode": "actual-case-failed"})
                        finally:
                            context.close()
                    assert len(receipt["observations"]) == len(CASES) and all(x.get("actualStatus") != "Fail" for x in receipt["observations"])
                    receipt.update({"actualStatus": "Pass", "productStatus": "Pass scoped ordinary typed bridge diagnostics only"})
                finally:
                    browser.close()
        finally:
            server.shutdown()
            server.server_close()
            thread.join(5)
    except Exception:
        if receipt["actualStatus"] != "Not run":
            receipt.update({"actualStatus": "Fail", "productStatus": "Not run"})
        receipt["failureCode"] = stage
        (out / "browser-run-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
        return 4 if receipt["actualStatus"] == "Not run" else 2
    (out / "browser-run-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
