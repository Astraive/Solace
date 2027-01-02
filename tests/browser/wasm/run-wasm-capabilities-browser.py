"""Actual WASM-015: two separately emitted existing profiles, one finite host helper.
Synthetic incompatible records are explicit controls, never product provenance.
"""
from __future__ import annotations

import argparse
import base64
from collections import Counter
import copy
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import threading
import tomllib
from urllib.parse import urlsplit

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
OLD_BANK = "tests/fixtures/wasm/capabilities-v1/independent-expectation-v1.json"
CURRENT_BANK = "tests/fixtures/wasm/capabilities-v1/current-source-admission-v1.json"
ORIGINAL = (48892, "4cbf1ea07b8898cd3bef1e92f5858909ff8d6f77b31df94d6359345996681528")
CURRENT = (49587, "71c51db605515ba854d0755634daebe847d58058b0d4e127d5ec7192b2434dc7")
SOURCE = ("bd23cff5ed2cf3736d3dc037832fedc1deedcbc4", "7001917748183cea1249ef3c783ad33e607e0b58")
BROWSER = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
PROFILE = {5: "wasm007-explicit-exchange-v1", 6: "wasm015-history-replay-v1"}
HELPER = "crates/solace-wasm/browser/wasm-capabilities.mjs"
FIXTURE = "tests/browser/wasm/wasm-capabilities-fixture.mjs"
LOADED = ("solace-bootstrap.mjs", "artifact-manifest.json", "generated/solace_wasm.js", "generated/solace_wasm_bg.wasm")
NEW_PATHS = {
    HELPER, "crates/solace-wasm/browser/wasm-capabilities.d.mts", FIXTURE,
    "tests/browser/wasm/wasm-capabilities.test.ts", "tests/browser/wasm/run-wasm-capabilities-browser.py",
    OLD_BANK, CURRENT_BANK,
}
PREFLIGHT_BROWSER = ("unsupported-manifest-version", "unsupported-family", "required-history-on-abi5")


class ProofFailure(Exception):
    pass


def require(ok, code):
    if not ok:
        raise ProofFailure(code)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def pin(raw):
    return {"bytes": len(raw), "sha256": sha(raw)}


def strict_json(raw):
    def pairs(rows):
        out = {}
        for key, value in rows:
            require(key not in out, "duplicate-json-key")
            out[key] = value
        return out
    return json.loads(raw.decode("utf-8"), object_pairs_hook=pairs)


def regular(root, path, limit=134217728):
    require(type(path) is str and all(v not in ("", ".", "..") for v in path.split("/")), "relative-path")
    current = root
    require(current.is_dir() and not current.is_symlink(), "regular-root")
    for part in path.split("/"):
        current /= part
        require(not current.is_symlink(), "linked-file")
    require(current.is_file() and root.resolve() in current.resolve().parents, "regular-file")
    n = current.stat().st_size
    require(0 <= n <= limit, "file-extent")
    raw = current.read_bytes()
    require(len(raw) == n, "file-size-changed")
    return raw


def git(root, *args):
    return subprocess.check_output(["git", "-c", "core.fsmonitor=false", "-c", "core.untrackedCache=false", *args],
                                   cwd=root, env={**os.environ, "GIT_OPTIONAL_LOCKS": "0"}, timeout=60)


def state(root):
    require(Path(git(root, "rev-parse", "--show-toplevel").decode().strip()).resolve() == root.resolve(),
            "wrong-repository")
    require(git(root, "status", "--porcelain=v1", "--untracked-files=all") == b"", "dirty-source")
    return {"sourceRevision": git(root, "rev-parse", "HEAD").decode().strip(),
            "sourceTree": git(root, "rev-parse", "HEAD^{tree}").decode().strip(),
            "cargoLockSha256": sha(regular(root, "Cargo.lock")),
            "bunLockSha256": sha(regular(root, "bun.lock")),
            "rustToolchainConfigSha256": sha(regular(root, "rust-toolchain.toml"))}


def read_source(root, path, rev="HEAD"):
    raw = regular(root, path)
    require(git(root, "show", f"{rev}:{path}") == raw, "source-body-drift")
    return raw


def tree_rows(root, rev, selectors):
    rows = {}
    for line in git(root, "ls-tree", "-r", "-z", rev, "--", *selectors).split(b"\0"):
        if not line:
            continue
        spec, path = line.split(b"\t", 1)
        mode, kind, blob = spec.decode("ascii").split()
        require(kind == "blob" and mode in {"100644", "100755"}, "source-mode")
        rows[path.decode("utf-8")] = (mode, blob)
    return rows


def check_pin(root, rev, row, live):
    path, mode, blob, n, digest = row
    require(tree_rows(root, rev, [path]) == {path: (mode, blob)}, "source-tree-pin")
    raw = git(root, "show", f"{rev}:{path}")
    require(pin(raw) == {"bytes": n, "sha256": digest}, "source-pin")
    if live:
        require(regular(root, path) == raw, "physical-source-pin")


def admitted_sources(product):
    before = state(product)
    candidate = state(ROOT)
    require((before["sourceRevision"], before["sourceTree"]) == SOURCE, "product-source-identity")
    require(git(ROOT, "rev-parse", SOURCE[0] + "^{tree}").decode().strip() == SOURCE[1]
            and git(ROOT, "merge-base", "--is-ancestor", SOURCE[0], "HEAD") == b"", "candidate-base")
    delta = git(ROOT, "diff", "--name-status", "--no-renames", SOURCE[0], "HEAD").decode().splitlines()
    require(len(delta) == len(NEW_PATHS) and set(delta) == {"A\t" + p for p in NEW_PATHS}, "candidate-path-scope")
    require(all(before[k] == candidate[k] for k in ("cargoLockSha256", "bunLockSha256", "rustToolchainConfigSha256")),
            "candidate-lock-drift")
    raw_old, raw_current = read_source(ROOT, OLD_BANK), read_source(ROOT, CURRENT_BANK)
    require((len(raw_old), sha(raw_old)) == ORIGINAL and (len(raw_current), sha(raw_current)) == CURRENT, "bank-identity")
    old, admission = strict_json(raw_old), strict_json(raw_current)
    require(old["issue"] == admission["issue"] == 318 and old["basis"]["revision"] == "88223a98d2d27ac945380513af357116a0c0d21e",
            "historical-bank-scope")
    require(admission["acceptedCurrent"]["revision"] == SOURCE[0] and admission["acceptedCurrent"]["tree"] == SOURCE[1]
            and git(product, "rev-parse", "HEAD^@").decode().splitlines() == admission["acceptedCurrent"]["orderedParents"],
            "accepted-current-identity")
    require(set(admission["consumer"]["allowedCandidatePaths"]) == NEW_PATHS, "admitted-candidate-paths")
    require(len(old["basis"]["pins"]) == admission["sourceComparison"]["historicalPinCount"] == 28,
            "historical-source-inventory")
    for row in old["basis"]["pins"]:
        check_pin(ROOT, old["basis"]["revision"], [row[k] for k in ("path", "mode", "blob", "bytes", "sha256")], False)
    for row in admission["sourceComparison"]["currentPinRows"]:
        check_pin(product, SOURCE[0], row, True)
        check_pin(ROOT, SOURCE[0], row, True)
    inventory = admission["fullProducerSourceInventory"]
    selectors = inventory["selector"]["trackedDirectories"] + inventory["selector"]["explicitRootPaths"]
    observed = tree_rows(product, SOURCE[0], selectors)
    rows = inventory["currentSelectedRows"]
    require(len(rows) == len(observed) == inventory["currentSelectedCount"] == 192
            and {p: (m, b) for p, m, b, _, _ in rows} == observed, "current-complete-source-inventory")
    for row in rows:
        check_pin(product, SOURCE[0], row, True)
        check_pin(ROOT, SOURCE[0], row, True)
    procedure = {path: pin(read_source(ROOT, path)) for path in sorted(NEW_PATHS)}
    # Exact old accepted verifier and producer/derivation bodies occur in the
    # current source admission; these imports only recheck already emitted bytes.
    return old, admission, {"producer": before, "consumer": candidate, "newProcedure": procedure,
                            "currentAdmission": pin(raw_current), "historicalExpectation": pin(raw_old),
                            "completeProductSourceRows": len(rows)}


def load_existing(relative, name):
    spec = importlib.util.spec_from_file_location(name, ROOT / relative)
    require(spec is not None and spec.loader is not None, "existing-verifier-load")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def genuine(build, abi, admission, source, product, V):
    dist = build / "dist"
    approved_path = build / "approved-build-candidate.json"
    plan = V.plan_for_scope(PROFILE[abi])
    verified = V.verify(dist, approved_path, plan)
    approved_raw = regular(build, "approved-build-candidate.json", 32768)
    approved = V.exact_json(approved_raw, 32768)
    m = approved["manifest"]
    require(verified["status"] == "Pass" and verified["browserRuntimeStatus"] == "Not run"
            and all(m["buildInputs"][key] == val for key, val in source.items()), "producer-identity")
    require(m["abiRevision"] == abi and m["scope"] == PROFILE[abi], "emitted-profile")
    approved_rows = {r["kind"]: r for r in m["artifacts"]}
    require(len(approved_rows) == 6, "manifest-role-inventory")
    files = {r["path"]: regular(dist, r["path"], r["sizeBytes"]) for r in m["artifacts"]}
    files["artifact-manifest.json"] = regular(dist, "artifact-manifest.json", approved["manifestSizeBytes"])
    actual_raw = regular(build, "browser-build-receipt.json", 131072)
    actual = strict_json(actual_raw)
    require(actual["status"] == "Pass" and actual["browserRuntimeStatus"] == "Not run"
            and all(actual[k] == v for k, v in source.items())
            and actual["manifestSha256"] == approved["manifestSha256"] and actual["buildPairId"] == m["buildPairId"]
            and actual["expectedRecordSha256"] == sha(approved_raw) and actual["independentByteCheck"] == verified,
            "actual-producer-receipt")
    paths = {row["kind"]: row["producerPath"] for row in admission["producers"]["artifactRoles"]}
    require(len(actual["artifacts"]) == len(paths) == 8
            and {r["kind"]: r["path"] for r in actual["artifacts"]} == paths, "eight-physical-role-inventory")
    for row in actual["artifacts"]:
        raw = regular(build, row["path"], row["sizeBytes"])
        require(pin(raw) == {"bytes": row["sizeBytes"], "sha256": row["sha256"]}, "physical-artifact-mismatch")
        if row["path"].startswith("dist/"):
            require(files[row["path"][5:]] == raw, "served-role-drift")
        else:
            require(raw[:8] == b"\x00asm\x01\x00\x00\x00", "raw-rust-wasm-magic")
    steps = []
    require(len(actual["steps"]) == 2 and {r["log"] for r in actual["steps"]} == set(admission["producers"]["actualSteps"]),
            "producer-step-inventory")
    for step in actual["steps"]:
        raw = regular(build, step["log"], 4194304)
        require(step["exitCode"] == 0 and sha(raw) == step["logSha256"], "producer-step-pin")
        steps.append({"log": step["log"], "exitCode": 0, **pin(raw)})
    lock = tomllib.loads(regular(product, "Cargo.lock").decode("utf-8"))
    expected = {(r["name"], r["version"]): r["checksum"] for r in lock["package"] if "source" in r}
    require(len(expected) == len(actual["lockedArchives"]) == 20
            and {(r["name"], r["version"]): r["sha256"] for r in actual["lockedArchives"]} == expected,
            "locked-archive-inventory")
    for row in actual["lockedArchives"]:
        name = row["name"] + "-" + row["version"] + ".crate"
        paths_in_cache = list((build / "cargo-home").glob("registry/cache/*/" + name))
        require(len(paths_in_cache) == 1, "physical-locked-archive")
        rel = paths_in_cache[0].relative_to(build).as_posix()
        raw = regular(build, rel, row["sizeBytes"])
        require(pin(raw) == {"bytes": row["sizeBytes"], "sha256": row["sha256"]}, "locked-archive-pin")
    # Verify emitted intentional wrapper and declarations separately from its
    # manifest. The unchanged derivation is verification, not browser loading.
    template = read_source(product, "crates/solace-wasm/browser/bootstrap.mjs")
    declarations = read_source(product, "crates/solace-wasm/browser/exchange.d.mts")
    if abi == 5:
        replacements = {"__SOLACE_BUILD_PAIR__": m["buildPairId"], "__SOLACE_SOURCE_REVISION__": source["sourceRevision"],
                        "__SOLACE_HANDLE_PROFILE__": "exchange"}
        wrapper = template
        for old, new in replacements.items():
            require(wrapper.count(old.encode()) == 1, "wrapper-source-token")
            wrapper = wrapper.replace(old.encode(), new.encode())
        expected_types = declarations
    else:
        derive = load_existing("scripts/derive-wasm-history-wrapper.py", "verified_history_deriver")
        wrapper, expected_types = derive.derive(template, declarations, plan, m["buildPairId"], source["sourceRevision"])
    require(wrapper == files["solace-bootstrap.mjs"] and expected_types == files["solace-bootstrap.d.mts"],
            "emitted-intentional-wrapper-identity")
    return approved, files, {"abi": abi, "scope": m["scope"], "buildPairId": m["buildPairId"],
        "source": source, "approvedRecord": pin(approved_raw), "manifest": pin(files["artifact-manifest.json"]),
        "producerReceipt": pin(actual_raw), "physicalRoles": actual["artifacts"], "steps": steps,
        "lockedArchives": actual["lockedArchives"], "verified": verified}


def subset(observed, expected, label):
    if isinstance(expected, dict):
        require(isinstance(observed, dict) and all(k in observed for k in expected), label)
        for key, value in expected.items():
            subset(observed[key], value, label)
    elif isinstance(expected, list):
        require(isinstance(observed, list) and len(observed) == len(expected), label)
        for x, y in zip(observed, expected):
            subset(x, y, label)
    else:
        require(type(observed) is type(expected) and observed == expected, label)


def changed_preflight(approved, requirements, row, V):
    config = {"approvedRecord": copy.deepcopy(approved), "requirements": copy.deepcopy(requirements)}
    path = re.sub(r"\[(\d+)\]", r".\1", row["mutation"]["path"]).split(".")
    cursor = config
    for field in path[:-1]:
        cursor = cursor[int(field)] if isinstance(cursor, list) else cursor[field]
    key = int(path[-1]) if isinstance(cursor, list) else path[-1]
    cursor[key] = row["mutation"]["replacement"]
    if row["mutation"]["path"] in {"approvedRecord.manifest.metadataVersion", "approvedRecord.manifest.scope"}:
        raw = V.canonical(config["approvedRecord"]["manifest"])
        config["approvedRecord"].update(manifestSizeBytes=len(raw), manifestSha256=sha(raw))
    return config["approvedRecord"], config["requirements"]


def browser_case(browser, current, case, files, helper, fixture, approved, request, input_raw):
    served, local_requests, errors, console, blocked, scripts = [], [], [], [], [], []
    html = b'<!doctype html><meta charset="utf-8"><title>Actual Wasm capability negotiation</title><script type="module" src="/fixture.mjs"></script>'
    routes = {"/": (html, "text/html"), "/fixture.mjs": (fixture, "text/javascript"),
              "/capabilities.mjs": (helper, "text/javascript")}
    for p in LOADED:
        raw = files[p]
        mime = "application/wasm" if p.endswith(".wasm") else "application/json" if p.endswith(".json") else "text/javascript"
        routes["/dist/" + p] = (raw, mime)

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass
        def do_GET(self):
            if self.path not in routes:
                served.append({"path": self.path, "status": 404})
                self.send_error(404)
                return
            raw, mime = routes[self.path]
            served.append({"path": self.path, "status": 200, **pin(raw)})
            self.send_response(200)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(len(raw)))
            self.send_header("Cache-Control", "no-store")
            self.end_headers()
            self.wfile.write(raw)

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    origin = f"http://127.0.0.1:{server.server_port}"
    ctx = None
    try:
        ctx = browser.new_context(service_workers="block")
        current["status"] = "Fail"
        def route(r):
            url = r.request.url
            if url.startswith(origin + "/") or url.startswith("blob:" + origin + "/"):
                r.continue_()
            else:
                blocked.append("nonlocal")
                r.abort()
        ctx.route("**/*", route)
        page = ctx.new_page()
        page.on("pageerror", lambda e: errors.append(str(e)[:512]))
        page.on("console", lambda e: console.append({"type": e.type, "text": e.text[:512]}))
        page.on("request", lambda r: local_requests.append(urlsplit(r.url).path if r.url.startswith(origin + "/")
                                                           else "local-blob" if r.url.startswith("blob:" + origin + "/")
                                                           else "nonlocal"))
        # Passive proof of actual loaded local Blob scripts. No provider hooks,
        # generated symbol inspection, or mutation of native metadata.
        debugger = ctx.new_cdp_session(page)
        debugger.on("Debugger.scriptParsed", lambda p: scripts.append(p["scriptId"])
                    if p.get("url", "").startswith("blob:" + origin + "/") else None)
        debugger.send("Debugger.enable")
        page.goto(origin + "/", wait_until="load", timeout=60000)
        page.wait_for_function("typeof window.runWasmCapabilityCase==='function'", timeout=30000)
        payload = {"artifactBaseUrl": origin + "/dist/", "approved": approved, "requirements": request,
                   "inputBase64": base64.b64encode(input_raw).decode("ascii"), "positive": case["positive"],
                   "explicitHistory": case.get("explicitHistory", False)}
        observed = page.evaluate("input=>window.runWasmCapabilityCase(input)", payload)
        current["actual"] = observed
        # getScriptSource returns actual parsed local script text, even after
        # object-URL revocation. Retain only measured byte identities.
        current["actualBlobScriptPins"] = [
            pin(debugger.send("Debugger.getScriptSource", {"scriptId": script})["scriptSource"].encode("utf-8"))
            for script in scripts]
        debugger.send("Debugger.disable")
        current["requestPaths"] = local_requests.copy()
        current["served"] = served.copy()
        current["pageErrors"] = errors.copy()
        current["console"] = console.copy()
        current["blockedNonlocalCount"] = len(blocked)
        require(not blocked and "nonlocal" not in local_requests and not errors
                and not any(c["type"] == "error" for c in console), "browser-nonlocal-or-error")
        expected_paths = ["/", "/fixture.mjs", "/capabilities.mjs"] + ["/dist/" + p for p in case["loaded"]]
        require(Counter(s["path"] for s in served) == Counter(expected_paths)
                and all(s["status"] == 200 and pin(routes[s["path"]][0]) ==
                        {"bytes": s["bytes"], "sha256": s["sha256"]} for s in served), "actual-local-route-identity")
        expected_scripts = sorted((pin(files[p]) for p in case["parsed"]), key=lambda x: x["sha256"])
        observed_scripts = sorted(current["actualBlobScriptPins"], key=lambda x: x["sha256"])
        require(observed_scripts == expected_scripts, "actual-blob-script-identity")
        if case["positive"]:
            bank = case["bank"]
            require(observed["kind"] == "ready" and observed["bindingPresent"] and observed["documentOpenCalls"] == 1
                    and "failure" not in observed and observed["deepFrozenDeclaration"], "actual-ready-state")
            subset(observed["capabilityDeclaration"], bank["expectedReady"]["capabilityDeclaration"], "capability-declaration")
            artifact = observed["capabilityDeclaration"]["artifact"]
            manifest = approved["manifest"]
            require(artifact == {"buildPairId": manifest["buildPairId"],
                "sourceRevision": manifest["buildInputs"]["sourceRevision"], "sourceTree": manifest["buildInputs"]["sourceTree"],
                "manifestSha256": approved["manifestSha256"], "manifestSizeBytes": approved["manifestSizeBytes"],
                "roles": manifest["artifacts"]}, "actual-capability-artifact-identity")
            require(observed["capabilityDeclaration"]["requiredFamilies"] == request["requiredFamilies"], "common-required-families")
            subset(observed["actual"], bank["expectedActual"], "actual-native-lifecycle")
            subset(observed["history"], {k: bank["history"][k] for k in ("available", "actualHistoryCalls")}, "actual-history-selection")
            if case.get("explicitHistory"):
                subset(observed["history"]["result"], bank["history"]["expectedResult"], "actual-explicit-empty-history")
            else:
                require("result" not in observed["history"], "ordinary-no-history-probe")
            require(observed["cleanup"] == [{"operation": "close", "result": {"kind": "closed"}},
                                            {"operation": "teardown", "result": {"kind": "closed"}}], "actual-cleanup")
        else:
            expected = case["bank"]["expected"]
            require(observed["kind"] == expected["kind"] == "refused" and observed["phase"] == expected["phase"]
                    and observed["diagnostic"]["code"] == expected["diagnostic"]["code"]
                    and observed["bindingPresent"] is False and observed["documentOpenCalls"] == 0
                    and observed["cleanup"] == [], "actual-incompatible-refusal")
            current["noBindingOrHandlePublished"] = True
            current["nativeLiveCount"] = "Unavailable: no binding; refusal occurs before existing registry publication"
        current["status"] = "Pass"
    finally:
        if ctx is not None:
            ctx.close()
            current["contextClosed"] = True
        server.shutdown()
        server.server_close()
        thread.join(5)
        current.update({"served": served, "requestPaths": local_requests, "pageErrors": errors, "console": console,
                        "blockedNonlocalCount": len(blocked), "serverClosed": not thread.is_alive()})


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("product-source", "abi5-build", "abi6-build", "browser-executable", "receipt-dir"):
        p.add_argument("--" + key, type=Path, required=True)
    args = p.parse_args()
    product = args.product_source.resolve()
    roots = {5: args.abi5_build.resolve(), 6: args.abi6_build.resolve()}
    out = args.receipt_dir.resolve()
    require(not out.exists() and all(out != q and q not in out.parents for q in (ROOT, product, *roots.values())),
            "fresh-external-receipt")
    out.mkdir()
    receipt = {"schema": "solace.wasm015-capability-browser-receipt.v1", "actualStatus": "Not run",
               "scope": "Real existing ordinary ABI5 and explicit ABI6 only; known review-core direct read/export, explicit history-state read, incompatibility before handle publication",
               "browserClosed": False, "cases": []}
    def finish(code):
        (out / "browser-run-receipt.json").write_text(json.dumps(receipt, ensure_ascii=False, sort_keys=True, indent=2) + "\n")
        return code
    if not __debug__:
        receipt["failureCode"] = "optimized-python-refused"
        return finish(4)
    try:
        old, admission, source = admitted_sources(product)
        receipt["sourceBefore"] = source
        V = load_existing("scripts/verify-wasm-bootstrap-artifacts.py", "verified_wasm_artifact")
        productions = {abi: genuine(roots[abi], abi, admission, source["producer"], product, V) for abi in (5, 6)}
        receipt["producersBefore"] = [productions[abi][2] for abi in (5, 6)]
        a, files_a, pa = productions[5]
        b, files_b, pb = productions[6]
        require(pa["buildPairId"] != pb["buildPairId"] and pa["source"] == pb["source"], "distinct-coherent-profiles")
        known = old["knownFixture"]
        fixture_bytes = read_source(ROOT, known["path"])
        require(pin(fixture_bytes) == {"bytes": known["bytes"], "sha256": known["sha256"]}, "known-portable-fixture")
        receipt["input"] = pin(fixture_bytes)
        helper, fixture = read_source(ROOT, HELPER), read_source(ROOT, FIXTURE)
        ordinary = old["requirements"]["ordinary"]
        pairs = []
        for row in old["positive"]:
            abi = row["emittedAbi"]
            appr, files, _ = productions[abi]
            pairs.append(({"id": row["id"], "positive": True, "bank": row, "explicitHistory": abi == 6,
                           "loaded": LOADED, "parsed": ("solace-bootstrap.mjs", "generated/solace_wasm.js")},
                          appr, old["requirements"][row["request"]], files))
        for selected in PREFLIGHT_BROWSER:
            row = next(r for r in old["preflight"]["cases"] if r["id"] == selected)
            appr, req = changed_preflight(a, ordinary, row, V)
            pairs.append(({"id": "fresh-" + selected, "positive": False, "bank": row, "loaded": (), "parsed": ()},
                          appr, req, files_a))
        controls = {row["id"]: row for row in old["actualBrowserControls"]}
        different_wrapper = {**files_a, "solace-bootstrap.mjs": files_b["solace-bootstrap.mjs"]}
        different_module = {**files_a, "generated/solace_wasm_bg.wasm": files_b["generated/solace_wasm_bg.wasm"]}
        mixed = copy.deepcopy(a)
        mixed_files = dict(files_a)
        for row in mixed["manifest"]["artifacts"]:
            if row["kind"] in {"wasm-module", "generated-glue"}:
                raw = files_b[row["path"]]
                mixed_files[row["path"]] = raw
                row.update(sizeBytes=len(raw), sha256=sha(raw))
        mixed_manifest = V.canonical(mixed["manifest"])
        mixed_files["artifact-manifest.json"] = mixed_manifest
        mixed.update(manifestSizeBytes=len(mixed_manifest), manifestSha256=sha(mixed_manifest))
        require(mixed["manifest"]["buildInputs"] == a["manifest"]["buildInputs"]
                and mixed["manifest"]["buildPairId"] == pa["buildPairId"], "mixed-pair-preserved")
        changed = [r["kind"] for r, before in zip(mixed["manifest"]["artifacts"], a["manifest"]["artifacts"])
                   if r != before]
        require(set(changed) == {"wasm-module", "generated-glue"} and len(changed) == 2, "mixed-two-derived-pins")
        # The synthetic conflicting approved record intentionally does NOT
        # represent an accepted producer. Its two actual substituted roles
        # and recomputed canonical manifest remain independently byte pinned.
        receipt["syntheticMixedControl"] = {"approvedRecord": pin(V.canonical(mixed)), "manifest": pin(mixed_manifest),
            "preservedAbi5Pair": pa["buildPairId"], "swappedActualAbi6Pair": pb["buildPairId"],
            "changedRows": changed, "manifestRows": mixed["manifest"]["artifacts"]}
        cases = (
            ("physical-wrapper-mismatch", a, different_wrapper, ("solace-bootstrap.mjs",), ()),
            ("physical-module-mismatch", a, different_module, LOADED, ("solace-bootstrap.mjs",)),
            ("canonical-mixed-glue-module", mixed, mixed_files, LOADED, ("solace-bootstrap.mjs", "generated/solace_wasm.js")),
        )
        for case_id, appr, files, loaded, parsed in cases:
            pairs.append(({"id": case_id, "positive": False, "bank": controls[case_id], "loaded": loaded, "parsed": parsed},
                          appr, ordinary, files))
        receipt["cases"] = [{"id": row["id"], "status": "Not run", "contextClosed": False,
                             "expectedProfile": appr["manifest"]["abiRevision"]} for row, appr, _, _ in pairs]
        binary = args.browser_executable.resolve()
        require(sha(binary.read_bytes()) == BROWSER and importlib.metadata.version("playwright") == "1.62.0",
                "browser-tool-identity")
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=str(binary), headless=True, chromium_sandbox=True,
                                         timeout=60000, args=["--enable-automation", "--no-proxy-server"])
            try:
                receipt["actualStatus"] = "Fail"
                command = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version == "156.0.8078.159" and
                        not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in command), "actual-sandbox")
                receipt["browser"] = {"sha256": BROWSER, "version": browser.version, "playwright": "1.62.0",
                                      "sandboxActualArgsVerified": True}
                for current, (case, appr, request, files) in zip(receipt["cases"], pairs):
                    current["approvedRecord"] = pin(V.canonical(appr))
                    browser_case(browser, current, case, files, helper, fixture, appr, request, fixture_bytes)
            finally:
                browser.close()
                receipt["browserClosed"] = True
        after = admitted_sources(product)[2]
        require(after == source, "source-changed-during-browser")
        after_producers = [genuine(roots[abi], abi, admission, source["producer"], product, V)[2] for abi in (5, 6)]
        require(after_producers == receipt["producersBefore"], "artifact-changed-during-browser")
        receipt["sourcePreserved"] = receipt["artifactsPreserved"] = True
        receipt["actualStatus"] = "Pass"
        return finish(0)
    except Exception as error:
        receipt["failureClass"] = type(error).__name__
        if isinstance(error, ProofFailure):
            receipt["failureCode"] = str(error)
        elif type(error).__name__ == "Refusal":
            receipt["failureCode"] = getattr(error, "code", "existing-verifier-refused")
        (out / "failure-local.log").write_text(str(error) + "\n")
        return finish(4 if receipt["actualStatus"] == "Not run" else 2)


if __name__ == "__main__":
    raise SystemExit(main())
