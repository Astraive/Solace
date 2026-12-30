"""WASM-012: local package, external frozen install and real installed browser qualification."""
from __future__ import annotations
import argparse
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import threading

HERE = Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location("packaged_support", HERE / "packaged-consumer-support.py")
P = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(P)
ROOT = P.ROOT
REFERENCE = "tests/fixtures/wasm/packaged-consumer-v1/fixture-v1.json"
REFERENCE_SHA = "3566031408fa7ec689b55d458bafb394c03432ce032975af6e63c2b38af1a956"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
PROCEDURES = (
    "tests/browser/wasm/packaged-consumer-support.py", "tests/browser/wasm/test-packaged-consumer.py",
    "tests/browser/wasm/run-packaged-consumer-browser.py", "tests/browser/wasm/packaged-consumer-fixture.mjs",
    "tests/browser/wasm/packaged-consumer.test.ts", "tests/browser/wasm/packaged-consumer-resolver.mjs",
    "tests/browser/wasm/packaged-consumer-types.ts", REFERENCE,
)
require = P.require
pin = P.pin


def source_bytes(rel: str, maximum: int = 262144) -> bytes:
    require(isinstance(rel, str) and rel and not rel.startswith("/") and
            all(x not in ("", ".", "..") for x in rel.split("/")), "fixture-source-path")
    path = ROOT
    for segment in rel.split("/"):
        path = path / segment
        require(not path.is_symlink(), "fixture-source-path")
    require(path.is_file() and path.resolve().is_relative_to(ROOT), "fixture-source-path")
    return P.read_exact(path, maximum)


def fixture_bank():
    raw = source_bytes(REFERENCE)
    require(pin(raw)["sha256"] == REFERENCE_SHA, "fixture-manifest-identity")
    ref = json.loads(raw)
    require(ref["schemaVersion"] == 1 and ref["fixtureRevision"] == 1 and
            ref["fixtureId"] == "wasm012-packaged-rich-1000" and
            ref["target"] == "sandboxed-chromium-wasm012-packaged-consumer" and
            ref["acceptedSourceRevision"] == P.PRODUCER_REVISION and ref["acceptedSourceTree"] == P.PRODUCER_TREE,
            "fixture-identity")
    require(len(ref["sourcePins"]) == 17 and len(ref["procedurePins"]) == 7, "fixture-source-inventory")
    for rows in (ref["sourcePins"], ref["procedurePins"]):
        for path, expected in rows.items():
            require(pin(source_bytes(path)) == expected, "fixture-source-pin")
    recipe = ref["recipe"]
    require(recipe["path"] == "benchmarks/wasm/reference-fixtures.py" and
            recipe["sourceGenerator"] == "scripts/generate-s0-benchmark-inputs.py", "fixture-recipe")
    gen = runpy.run_path(str(ROOT / recipe["sourceGenerator"]))
    row, files = runpy.run_path(str(ROOT / recipe["path"]))["derive"](1000, gen["make"](1000, "rich"), gen)
    require(row == ref["fixture"] and set(files) == set(recipe["outputNames"]), "fixture-independent-derivation")
    for name, field in recipe["outputNames"].items():
        want = row[field]
        require(pin(files[name]) == {k: want[k] for k in ("bytes", "sha256")}, "fixture-derived-output")
    return ref, {"portable": files[row["initialPortable"]["file"]], "command": files[row["command"]["file"]]}


def immutable_command(args, cwd: Path, env: dict, log: Path, timeout: int = 90):
    # No inherited registry configuration, script hooks, source aliases, or credentials.
    try:
        result = subprocess.run(args, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                timeout=timeout, check=False)
        raw = result.stdout
        exit_code = result.returncode
    except subprocess.TimeoutExpired as error:
        raw = error.stdout or b""
        exit_code = None
    log.write_bytes(raw)
    require(len(raw) <= 262144, "local-tool-output-limit")
    return {"exitCode": exit_code, "log": pin(raw)}, raw


def local_environment(root: Path, bun: Path) -> dict:
    root.mkdir()
    home, cache = root / "home", root / "cache"
    home.mkdir()
    cache.mkdir()
    return {"HOME": str(home), "XDG_CACHE_HOME": str(cache), "BUN_INSTALL_CACHE_DIR": str(cache),
            "PATH": str(bun.parent) + os.pathsep + "/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8"}


def exact_bun(bun: Path, approved: dict) -> dict:
    actual = pin(P.read_exact(bun, 200 * 1024 * 1024))
    expected = approved["manifest"]["buildInputs"]["bunBinarySha256"]
    require(actual["sha256"] == expected and actual["sha256"] == BUN_SHA, "bun-binary-pin")
    revision = subprocess.check_output([str(bun), "--revision"], text=True).strip()
    require(revision == approved["manifest"]["buildInputs"]["bunExact"], "bun-revision")
    return {"revision": revision, "binary": actual}


def pack_install(out: Path, bun: Path, files: dict[str, bytes]) -> tuple[dict, Path, bytes, dict, dict, dict]:
    staged = out / "package-staging"
    P.stage_package(staged, files)
    tar = out / (P.PACKAGE_NAME + "-0.0.0.tgz")
    record, _ = immutable_command([str(bun), "pm", "pack", "--ignore-scripts", "--destination", str(out)], staged, local_environment(out / "pack-environment", bun), out / "pack.log")
    require(record["exitCode"] == 0, "pack-failed")
    packed = P.verify_tarball(tar, files)
    P.verify_tree(staged, files)
    tar_bytes = P.read_exact(tar, P.MAX_PACKAGE_BYTES)
    packed_pin = pin(tar_bytes)
    installed_expected = P.expected_installed(files, tar_bytes)
    consumer_json = (json.dumps({"name": "solace-wasm-local-consumer", "version": "0.0.0",
        "private": True, "type": "module", "dependencies": {P.PACKAGE_NAME: "file:../" + tar.name}}, indent=2) + "\n").encode()
    seed, frozen = out / "consumer-seed", out / "consumer-frozen"
    installs = {}
    expected_lock = None
    positive = None
    for mode, root in (("seed", seed), ("frozen", frozen)):
        root.mkdir()
        (root / "package.json").write_bytes(consumer_json)
        if expected_lock is not None:
            (root / "bun.lock").write_bytes(expected_lock)
        args = [str(bun), "install", "--offline", "--ignore-scripts", "--save-text-lockfile"]
        if mode == "frozen":
            args.append("--frozen-lockfile")
        result, _ = immutable_command(args, root, local_environment(out / (mode + "-environment"), bun), out / (mode + "-install.log"))
        require(result["exitCode"] == 0, mode + "-install-failed")
        lock = P.read_exact(root / "bun.lock", 131072)
        require((root / "package.json").read_bytes() == consumer_json, "consumer-manifest-changed")
        require(("file:../" + tar.name).encode() in lock and P.PACKAGE_NAME.encode() in lock and b"workspace:" not in lock and
                b"https://" not in lock and b"http://" not in lock, "consumer-lock-scope")
        if expected_lock is None:
            expected_lock = lock
        else:
            require(lock == expected_lock, "frozen-consumer-lock-drift")
        modules = root / "node_modules"
        require(modules.is_dir() and not modules.is_symlink() and
                {p.name for p in modules.iterdir()} == {P.PACKAGE_NAME}, "installed-dependency-inventory")
        installed = modules / P.PACKAGE_NAME
        observed = P.verify_tree(installed, installed_expected)
        installs[mode] = {"command": ["bun", "install", "--offline", "--ignore-scripts", "--save-text-lockfile"] +
            (["--frozen-lockfile"] if mode == "frozen" else []), **result, "lock": pin(lock), "packageFiles": {rel: observed[rel] for rel in files},
            "installerMetadata": {".bun-tag": observed[".bun-tag"]}}
        if mode == "frozen":
            positive = installed
    require(positive is not None and expected_lock is not None and pin(P.read_exact(tar, P.MAX_PACKAGE_BYTES)) == packed_pin,
            "package-install-identity")
    installs["frozenLockUnchanged"] = True
    return {"name": P.PACKAGE_NAME, "version": "0.0.0", "private": True, "tarball": packed_pin,
        "members": packed, "packCommand": ["bun", "pm", "pack", "--ignore-scripts", "--destination", "<local-output>"], "tarballFile": tar.name, **record}, positive, expected_lock, installs, pin(consumer_json), installed_expected


def resolve_and_typecheck(out: Path, installed: Path, bun: Path):
    root = installed.parent.parent
    resolver = root / "resolve.mjs"
    resolver.write_bytes(source_bytes("tests/browser/wasm/packaged-consumer-resolver.mjs"))
    types = root / "consumer.ts"
    type_source = source_bytes("tests/browser/wasm/packaged-consumer-types.ts")
    types.write_bytes(type_source)
    config = {"compilerOptions": {"target": "ES2023", "module": "Preserve", "moduleResolution": "bundler",
                "types": [], "lib": ["ES2023", "DOM"], "strict": True, "noEmit": True, "skipLibCheck": False},
              "include": ["consumer.ts"]}
    (root / "tsconfig.json").write_text(json.dumps(config, indent=2) + "\n")
    env = local_environment(out / "resolver-environment", bun)
    record, raw = immutable_command([str(bun), "--no-install", "resolve.mjs"], root, env, out / "resolver.log")
    require(record["exitCode"] == 0, "installed-root-resolution")
    resolution = json.loads(raw)
    require(resolution == {"rootResolved": True, "packageRelativePath": "dist/solace-bootstrap.mjs",
        "rootModuleImported": True, "unexportedRefused": True}, "installed-root-resolution")
    declaration, _ = immutable_command([str(bun), "--no-install", "--check", "consumer.ts"], root, env, out / "declaration.log")
    require(declaration["exitCode"] == 0, "installed-declaration-check")
    # Negative: one incompatible assignment catches a skipped checker. The
    # genuine root import remains the same installed declaration.
    types.write_bytes(type_source + b"\nconst bad: number = initializeExchange;\n")
    bad, bad_raw = immutable_command([str(bun), "--no-install", "--check", "consumer.ts"], root, env, out / "declaration-negative.log")
    types.write_bytes(type_source)
    require(bad["exitCode"] not in (None, 0) and b"TS2322" in bad_raw, "declaration-negative-unobserved")
    return {**resolution, **record, "command": ["bun", "--no-install", "resolve.mjs"]}, {
        "actualStatus": "Pass", "command": ["bun", "--no-install", "--check", "consumer.ts"],
        "declaration": pin(P.read_exact(installed / "dist/solace-bootstrap.d.mts", 131072)),
        "consumerSource": pin(type_source), **declaration, "incompatibleAssignment": bad}


def route_mime(rel: str) -> str:
    if rel.endswith(".wasm"):
        return "application/wasm"
    if rel.endswith((".js", ".mjs")):
        return "text/javascript"
    if rel.endswith(".json"):
        return "application/json"
    return "text/plain"


def browser_case(browser, out: Path, root: Path, expected: dict[str, bytes], approved: dict, ref: dict, inputs: dict, mode: str):
    actual_files = {name: raw for name, raw in expected.items() if name.startswith("dist/")}
    fixture = source_bytes("tests/browser/wasm/packaged-consumer-fixture.mjs")
    html = (b'<!doctype html><meta charset="utf-8"><title>Installed local Solace consumer</title>'
            b'<script type="importmap">{"imports":{"solace-wasm-local-fixture":"/installed/dist/solace-bootstrap.mjs"}}</script>'
            b'<script type="module" src="/consumer.mjs"></script>')
    served = []

    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *_):
            pass

        def do_GET(self):
            status = 200
            if self.path == "/":
                body, mime = html, "text/html"
            elif self.path == "/consumer.mjs":
                body, mime = fixture, "text/javascript"
            elif self.path in ("/fixture/portable", "/fixture/command") and mode == "positive":
                body, mime = inputs[self.path.split("/")[-1]], "application/octet-stream"
            elif self.path.startswith("/installed/") and self.path[11:] in actual_files:
                rel = self.path[11:]
                path = root / rel
                body = P.read_exact(path, len(actual_files[rel]))
                require(body == actual_files[rel], "served-installed-identity")
                mime = route_mime(rel)
            elif mode == "missingWasm" and self.path == "/installed/" + P.WASM_FILE:
                status, body, mime = 404, b"missing installed wasm asset", "text/plain"
            else:
                status, body, mime = 404, b"unlisted resource", "text/plain"
            served.append({"path": self.path, "status": status, "mime": mime, **pin(body)})
            self.send_response(status)
            self.send_header("Content-Type", mime)
            self.send_header("Content-Length", str(len(body)))
            self.send_header("Cache-Control", "no-store")
            self.send_header("Cross-Origin-Opener-Policy", "same-origin")
            self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
            self.end_headers()
            self.wfile.write(body)

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    origin = f"http://127.0.0.1:{server.server_address[1]}"
    requests, page_errors, console = [], [], []
    try:
        context = browser.new_context()
        try:
            local = lambda url: url.startswith((origin + "/", "blob:" + origin + "/"))
            context.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
            page = context.new_page()
            page.on("request", lambda request: requests.append(request.url))
            page.on("pageerror", lambda error: page_errors.append(type(error).__name__))
            page.on("console", lambda item: console.append({"type": item.type, "expected404": "404" in item.text}))
            page.goto(origin + "/", wait_until="load", timeout=60000)
            page.wait_for_function("typeof window.runPackagedConsumer === 'function'", timeout=30000)
            actual = page.evaluate("arg=>window.runPackagedConsumer(arg)", {"approved": approved, "reference": ref, "mode": mode})
        finally:
            context.close()
    finally:
        server.shutdown()
        server.server_close()
        thread.join(5)
    require(isinstance(actual, dict) and actual.get("initializerCalls") == 1 and all(local(url) for url in requests) and
            not page_errors and all(item == {"type": "error", "expected404": True} for item in console) and
            (mode == "missingWasm" or not console), "installed-browser-observation")
    paths = [url[len(origin):] for url in requests if url.startswith(origin + "/")]
    expected_paths = {"/", "/consumer.mjs", "/installed/dist/solace-bootstrap.mjs",
        "/installed/dist/artifact-manifest.json", "/installed/dist/generated/solace_wasm.js", "/installed/" + P.WASM_FILE}
    if mode == "positive":
        expected_paths |= {"/fixture/portable", "/fixture/command"}
    require(Counter(paths) == Counter({path: 1 for path in expected_paths}) and
            Counter(row["path"] for row in served) == Counter(paths), "installed-request-inventory")
    for row in served:
        require(row["status"] == (404 if mode == "missingWasm" and row["path"] == "/installed/" + P.WASM_FILE else 200),
                "installed-http-status")
        if row["path"].startswith("/installed/") and row["status"] == 200:
            rel = row["path"][11:]
            require(row["mime"] == route_mime(rel) and
                    {k: row[k] for k in ("bytes", "sha256")} == pin(actual_files[rel]), "installed-http-body")
    if mode == "positive":
        require(actual["liveBeforeOpen"] == 0 and actual["liveAfterOpen"] == 1 and
                actual["liveAfterClose"] == actual["liveAfterTeardown"] == 0, "installed-cleanup")
        case = "installed-open-edit-exchange"
    else:
        require(actual["outcome"] == ref["expectedNegative"][mode]["outcome"] and actual["liveBinding"] is False,
                "installed-refusal")
        case = "installed-missing-wasm" if mode == "missingWasm" else "installed-mismatched-wasm"
    return {"case": case, "allRequestsLocal": True, "requestCounts": dict(Counter(paths)), "actualHttp": served,
        "pageErrorCount": 0, "console": console, "actual": actual}


def seal(path: Path, receipt: dict) -> None:
    path.write_text(json.dumps(receipt, indent=2, allow_nan=False) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("producer-root", "artifact-build", "bun-bin", "browser-executable", "receipt-dir"):
        parser.add_argument("--" + name, type=Path, required=True)
    a = parser.parse_args()
    out, producer_root, artifact_build = a.receipt_dir.resolve(), a.producer_root.resolve(), a.artifact_build.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT) and
            all(not out.is_relative_to(p) and not p.is_relative_to(out) for p in (producer_root, artifact_build)),
            "fresh-external-receipt-dir")
    out.mkdir()
    path = out / "browser-run-receipt.json"
    receipt = {"schema": "solace.wasm012-packaged-consumer-receipt.v1", "actualStatus": "Not run",
        "productStatus": "Not run", "scope": "Local private installed known-only WASM ABI5 fixture; no registry, release or bundler support claim",
        "browserExecuted": False, "observations": []}
    if not __debug__:
        receipt["failureCode"] = "optimized-python-refused"; seal(path, receipt); return 4
    try:
        source, later = P.admitted_sources(producer_root, ROOT)
        approved, identity, artifacts = P.verified_artifact(artifact_build, source)
        ref, inputs = fixture_bank()
        procedure = [{"path": rel, **pin(source_bytes(rel))} for rel in PROCEDURES]
        bun = a.bun_bin.resolve()
        tools = exact_bun(bun, approved)
        browser_bin = a.browser_executable.resolve()
        require(pin(P.read_exact(browser_bin, 300 * 1024 * 1024))["sha256"] == BROWSER_SHA and
                importlib.metadata.version("playwright") == "1.62.0", "browser-prerequisite")
        receipt.update({"producer": identity, "consumerSource": later, "fixtureManifestSha256": REFERENCE_SHA,
            "fixtureId": ref["fixtureId"], "fixtureRevision": ref["fixtureRevision"], "procedurePins": procedure,
            "inputPins": {key: pin(value) for key, value in inputs.items()}, "bun": tools,
            "browserSha256": BROWSER_SHA, "playwrightVersion": "1.62.0"})
        expected = P.expected_package(artifacts)
        pack, installed, lock, installs, manifest_pin, installed_expected = pack_install(out, bun, expected)
        receipt.update({"package": pack, "installs": installs, "consumerManifest": manifest_pin})
        resolver, checked = resolve_and_typecheck(out, installed, bun)
        receipt.update({"resolver": resolver, "declarationCheck": checked})
        # Negative package copies have an exact reviewed one-role contrast;
        # the independently approved record and positive install never change.
        negatives = {}
        for mode in ("missingWasm", "mismatchedWasm"):
            copy = out / mode
            shutil.copytree(installed, copy)
            negative_files = dict(installed_expected)
            wasm = copy / P.WASM_FILE
            original = negative_files[P.WASM_FILE]
            if mode == "missingWasm":
                wasm.unlink()
                del negative_files[P.WASM_FILE]
            else:
                require(len(original) > 8, "wasm-contrast-extent")
                altered = original[:-1] + bytes([original[-1] ^ 1])
                wasm.write_bytes(altered)
                negative_files[P.WASM_FILE] = altered
            negatives[mode] = (copy, negative_files)
            P.verify_tree(copy, negative_files)
        receipt["negativeInstalledIdentities"] = {mode: {"wasmMissing": P.WASM_FILE not in files,
            "wasm": pin(files[P.WASM_FILE]) if P.WASM_FILE in files else None,
            "originalWasm": pin(expected[P.WASM_FILE]), "unrelatedFilesUnchanged": True} for mode, (_, files) in negatives.items()}
        home = out / "browser-home"
        cache = out / "browser-cache"
        home.mkdir(); cache.mkdir()
        os.environ.update(HOME=str(home), XDG_CACHE_HOME=str(cache))
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=str(browser_bin), headless=True, chromium_sandbox=True,
                                         timeout=60000, args=["--enable-automation"])
            try:
                args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version == "156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args),
                        "sandbox-browser")
                receipt.update({"browserExecuted": True, "browserVersion": browser.version, "sandboxActualArgsVerified": True})
                for mode, (root, files) in [("positive", (installed, installed_expected)), *negatives.items()]:
                    receipt["observations"].append(browser_case(browser, out, root, files, approved, ref, inputs, mode))
            finally:
                browser.close()
        P.verify_tree(installed, installed_expected)
        for root, files in negatives.values():
            P.verify_tree(root, files)
        require(pin(P.read_exact(out / pack["tarballFile"], P.MAX_PACKAGE_BYTES)) == pack["tarball"] and
                P.read_exact(installed.parent.parent / "bun.lock", 131072) == lock, "post-consumer-identity")
        require(P.admitted_sources(producer_root, ROOT) == (source, later) and
                P.verified_artifact(artifact_build, source)[1] == identity and
                all(pin(source_bytes(row["path"])) == {k: row[k] for k in ("bytes", "sha256")} for row in procedure),
                "post-source-identity")
        receipt.update({"identityUnchanged": True, "actualStatus": "Pass",
            "productStatus": "Pass scoped actual installed known-only local browser edit and asset refusal only"})
        seal(path, receipt)
        return 0
    except Exception as error:
        receipt["actualStatus"] = "Fail" if receipt["browserExecuted"] else "Not run"
        receipt["failureClass"] = type(error).__name__
        receipt["failureCode"] = str(error) if isinstance(error, (P.Refusal, P.V.Refusal)) and re.fullmatch(r"[a-z0-9-]{1,128}", str(error)) else "consumer-prerequisite-or-runtime-unavailable"
        seal(path, receipt)
        return 4


if __name__ == "__main__":
    raise SystemExit(main())
