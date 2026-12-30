"""Run the verified SHARED synthetic fixture and actual ordinary ABI5 separately.

The sealed artifact is not a production bridge. Only the fixed fixture
entry point is invoked, never a caller document, history group or replay
command. This runner compares the overlapping real ordinary observations;
the separate QA oracle compares the full native and browser traces.
"""
import argparse
import base64
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FIXTURES = ROOT / "tests/fixtures/wasm/parity-v1"
SPEC = importlib.util.spec_from_file_location("artifact_verifier", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)
SEALED = "wasm010-sealed-parity-fixture-v1"
ORDINARY = "wasm007-explicit-exchange-v1"
FIXTURE_ID = "wasm010-core026-portable-history"
MAX_OBSERVATION = 1048576
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
COMMON = ("initial-selection", "insert-nested", "select-backward", "move-subtree", "replace-and-format",
          "failed-staged-duplicate", "rejected-cycle", "reject-stale", "legal-noop")
ALL_STEPS = ("empty-undo", "insert-nested", "select-backward", "move-subtree", "replace-and-format",
             "failed-staged-duplicate", "rejected-cycle", "reject-stale", "legal-noop", "undo-format",
             "undo-move", "undo-insert", "redo-retained-refusal", "redo-insert", "redo-move", "redo-format",
             "delete-anchored", "undo-delete", "nochange-retains-redo", "divergent-property", "redo-empty")
BAD_SOURCE = "tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"
INPUT_NAMES = {"portable-A.json", "fresh-import-selection.bin"} | {step + ".bin" for step in (
    *COMMON, "redo-retained-refusal", "delete-anchored", "nochange-retains-redo", "divergent-property")}
SOURCE_KEYS = {"sourceRevision", "sourceTree", "cargoLockSha256", "bunLockSha256", "rustToolchainConfigSha256"}
PROCEDURES = ("scripts/build-wasm-bootstrap.py", "scripts/build-wasm-parity-fixture.py",
              "scripts/verify-wasm-bootstrap-artifacts.py", "scripts/verify-wasm-parity-fixture.py",
              "tests/browser/wasm/parity-fixture-contract.json", "tests/browser/wasm/parity-fixture-loader.mjs",
              "tests/browser/wasm/parity-fixture-loader.d.mts", "tests/browser/wasm/parity-fixture-loader.test.ts",
              "tests/browser/wasm/test-parity-fixture-artifacts.py", "tests/browser/wasm/parity-browser-fixture.mjs",
              "tests/browser/wasm/run-parity-browser.py", "tests/browser/wasm/test-parity-browser-evidence.py",
              "tests/fixtures/wasm/parity-v1/inputs-v1.json", "tests/fixtures/wasm/parity-v1/input_recipe.py", BAD_SOURCE)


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
    require(Path(git("rev-parse", "--show-toplevel")).resolve() == ROOT, "wrong-source")
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    return {"sourceRevision": git("rev-parse", "HEAD"), "sourceTree": git("rev-parse", "HEAD^{tree}"),
            "cargoLockSha256": digest(ROOT / "Cargo.lock"), "bunLockSha256": digest(ROOT / "bun.lock"),
            "rustToolchainConfigSha256": digest(ROOT / "rust-toolchain.toml")}


def verify_source_binding(manifest, source):
    inputs = manifest.get("buildInputs")
    require(isinstance(inputs, dict) and set(source) == SOURCE_KEYS and
            all(inputs.get(key) == value for key, value in source.items()), "artifact-source-binding")


def read_source(relative, limit=131072):
    # Separate tracked fixture/procedure path verifier; never widen the
    # distribution artifact allowlist.
    require(isinstance(relative, str) and relative and not relative.startswith("/") and
            all(part not in ("", ".", "..") for part in relative.split("/")), "source-path")
    path = ROOT
    for part in relative.split("/"):
        path = path / part
        require(not path.is_symlink(), "source-path")
    require(path.is_file() and ROOT.resolve() in path.resolve().parents, "source-path")
    return V.bounded_file(path, limit)


def exact_inputs():
    name = "tests/fixtures/wasm/parity-v1/inputs-v1.json"
    raw = read_source(name, 16384)
    manifest = json.loads(raw)
    require(manifest["fixtureId"] == FIXTURE_ID and manifest["fixtureRevision"] == 1 and
            len(manifest["files"]) == len(INPUT_NAMES) and
            {row["path"] for row in manifest["files"]} == INPUT_NAMES, "fixture-inventory")
    inputs = {}
    pins = []
    for row in manifest["files"]:
        path = row["path"]
        require(set(row) == {"path", "bytes", "sha256"} and path not in inputs and
                type(row["bytes"]) is int and 0 < row["bytes"] <= 16384 and V.sha(row["sha256"]), "fixture-pin")
        data = read_source("tests/fixtures/wasm/parity-v1/" + path, row["bytes"])
        require(len(data) == row["bytes"] and sha(data) == row["sha256"], "fixture-pin")
        inputs[path] = base64.b64encode(data).decode("ascii")
        pins.append(row)
    return inputs, pins, sha(raw)


def prepare_artifact(root, approved_path, scope, source):
    plan = V.parity_fixture_plan() if scope == SEALED else V.plan_for_scope(ORDINARY)
    proof = V.verify(root, approved_path, plan)
    approved_raw = V.bounded_file(approved_path, V.MAX_METADATA * 2)
    approved = V.exact_json(approved_raw, V.MAX_METADATA * 2)
    verify_source_binding(approved["manifest"], source)
    require(proof["status"] == "Pass" and proof["sourceRevision"] == source["sourceRevision"], "artifact-source-binding")
    # Exact generated declaration contrast: the default ABI5 build has
    # neither sealed export. The sealed build must declare both.
    declaration = V.bounded_file(V.safe_file(root, plan["artifactPaths"]["generated-js-types"]), 131072)
    symbols = (b"run_sealed_parity_fixture_v1", b"solace_parity_fixture_build_metadata")
    require(all((value in declaration) == (scope == SEALED) for value in symbols), "artifact-feature-scope")
    extents = {row["path"]: row["sizeBytes"] for row in approved["manifest"]["artifacts"]}
    extents["artifact-manifest.json"] = approved["manifestSizeBytes"]
    identity = {"scope": scope, "sourceRevision": source["sourceRevision"], "sourceTree": source["sourceTree"],
                "manifestSha256": proof["manifestSha256"], "buildPairId": proof["buildPairId"],
                "approvedRecordSha256": sha(approved_raw), "artifacts": proof["artifacts"],
                "cargoFlags": approved["manifest"]["buildInputs"]["cargoFlags"],
                "sealedExportDeclarations": scope == SEALED}
    return {"root": root, "approvedPath": approved_path, "approved": approved, "extents": extents, "identity": identity}


def diagnostic_from_frame(frame):
    # Only the three actual typed errors of this overlapping fixed
    # synthetic prefix; never a generic diagnostic parser/authorization.
    require(isinstance(frame, str) and len(frame) <= 1024, "common-native-diagnostic")
    fields = frame.split("|")
    require(len(fields) == 8 and fields[0] == "dispatch-rejected" and fields[1] == "core" and
            fields[4] == "core-validation-v1" and fields[6:] == ["", ""], "common-native-diagnostic")
    classification = (fields[2], fields[3])
    require(classification in {("invalid-target", "duplicate-block-id"),
                               ("invalid-target", "cycle"),
                               ("stale-revision", "base-revision-mismatch")}, "common-native-diagnostic")
    position = fields[5]
    require(position == "" or re.fullmatch(r"0|[1-9][0-9]{0,3}", position) and int(position) < 1024,
            "common-native-diagnostic")
    require((classification[0] == "stale-revision") == (position == ""), "common-native-diagnostic")
    result = {"code": fields[0], "phase": fields[1], "class": fields[2], "reason": fields[3], "profile": fields[4]}
    if position:
        result["operationIndex"] = int(position)
    return result


def compare_state(label, ordinary, sealed, *, selection=False):
    keys = ("snapshotHex", "portableHex", "revision", "sameLineage", "projectionBytes")
    if selection:
        keys += ("selectionHex", "selectionRevision")
    for key in keys:
        require(key in ordinary and key in sealed and ordinary[key] == sealed[key], "common-" + label + "-" + key)
    require(ordinary["sameLineage"] is True, "common-" + label + "-sameLineage")


def compare_common(sealed, ordinary):
    require(sealed["scope"] == SEALED and sealed["fixtureId"] == ordinary["fixtureId"] == FIXTURE_ID and
            sealed["fixtureRevision"] == ordinary["fixtureRevision"] == 1 and ordinary["scope"] == ORDINARY,
            "common-fixture-identity")
    require([x["id"] for x in sealed["steps"]] == list(ALL_STEPS) and
            [x["id"] for x in ordinary["steps"]] == list(COMMON), "common-step-order")
    by_id = {step["id"]: step for step in sealed["steps"]}
    checked = []
    for row in ordinary["steps"]:
        name = row["id"]
        if name == "initial-selection":
            # The sealed run validates its initial caller marker before
            # its first actual EmptyHistory. Ordinary real NoChange
            # performs that same initial-selection request.
            first = by_id["empty-undo"]["before"]
            compare_state(name + "-before", row["before"], first)
            compare_state(name + "-after", row["after"], first, selection=True)
            require(row["result"]["kind"] == "no-change" and row["result"]["selectionHex"] == first["selectionHex"]
                    and row["result"]["revision"] == first["revision"], "common-initial-selection-result")
        else:
            other = by_id[name]
            require(row["action"] == other["action"], "common-" + name + "-action")
            for side in ("before", "after"):
                compare_state(name + "-" + side, row[side], other[side], selection=True)
            a, b = row["result"], other["result"]
            for key in ("kind", "responseHex", "selectionHex", "revision"):
                require(key in a and key in b and a[key] == b[key], "common-" + name + "-result-" + key)
            if a["kind"] == "rejected":
                require(a["diagnostic"] == diagnostic_from_frame(b["diagnostic"]), "common-" + name + "-diagnostic")
            else:
                require(a["diagnostic"] is None and b["diagnostic"] is None, "common-" + name + "-diagnostic")
        checked.append(name)
    require(ordinary["actualLiveAfterTeardown"] == 0, "common-ordinary-cleanup")
    return checked


def seal(path, value):
    path.write_text(json.dumps(value, indent=2, allow_nan=False) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("sealed-artifact-root", "sealed-approved-record", "ordinary-artifact-root",
                 "ordinary-approved-record", "browser-executable", "receipt-dir"):
        parser.add_argument("--" + name, required=True, type=Path)
    a = parser.parse_args()
    out = a.receipt_dir.resolve()
    roots = (a.sealed_artifact_root.resolve(), a.ordinary_artifact_root.resolve())
    require(not out.exists() and not out.is_relative_to(ROOT) and roots[0] != roots[1] and
            all(not out.is_relative_to(root) and not root.is_relative_to(out) for root in roots), "fresh-external-receipt-dir")
    out.mkdir(parents=False)
    receipt = {"schema": "solace.wasm010-parity-browser-run-receipt.v1",
               "actualStatus": "Not run", "comparisonStatus": "Not run",
               "scope": "Separate sealed synthetic engine-semantic verification and uninstrumented ABI5 common prefix; not public undo/redo or full S1 qualification.",
               "targets": {"sealed": {"actualStatus": "Not run"}, "ordinary": {"actualStatus": "Not run"}}}
    path = out / "browser-run-receipt.json"
    if not __debug__:
        receipt["failureCode"] = "optimized-python-refused"; seal(path, receipt); return 4
    try:
        source = source_state()
        artifacts = {"sealed": prepare_artifact(roots[0], a.sealed_approved_record.resolve(), SEALED, source),
                     "ordinary": prepare_artifact(roots[1], a.ordinary_approved_record.resolve(), ORDINARY, source)}
        require(artifacts["sealed"]["identity"]["buildPairId"] != artifacts["ordinary"]["identity"]["buildPairId"], "artifact-feature-scope")
        inputs, input_pins, input_manifest_sha = exact_inputs()
        browser_bin = a.browser_executable.resolve()
        require(digest(browser_bin) == BROWSER_SHA and importlib.metadata.version("playwright") == "1.62.0",
                "verified-browser-prerequisite")
        procedures = []
        for name in PROCEDURES:
            raw = read_source(name)
            procedures.append({"path": name, "bytes": len(raw), "sha256": sha(raw)})
        receipt.update(source)
        receipt.update({"fixtureId": FIXTURE_ID, "fixtureRevision": 1, "inputManifestSha256": input_manifest_sha,
                        "inputPins": input_pins, "procedurePins": procedures, "browserSha256": BROWSER_SHA,
                        "playwrightVersion": "1.62.0", "artifactIdentities": {k:v["identity"] for k,v in artifacts.items()}})
        home = out / "home"; cache = out / "xdg-cache"; home.mkdir(); cache.mkdir()
        os.environ.update(HOME=str(home), XDG_CACHE_HOME=str(cache))
        fixture = read_source("tests/browser/wasm/parity-browser-fixture.mjs")
        html = b'<!doctype html><meta charset=utf-8><title>Solace sealed parity verification</title><script type=module src="/fixture.mjs"></script>'

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_): pass
            def do_GET(self):
                if self.path == "/":
                    data, media = html, "text/html; charset=utf-8"
                elif self.path == "/fixture.mjs":
                    data, media = fixture, "text/javascript"
                else:
                    matched = False
                    for mode, item in artifacts.items():
                        prefix = "/" + mode + "-dist/"
                        if self.path.startswith(prefix) and self.path[len(prefix):] in item["extents"]:
                            rel = self.path[len(prefix):]
                            data = V.bounded_file(V.safe_file(item["root"], rel), item["extents"][rel])
                            require(len(data) == item["extents"][rel], "served-artifact-extent")
                            media = "application/wasm" if rel.endswith(".wasm") else "text/javascript" if rel.endswith((".js", ".mjs")) else "application/json"
                            matched = True
                            break
                    if not matched:
                        self.send_error(404); return
                self.send_response(200); self.send_header("Content-Type", media); self.send_header("Content-Length", str(len(data)))
                self.send_header("Cross-Origin-Opener-Policy", "same-origin")
                self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
                self.end_headers(); self.wfile.write(data)

        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        origin = f"http://127.0.0.1:{server.server_address[1]}"
        actual = {}
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                browser = pw.chromium.launch(executable_path=str(browser_bin), headless=True, chromium_sandbox=True,
                                             timeout=60000, args=["--enable-automation"])
                try:
                    args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args)
                            and browser.version == "156.0.8078.159", "sandbox-browser")
                    receipt.update({"actualStatus": "Fail", "browserExecuted": True, "browserVersion": browser.version,
                                    "sandboxActualArgsVerified": True})
                    for mode in ("sealed", "ordinary"):
                        receipt["targets"][mode]["actualStatus"] = "Fail"
                        ctx = browser.new_context()
                        try:
                            local = lambda url: url.startswith((origin + "/", "blob:" + origin + "/"))
                            ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                            page = ctx.new_page(); errors = []; console = []; requests = []
                            page.on("pageerror", lambda e: errors.append(type(e).__name__))
                            page.on("console", lambda e: console.append(e.type))
                            page.on("request", lambda e: requests.append(e.url))
                            page.goto(origin + "/", wait_until="load", timeout=60000)
                            page.wait_for_function("typeof window.runSealedParityBrowser === 'function' && typeof window.runOrdinaryParityBrowser === 'function'", timeout=30000)
                            if mode == "sealed":
                                observed = page.evaluate("approved=>window.runSealedParityBrowser(approved)", artifacts[mode]["approved"])
                                require(observed["kind"] == "observed" and isinstance(observed["text"], str), "sealed-observation")
                                data = observed["text"].encode("utf-8")
                                require(0 < len(data) <= MAX_OBSERVATION and len(data) == observed["bytes"]
                                        and sha(data) == observed["sha256"], "sealed-observation")
                                actual[mode] = json.loads(data)
                            else:
                                actual[mode] = page.evaluate("input=>window.runOrdinaryParityBrowser(input)",
                                                            {"approved": artifacts[mode]["approved"], "inputs": inputs})
                                data = V.canonical(actual[mode])
                                require(0 < len(data) <= MAX_OBSERVATION, "ordinary-observation")
                            # Retain raw actual values before any comparison. No
                            # inferred runtime observations, even on mismatch.
                            name = mode + "-actual-observation.json"
                            (out / name).write_bytes(data)
                            receipt["targets"][mode].update({"observationPath": name, "observationBytes": len(data),
                                    "observationSha256": sha(data), "allRequestsLocal": all(local(url) for url in requests),
                                    "pageErrorCount": len(errors), "consoleCount": len(console)})
                            require(not errors and not console and all(local(url) for url in requests), "local-clean-browser")
                            receipt["targets"][mode]["actualStatus"] = "Pass scoped observed execution"
                        finally:
                            ctx.close()
                finally:
                    browser.close()
        finally:
            server.shutdown(); server.server_close(); thread.join(5)
        receipt["comparisonStatus"] = "Fail"
        receipt["matchedCommonSteps"] = compare_common(actual["sealed"], actual["ordinary"])
        native_steps = actual["sealed"]["steps"]
        require(native_steps[0]["before"]["portableHex"] == base64.b64decode(inputs["portable-A.json"], validate=True).hex(), "sealed-fixture-seed")
        for row in native_steps:
            if row["action"]["kind"] == "dispatch":
                require(row["action"]["commandHex"] == base64.b64decode(inputs[row["id"] + ".bin"], validate=True).hex(), "sealed-fixture-input")
            else:
                require(row["action"]["kind"] in ("undo", "redo") and row["action"]["baseRevision"] == row["before"]["revision"], "sealed-fixture-action")
        require(actual["sealed"]["exchange"]["badSourceHex"] == read_source(BAD_SOURCE).hex() and
                actual["sealed"]["exchange"]["sourceHex"] == native_steps[-1]["after"]["portableHex"], "sealed-exchange-source")
        for row in actual["ordinary"]["steps"]:
            require(row["action"] == {"kind": "dispatch", "commandHex": base64.b64decode(inputs[row["id"] + ".bin"], validate=True).hex()}, "common-fixture-input")
        # The exact product/fixture source and independently approved roles
        # remain unchanged after both distinct actual browser executions.
        require(source_state() == source and all(sha(read_source(row["path"])) == row["sha256"] for row in procedures),
                "post-run-source-identity")
        for mode, item in artifacts.items():
            checked = prepare_artifact(item["root"], item["approvedPath"], item["identity"]["scope"], source)
            require(checked["identity"] == item["identity"], "post-run-artifact-identity")
        receipt.update({"actualStatus": "Pass", "comparisonStatus": "Pass scoped common observable fields",
                        "identityUnchanged": True})
    except Exception as error:
        receipt["failureClass"] = type(error).__name__
        # Preserve only a finite expected local failure label, not paths,
        # untrusted exception prose, raw buffers or caller payloads.
        if isinstance(error, V.Refusal):
            receipt["failureCode"] = error.code
        elif isinstance(error, ValueError) and re.fullmatch(r"[a-z0-9-]{1,128}", str(error)):
            receipt["failureCode"] = str(error)
        else:
            labels = re.findall(r"fixture-[a-zA-Z0-9-]+", str(error))
            if labels: receipt["failureCode"] = labels[0]
        seal(path, receipt)
        return 4 if receipt["actualStatus"] == "Not run" else 2
    seal(path, receipt)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
