"""Run one exact fresh-process WASM-011 browser attempt.

The outer orchestrator pairs native and browser attempts in its frozen
order. This runner contains no scheduling, retries, aggregation across
pairs, alternate runtime or product authority extension. An unsupported
probe, mismatched corpus/artifact or invalid timing remains Inconclusive.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
import platform
from pathlib import Path
import re
import subprocess
import threading
from urllib.parse import urlparse

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("artifact_verifier", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)
D_SPEC = importlib.util.spec_from_file_location("derive_wrapper", ROOT / "scripts/derive-wasm-boundary-cost-wrapper.py")
D = importlib.util.module_from_spec(D_SPEC)
D_SPEC.loader.exec_module(D)
SCOPE = "wasm011-boundary-cost-fixture-v1"
ORDINARY = "wasm007-explicit-exchange-v1"
MANIFEST_PATH = "benchmarks/wasm/fixture-pins-v1.json"
MANIFEST_SHA = "878c94e8188a00d55c0c09d0446452d04924e0972ab1e812a46bccb9c2592fa3"
SIZES = (1000, 10000, 50000)
SCENARIOS = ("cold-open", "warm-open", "edit", "snapshot")
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
SOURCE_KEYS = {"sourceRevision", "sourceTree", "cargoLockSha256", "bunLockSha256", "rustToolchainConfigSha256"}
PROCEDURES = ("scripts/build-wasm-bootstrap.py", "scripts/build-wasm-boundary-cost.py",
              "scripts/verify-wasm-bootstrap-artifacts.py", "scripts/verify-wasm-boundary-cost.py",
              "scripts/derive-wasm-boundary-cost-wrapper.py", "crates/solace-wasm/browser/bootstrap.mjs",
              "crates/solace-wasm/browser/exchange.d.mts", "tests/browser/wasm/boundary-cost-fixture-contract.json",
              "tests/browser/wasm/boundary-cost-intervals.mjs", "tests/browser/wasm/boundary-cost-fixture.mjs",
              "tests/browser/wasm/run-boundary-cost-browser.py", "tests/browser/wasm/test-boundary-cost-artifacts.py",
              "tests/browser/wasm/test-boundary-cost-runner.py", "tests/browser/wasm/boundary-cost-intervals.test.ts",
              "tests/browser/wasm/boundary-cost.test.ts")


def require(condition, label):
    if not condition:
        raise ValueError(label)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        while block := stream.read(1048576):
            h.update(block)
    return h.hexdigest()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()


def source_state():
    require(Path(git("rev-parse", "--show-toplevel")).resolve() == ROOT and
            not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-or-wrong-source")
    return {"sourceRevision": git("rev-parse", "HEAD"), "sourceTree": git("rev-parse", "HEAD^{tree}"),
            "cargoLockSha256": digest(ROOT / "Cargo.lock"), "bunLockSha256": digest(ROOT / "bun.lock"),
            "rustToolchainConfigSha256": digest(ROOT / "rust-toolchain.toml")}


def bind_source(manifest, state):
    inputs = manifest.get("buildInputs")
    require(isinstance(inputs, dict) and set(state) == SOURCE_KEYS and
            all(inputs.get(key) == value for key, value in state.items()), "artifact-source-binding")


def read_source(relative, maximum=262144):
    require(isinstance(relative, str) and relative and not relative.startswith("/") and
            all(part not in ("", ".", "..") for part in relative.split("/")), "source-path")
    path = ROOT
    for part in relative.split("/"):
        path = path / part
        require(not path.is_symlink(), "source-path")
    require(path.is_file() and ROOT.resolve() in path.resolve().parents, "source-path")
    return V.bounded_file(path, maximum)


def fixture_file(root, name, pin, maximum):
    require(name == pin["file"] and re.fullmatch(r"(?:portable-rich-[0-9]+\.json|edit-rich-[0-9]+\.bin)", name)
            and "/" not in name and root.is_dir() and not root.is_symlink(), "fixture-path")
    require(type(pin["bytes"]) is int and 0 < pin["bytes"] <= maximum and V.sha(pin["sha256"]), "fixture-pin")
    path = root / name
    require(path.is_file() and not path.is_symlink() and root.resolve() in path.resolve().parents, "fixture-path")
    data = V.bounded_file(path, pin["bytes"])
    require(len(data) == pin["bytes"], "fixture-extent")
    require(sha(data) == pin["sha256"], "fixture-digest")
    return data


def fixture_inputs(root, external_manifest, size, source):
    manifest_raw = read_source(MANIFEST_PATH)
    require(sha(manifest_raw) == MANIFEST_SHA and V.bounded_file(external_manifest, 262144) == manifest_raw,
            "fixture-manifest-mismatch")
    manifest = json.loads(manifest_raw)
    require(manifest["schemaVersion"] == 1 and [x["size"] for x in manifest["fixtures"]] == list(SIZES),
            "fixture-inventory")
    accepted = manifest["acceptedSourceRevision"]
    require(git("rev-parse", accepted + "^{tree}") == manifest["acceptedSourceTree"] and
            git("merge-base", "--is-ancestor", accepted, source["sourceRevision"]) == "", "fixture-accepted-source")
    for name, expected in manifest["sourcePins"].items():
        actual = read_source(name)
        require(len(actual) == expected["bytes"] and sha(actual) == expected["sha256"], "fixture-source-pin")
    recipe = manifest["recipe"]
    actual = read_source(recipe["path"])
    require(len(actual) == recipe["bytes"] and sha(actual) == recipe["sha256"], "fixture-source-pin")
    pin = next(x for x in manifest["fixtures"] if x["size"] == size)
    portable = fixture_file(root, f"portable-rich-{size}.json", pin["initialPortable"], V.MAX_BYTES)
    command = fixture_file(root, f"edit-rich-{size}.bin", pin["command"], 1048576)
    require(command.hex() == pin["command"]["hex"], "fixture-command")
    chunks = [{"offset": offset, "bytes": len(portable[offset:offset+1048576]), "sha256": sha(portable[offset:offset+1048576])}
              for offset in range(0, len(portable), 1048576)]
    require(chunks == pin["initialPortable"]["chunks"], "fixture-chunks")
    return pin, {"portable": portable, "command": command}, sha(manifest_raw)


def artifact(root, approved_path, profile, state):
    plan = V.boundary_cost_fixture_plan() if profile == "measurement" else V.plan_for_scope(ORDINARY)
    proof = V.verify(root, approved_path, plan)
    raw = V.bounded_file(approved_path, V.MAX_METADATA * 2)
    approved = V.exact_json(raw, V.MAX_METADATA * 2)
    bind_source(approved["manifest"], state)
    require(proof["status"] == "Pass", "artifact-verification")
    pair = proof["buildPairId"]
    wrapper = V.bounded_file(V.safe_file(root, "solace-bootstrap.mjs"), 262144)
    types = V.bounded_file(V.safe_file(root, "solace-bootstrap.d.mts"), 131072)
    base = read_source("crates/solace-wasm/browser/bootstrap.mjs")
    base_types = read_source("crates/solace-wasm/browser/exchange.d.mts")
    if profile == "measurement":
        expected, expected_types = D.derive(base, base_types, plan, pair, state["sourceRevision"])
    else:
        expected = (base.decode().replace("__SOLACE_BUILD_PAIR__", pair).replace("__SOLACE_SOURCE_REVISION__", state["sourceRevision"])
                    .replace("__SOLACE_HANDLE_PROFILE__", "exchange")).encode()
        expected_types = base_types
    require(wrapper == expected and types == expected_types, "artifact-wrapper-identity")
    declaration = V.bounded_file(V.safe_file(root, "generated/solace_wasm.d.ts"), 131072)
    glue = V.bounded_file(V.safe_file(root, "generated/solace_wasm.js"), 262144)
    symbols = (b"solace_boundary_cost_registry", b"solace_boundary_cost_build_metadata", b"solace_boundary_cost_measurements_v1")
    require(all((symbol in declaration) == (symbol in glue) == (profile == "measurement") for symbol in symbols),
            "artifact-feature-scope")
    identity = {"scope": approved["manifest"]["scope"], "manifestSha256": proof["manifestSha256"], "buildPairId": pair,
                "approvedRecordSha256": sha(raw), "artifacts": proof["artifacts"],
                "cargoFlags": approved["manifest"]["buildInputs"]["cargoFlags"], "measurementDeclarations": profile == "measurement"}
    extents = {x["path"]: x["sizeBytes"] for x in approved["manifest"]["artifacts"]}
    extents["artifact-manifest.json"] = approved["manifestSizeBytes"]
    return approved, extents, identity


def final_status(observed, local, stable):
    return "Pass" if observed is not None and observed.get("status") == "Pass" and local and stable else "Inconclusive"


def seal(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("artifact-root", "approved-record", "browser-executable", "fixture-dir", "fixture-manifest", "receipt-dir"):
        parser.add_argument("--" + name, type=Path, required=True)
    parser.add_argument("--profile", choices=("measurement", "ordinary"), required=True)
    parser.add_argument("--scenario", choices=SCENARIOS, required=True)
    parser.add_argument("--size", choices=SIZES, type=int, required=True)
    parser.add_argument("--attempt-id", required=True)
    a = parser.parse_args()
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,80}", a.attempt_id) is not None, "attempt-identity")
    out = a.receipt_dir.resolve(); ar = a.artifact_root.resolve(); fi = a.fixture_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT) and
            all(not out.is_relative_to(path) and not path.is_relative_to(out) for path in (ar, fi)), "fresh-receipt-dir")
    out.mkdir(parents=False)
    receipt = {"schema": "solace.wasm011-boundary-cost-browser-attempt.v1", "actualStatus": "Inconclusive",
               "browserExecuted": False, "profile": a.profile, "scenario": a.scenario, "size": a.size, "attemptId": a.attempt_id,
               "scope": "One fresh-process actual browser attempt; no cross-pair timing/production device/performance inference."}
    path = out / "attempt-receipt.json"
    if not __debug__:
        receipt["reason"] = "optimized-python-refused"; seal(path, receipt); return 4
    try:
        state = source_state(); receipt.update(state)
        approved, extents, identity = artifact(ar, a.approved_record.resolve(), a.profile, state)
        receipt.update(identity)
        pin, inputs, fixture_sha = fixture_inputs(fi, a.fixture_manifest.resolve(), a.size, state)
        receipt.update({"fixtureManifestSha256": fixture_sha, "fixtureId": pin["fixtureId"], "fixtureRevision": pin["fixtureRevision"],
                        "inputPins": {key: {"bytes": len(value), "sha256": sha(value)} for key, value in inputs.items()}})
        procedures = [{"path": rel, "bytes": len(data), "sha256": sha(data)}
                      for rel in PROCEDURES for data in [read_source(rel)]]
        receipt["procedurePins"] = procedures
        browser_path = a.browser_executable.resolve()
        require(digest(browser_path) == BROWSER_SHA and importlib.metadata.version("playwright") == "1.62.0", "browser-prerequisite")
        receipt.update({"browserSha256": BROWSER_SHA, "playwrightVersion": "1.62.0",
                        "platform": {"system": platform.system(), "release": platform.release(), "machine": platform.machine(),
                                     "logicalCpuCount": os.cpu_count()}})
        home = out / "home"; cache = out / "cache"; home.mkdir(); cache.mkdir()
        os.environ.update(HOME=str(home), XDG_CACHE_HOME=str(cache))
        host = read_source("tests/browser/wasm/boundary-cost-fixture.mjs")
        intervals = read_source("tests/browser/wasm/boundary-cost-intervals.mjs")
        html = b'<!doctype html><meta charset=utf-8><title>Solace isolated boundary measurement</title><script type=module src="/fixture.mjs"></script>'

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_): pass
            def do_GET(self):
                if self.path == "/":
                    data, media = html, "text/html; charset=utf-8"
                elif self.path == "/fixture.mjs":
                    data, media = host, "text/javascript"
                elif self.path == "/intervals.mjs":
                    data, media = intervals, "text/javascript"
                elif self.path in ("/inputs/portable", "/inputs/command"):
                    data, media = inputs[self.path.removeprefix("/inputs/")], "application/octet-stream"
                elif self.path.startswith("/dist/") and self.path[6:] in extents:
                    rel = self.path[6:]
                    data = V.bounded_file(V.safe_file(ar, rel), extents[rel])
                    require(len(data) == extents[rel], "served-artifact-extent")
                    media = "application/wasm" if rel.endswith(".wasm") else "text/javascript" if rel.endswith((".js", ".mjs")) else "application/json"
                else:
                    self.send_error(404); return
                self.send_response(200); self.send_header("Content-Type", media); self.send_header("Content-Length", str(len(data)))
                self.send_header("Cache-Control", "no-store")
                self.send_header("Cross-Origin-Opener-Policy", "same-origin")
                self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
                self.end_headers(); self.wfile.write(data)

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        origin = f"http://127.0.0.1:{server.server_address[1]}"
        observed = None
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                browser = pw.chromium.launch(executable_path=str(browser_path), headless=True, chromium_sandbox=True,
                                             timeout=60000, args=["--enable-automation"])
                try:
                    args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == "156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args), "sandbox-browser")
                    receipt.update({"browserExecuted": True, "browserVersion": browser.version, "sandboxActualArgsVerified": True})
                    ctx = browser.new_context()
                    try:
                        local = lambda url: url.startswith((origin + "/", "blob:" + origin + "/"))
                        ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = ctx.new_page(); errors = []; console = []; requests = []
                        page.on("pageerror", lambda error: errors.append(type(error).__name__))
                        page.on("console", lambda item: console.append(item.type))
                        page.on("request", lambda event: requests.append(event.url))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.wait_for_function("typeof window.runBoundaryCostAttempt === 'function'", timeout=30000)
                        observed = page.evaluate("arg=>window.runBoundaryCostAttempt(arg)", {"approved": approved, "pin": pin, "profile": a.profile,
                            "scenario": a.scenario, "attemptId": a.attempt_id})
                        exact_local = all(local(url) for url in requests) and not errors and not console
                        # Preserve actual sanitized request inventory, not
                        # host addresses or untrusted URL strings. Browser
                        # PerformanceResourceTiming is separately captured
                        # after the selected intervals by the fixed fixture.
                        expected_paths = {"/", "/fixture.mjs", "/intervals.mjs", "/inputs/portable", "/inputs/command"} | {
                            "/dist/" + rel for rel in extents}
                        request_counts = {}
                        for url in requests:
                            if url.startswith("blob:" + origin + "/"):
                                role = "local-blob-module"
                            elif local(url) and urlparse(url).path in expected_paths:
                                role = urlparse(url).path
                            else:
                                role = "other"
                            request_counts[role] = request_counts.get(role, 0) + 1
                        receipt.update({"allRequestsLocal": all(local(url) for url in requests), "pageErrorCount": len(errors),
                                        "consoleCount": len(console), "actualRequestCounts": request_counts,
                                        "cachePolicy": "Explicit no-store fetch and loopback response; actual resource fields, not inferred cache hits."})
                    finally: ctx.close()
                finally: browser.close()
        finally:
            server.shutdown(); server.server_close(); thread.join(5)
        require(isinstance(observed, dict) and observed.get("profile") == a.profile and observed.get("scenario") == a.scenario and
                observed.get("attemptId") == a.attempt_id and observed.get("size") == a.size, "attempt-result-identity")
        receipt["observation"] = observed
        receipt["clockCalibration"] = observed.get("clock")
        receipt["selectedCalls"] = [{"stage": row["operation"], "startMs": row.get("startMs"), "endMs": row.get("endMs"),
                                     "probe": row.get("raw"), "evidence": row}
                                    for row in observed.get("intervals", []) if row["phase"] == "selected"]
        if observed["status"] == "Pass":
            expected_snapshot = pin["editedSnapshot" if a.scenario == "edit" else "initialSnapshot"]
            expected_portable = pin["editedPortable" if a.scenario == "edit" else "initialPortable"]
            actual = observed["observations"]
            outputs = {"snapshot": {key: actual["snapshot"][key] for key in ("bytes", "sha256")},
                       "portable": {key: actual["export"][key] for key in ("bytes", "sha256")}}
            require(outputs["snapshot"] == {key: expected_snapshot[key] for key in ("bytes", "sha256")} and
                    outputs["portable"] == {key: expected_portable[key] for key in ("bytes", "sha256")}, "output-oracle")
            if a.scenario == "edit":
                outputs["response"] = {key: actual["patch"]["raw"][key] for key in ("bytes", "sha256")}
                require(outputs["response"] == {key: pin["response"][key] for key in ("bytes", "sha256")}, "output-oracle")
            require(actual["liveAfterTeardown"] == 0 and actual["open"]["liveBeforeAccept"] == 0 and actual["open"]["liveAfterAccept"] == 1, "output-cleanup")
            require(actual["crossOriginIsolated"] is True, "clock-context")
            receipt["outputs"] = outputs
            receipt["selectedSummary"] = observed["selected"]
        # Actual proof cannot be attributed to changed source, fixture or
        # independently authorized artifact bytes even after a real run.
        require(source_state() == state and all(sha(read_source(row["path"])) == row["sha256"] for row in procedures), "post-run-source")
        _, _, after_identity = artifact(ar, a.approved_record.resolve(), a.profile, state)
        _, after_inputs, after_manifest = fixture_inputs(fi, a.fixture_manifest.resolve(), a.size, state)
        require(after_identity == identity and after_inputs == inputs and after_manifest == fixture_sha, "post-run-identity")
        receipt["identityUnchanged"] = True
        receipt["actualStatus"] = final_status(observed, exact_local, True)
        if receipt["actualStatus"] != "Pass":
            receipt["reason"] = observed.get("reason", "actual-browser-inconclusive") if exact_local else "external-or-browser-error"
        seal(path, receipt)
        return 0 if receipt["actualStatus"] == "Pass" else 4
    except Exception as error:
        receipt["failureClass"] = type(error).__name__
        if isinstance(error, V.Refusal):
            receipt["reason"] = error.code
        elif isinstance(error, ValueError) and re.fullmatch(r"[a-z0-9-]{1,128}", str(error)):
            receipt["reason"] = str(error)
        else:
            receipt["reason"] = "attempt-preflight-or-runtime-unavailable"
        receipt["actualStatus"] = "Inconclusive"
        seal(path, receipt)
        return 4


if __name__ == "__main__":
    raise SystemExit(main())
