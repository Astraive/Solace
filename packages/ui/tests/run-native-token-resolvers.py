"""Pack the actual token entry and run separate synthetic native/browser resolvers."""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import json
import math
import os
from pathlib import Path
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
FIXTURES = HERE / "native-token-resolvers"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION = "156.0.8078.159"
TOLERANCE = 1e-12
EXPECTED = {
    "light": {
        "canvas": "#ffffff", "surface": "#f5f5f5", "surface-raised": "#ebebeb",
        "text": "#171717", "text-secondary": "#525252", "border": "#666666",
        "focus": "#171717", "hover": "#e5e5e5", "pressed": "#d4d4d4",
        "selection": "#d4d4d4", "selection-mark": "#171717",
        "solid-surface": "#171717", "solid-text": "#ffffff",
    },
    "dark": {
        "canvas": "#111111", "surface": "#1d1d1d", "surface-raised": "#2a2a2a",
        "text": "#f5f5f5", "text-secondary": "#c7c7c7", "border": "#a0a0a0",
        "focus": "#f5f5f5", "hover": "#333333", "pressed": "#414141",
        "selection": "#414141", "selection-mark": "#f5f5f5",
        "solid-surface": "#f5f5f5", "solid-text": "#111111",
    },
}


def require(condition, label):
    if not condition:
        raise ValueError(label)


def pin(path):
    h = hashlib.sha256()
    size = 0
    with path.open("rb") as stream:
        while block := stream.read(1048576):
            size += len(block)
            h.update(block)
    return {"bytes": size, "sha256": h.hexdigest()}


def source_identity():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    paths = [
        "bun.lock", "packages/ui/package.json", "packages/ui/tsconfig.json",
        "packages/ui/tsconfig.test.json", "packages/ui/README.md",
        "packages/ui/src/token-data.ts", "packages/ui/src/tokens.ts",
        "packages/ui/src/theme.css", "packages/ui/tests/native-token-entry.test.ts",
        "packages/ui/tests/native-token-resolvers/native-resolver.mjs",
        "packages/ui/tests/native-token-resolvers/browser-resolver.mjs",
        "packages/ui/tests/native-token-resolvers/browser.html",
        "packages/ui/tests/native-token-resolvers/provenance.json",
        "packages/ui/tests/run-native-token-resolvers.py",
        "docs/design/monochrome-token-contract.md",
    ]
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
            "pins": {path: pin(ROOT / path) for path in paths}}


def run(command, out, name, timeout, env):
    stdout, stderr = out / (name + ".stdout"), out / (name + ".stderr")
    with stdout.open("xb") as a, stderr.open("xb") as b:
        try:
            process = subprocess.run(command, cwd=ROOT, env=env, stdout=a, stderr=b, timeout=timeout,
                                     check=False)
            result = {"exitCode": process.returncode, "timedOut": False}
        except subprocess.TimeoutExpired:
            result = {"exitCode": None, "timedOut": True}
    return {**result, "stdout": pin(stdout), "stderr": pin(stderr)}


def linear(byte):
    channel = byte / 255
    return channel / 12.92 if channel <= 0.04045 else ((channel + 0.055) / 1.055) ** 2.4


def expected_luminance(hex_value):
    r, g, b = (linear(int(hex_value[i:i+2], 16)) for i in (1, 3, 5))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def verify(actual, schema):
    require(actual["schema"] == schema, "resolver-schema")
    require([row["mode"] for row in actual["snapshots"]] == list(EXPECTED), "resolver-mode-order")
    require([row["mode"] for row in actual["negative"]] == list(EXPECTED), "negative-mode-order")
    for snapshot in actual["snapshots"]:
        mode = snapshot["mode"]
        expected = EXPECTED[mode]
        require([row["role"] for row in snapshot["roles"]] == list(expected), "resolver-role-order")
        for row in snapshot["roles"]:
            value = expected[row["role"]]
            require(row["value"] == value, "resolver-role-value")
            lum = row["relativeLuminance"]
            require(type(lum) in (int, float) and math.isfinite(lum)
                    and abs(lum - expected_luminance(value)) <= TOLERANCE, "resolver-luminance")
    for negative in actual["negative"]:
        require(negative["missingRole"] == "selection-mark"
                and negative["result"] == {"kind": "refused", "diagnostic": {
                    "ok": False, "reason": "missing-role", "role": "selection-mark"}}
                and negative["acceptedSnapshotUnchanged"] is True, "missing-role-fallback")


def verify_packed_manifest(metafile, artifact):
    actual = json.loads(metafile.read_bytes())
    entry = "packages/ui/src/tokens.ts"
    data = "packages/ui/src/token-data.ts"
    inputs = actual["inputs"]
    require(set(inputs) == {entry, data}, "packed-input-closure")
    direct = inputs[entry]["imports"]
    require(len(direct) == 2 and all(edge == {
        "path": data, "kind": "import-statement", "original": "./token-data",
    } for edge in direct), "packed-direct-imports")
    require(inputs[data]["imports"] == [], "packed-transitive-imports")
    require(all(inputs[name]["format"] == "esm" and inputs[name]["bytes"] == (ROOT / name).stat().st_size
                for name in (entry, data)), "packed-source-inputs")
    outputs = actual["outputs"]
    require(len(outputs) == 1 and set(outputs) == {"./packed-tokens.mjs"}, "packed-single-output")
    output = outputs["./packed-tokens.mjs"]
    require(output["bytes"] == artifact.stat().st_size and output["entryPoint"] == entry
            and output["imports"] == [] and set(output["inputs"]) == {entry, data}
            and sorted(output["exports"]) == ["SEMANTIC_THEMES", "SEMANTIC_TOKEN_ROLES", "validateSemanticTokens"],
            "packed-output-imports")
    return {"pin": pin(metafile), "entryPoint": entry, "directImportStatements": len(direct),
            "directModulePaths": sorted({edge["path"] for edge in direct}),
            "transitiveImportsBeyondDirect": inputs[data]["imports"],
            "moduleClosure": sorted(inputs), "emittedImports": output["imports"],
            "emittedExports": output["exports"], "outputs": len(outputs)}


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--bun-executable", type=Path, required=True)
    p.add_argument("--browser-executable", type=Path, required=True)
    p.add_argument("--receipt-dir", type=Path, required=True)
    a = p.parse_args()
    out = a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):
        raise SystemExit("fresh external output directory required")
    out.mkdir()
    receipt = {"schema": "solace.ui003-paired-token-resolvers.v1", "status": "Not run",
               "scope": "actual packed data-only token artifact, synthetic native-style Bun and actual local browser; no React Native/device/package distribution claim",
               "nativeStatus": "Not run", "browserStatus": "Not run", "luminanceTolerance": TOLERANCE}
    stage = "optimized-python-refused"
    try:
        require(__debug__, stage)
        stage = "source"
        source = source_identity()
        receipt["source"] = source
        package = json.loads((ROOT / "packages/ui/package.json").read_bytes())
        require(package["private"] is True and package["exports"] == {
            "./tokens": "./src/tokens.ts", "./theme.css": "./src/theme.css",
        } and not any(package.get(key) for key in ("dependencies", "optionalDependencies", "peerDependencies")),
            "private-token-entry")
        stage = "bun-prerequisite"
        bun = a.bun_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"] == BUN_SHA, stage)
        env = {"PATH": str(bun.parent) + os.pathsep + "/usr/bin:/bin", "LANG": "C.UTF-8",
               "LC_ALL": "C.UTF-8", "TZ": "UTC"}
        require(subprocess.check_output([bun, "--version"], env=env, text=True).strip() == "1.5.0",
                "bun-version")
        receipt["bun"] = {"version": "1.5.0", **pin(bun)}
        stage = "packed-artifact"
        artifact = out / "packed-tokens.mjs"
        metafile = out / "packed-entrypoint-manifest.json"
        receipt["packCommand"] = ["pinned bun", "build", "packages/ui/src/tokens.ts",
                                  "--target=browser", "--format=esm", "--packages=external",
                                  "--outfile", "packed-tokens.mjs (external output)",
                                  "--metafile=packed-entrypoint-manifest.json (external output)"]
        receipt["actualPackProcess"] = run([
            bun, "build", ROOT / "packages/ui/src/tokens.ts", "--target=browser",
            "--format=esm", "--packages=external", "--outfile", artifact,
            "--metafile=" + str(metafile),
        ], out, "pack", 60, env)
        require(receipt["actualPackProcess"]["exitCode"] == 0
                and not receipt["actualPackProcess"]["timedOut"] and artifact.is_file(),
                "pack-failed")
        require(0 < artifact.stat().st_size <= 131072, "artifact-extent")
        receipt["packedArtifact"] = pin(artifact)
        receipt["packedEntrypointManifest"] = verify_packed_manifest(metafile, artifact)
        receipt["status"] = "Fail"

        stage = "native-runtime"
        receipt["nativeStatus"] = "Fail"
        receipt["nativeCommand"] = ["pinned bun", "packages/ui/tests/native-token-resolvers/native-resolver.mjs",
                                    "packed-tokens.mjs (same external artifact)"]
        receipt["actualNativeProcess"] = run([
            bun, FIXTURES / "native-resolver.mjs", artifact,
        ], out, "native", 60, env)
        require(receipt["actualNativeProcess"]["exitCode"] == 0
                and not receipt["actualNativeProcess"]["timedOut"]
                and receipt["actualNativeProcess"]["stderr"]["bytes"] == 0, "native-failed")
        raw = (out / "native.stdout").read_bytes()
        require(0 < len(raw) <= 131072, "native-observation-size")
        native = json.loads(raw)
        (out / "native-observation.json").write_bytes(raw)
        receipt["nativeObservation"] = pin(out / "native-observation.json")
        verify(native, "solace.ui003.native-resolver.v1")
        receipt["nativeStatus"] = "Pass"

        stage = "browser-prerequisite"
        browser_bin = a.browser_executable.resolve()
        require(browser_bin.is_file() and pin(browser_bin)["sha256"] == BROWSER_SHA, stage)
        receipt["browserArtifact"] = pin(browser_bin)
        receipt["playwright"] = importlib.metadata.version("playwright")
        require(receipt["playwright"] == "1.62.0", "playwright-version")
        from playwright.sync_api import sync_playwright
        served = {
            "/": ((FIXTURES / "browser.html").read_bytes(), "text/html; charset=utf-8"),
            "/browser-resolver.mjs": ((FIXTURES / "browser-resolver.mjs").read_bytes(), "text/javascript; charset=utf-8"),
            "/packed-tokens.mjs": (artifact.read_bytes(), "text/javascript; charset=utf-8"),
        }
        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_args):
                pass
            def do_GET(self):
                if self.path == "/favicon.ico":
                    self.send_response(204); self.end_headers(); return
                if self.path not in served:
                    self.send_error(404); return
                data, media = served[self.path]
                self.send_response(200)
                self.send_header("Content-Type", media)
                self.send_header("Content-Length", str(len(data)))
                self.send_header("Cache-Control", "no-store")
                self.end_headers()
                self.wfile.write(data)
        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True)
        thread.start()
        origin = f"http://127.0.0.1:{server.server_address[1]}"
        try:
            with sync_playwright() as pw:
                stage = "browser-launch"
                browser = pw.chromium.launch(executable_path=str(browser_bin), headless=True,
                                             chromium_sandbox=True, args=["--enable-automation"], timeout=60000)
                try:
                    stage = "browser-sandbox"
                    args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == BROWSER_VERSION and not any(
                        "--no-sandbox" in item or "--disable-setuid-sandbox" in item for item in args), stage)
                    receipt.update({"browserStatus": "Fail", "browserVersion": browser.version,
                                    "sandboxActualArgsVerified": True, "browserExecuted": True})
                    ctx = browser.new_context()
                    try:
                        stage = "browser-runtime"
                        requests, errors, console = [], [], []
                        local = lambda url: url in {origin + path for path in [*served, "/favicon.ico"]}
                        ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = ctx.new_page()
                        page.on("request", lambda item: requests.append(item.url))
                        page.on("pageerror", lambda _error: errors.append("pageerror"))
                        page.on("console", lambda item: console.append(item.type))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.wait_for_function("typeof window.ui003Observation === 'object'", timeout=30000)
                        observed = page.evaluate("window.ui003Observation")
                        browser_raw = json.dumps(observed, sort_keys=True, separators=(",", ":"), allow_nan=False).encode() + b"\n"
                        require(0 < len(browser_raw) <= 131072, "browser-observation-size")
                        (out / "browser-observation.json").write_bytes(browser_raw)
                        receipt["browserObservation"] = pin(out / "browser-observation.json")
                        receipt.update({"allRequestsLocal": all(map(local, requests)),
                                        "requestPaths": [url[len(origin):] for url in requests if local(url)],
                                        "pageErrorCount": len(errors), "consoleCount": len(console)})
                        require(receipt["allRequestsLocal"] and set(served).issubset(receipt["requestPaths"])
                                and not errors and not console, "local-clean-browser")
                        verify(observed, "solace.ui003.browser-resolver.v1")
                        receipt["browserStatus"] = "Pass"
                    finally:
                        ctx.close()
                finally:
                    browser.close()
        finally:
            server.shutdown()
            server.server_close()
            thread.join(5)
        stage = "cross-target-comparison"
        for native_mode, browser_mode in zip(native["snapshots"], observed["snapshots"], strict=True):
            require(native_mode["mode"] == browser_mode["mode"], "paired-mode")
            for left, right in zip(native_mode["roles"], browser_mode["roles"], strict=True):
                require(left["role"] == right["role"] and left["value"] == right["value"]
                        and abs(left["relativeLuminance"] - right["relativeLuminance"]) <= TOLERANCE,
                        "paired-role-luminance")
        require(native["negative"] == observed["negative"], "paired-missing-role")
        stage = "post-source-and-artifact"
        require(source_identity() == source and pin(artifact) == receipt["packedArtifact"]
                and verify_packed_manifest(metafile, artifact) == receipt["packedEntrypointManifest"]
                and pin(bun) == {k: receipt["bun"][k] for k in ("bytes", "sha256")}
                and pin(browser_bin) == receipt["browserArtifact"], stage)
        receipt.update({"status": "Pass", "sourceAndPackedArtifactUnchanged": True,
                        "matchedModes": 2, "matchedRoles": 26, "matchedMissingRoleControls": 2})
    except Exception as error:
        receipt["failureStage"] = stage
        receipt["failureClass"] = type(error).__name__
        if receipt["browserStatus"] == "Not run" and receipt["nativeStatus"] == "Pass":
            receipt["status"] = "Hold"
    (out / "resolver-receipt.json").write_text(json.dumps(receipt, sort_keys=True, separators=(",", ":")) + "\n")
    print(receipt["status"], receipt.get("failureStage", "complete"))
    return 0 if receipt["status"] == "Pass" else 4 if receipt["status"] in ("Not run", "Hold") else 2


if __name__ == "__main__":
    raise SystemExit(main())
