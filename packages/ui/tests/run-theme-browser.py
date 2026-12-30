"""Observe the opted-in CSS in a real isolated browser (original fixture only)."""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import json
from pathlib import Path
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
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
BROWSER_SHA256 = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION = "156.0.8078.159"
ROLES = list(EXPECTED["light"])
SCOPES = ["primary", "nested", "sibling", "outside"]
CONTENTS = ["primary-content", "nested-content", "sibling-content", "outside-content"]
CONTROLS = ["primary-control", "nested-control", "sibling-control"]


def require(condition, label):
    if not condition:
        raise ValueError(label)


def pin(path):
    raw = path.read_bytes()
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def source_identity():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    names = [
        "packages/ui/src/tokens.ts", "packages/ui/src/theme.css",
        "packages/ui/tests/tokens.test.ts",
        "packages/ui/tests/theme-scope.html", "packages/ui/tests/run-theme-browser.py",
        "packages/ui/tests/standalone-consumer.ts", "packages/ui/tests/consumer-import.test.ts",
        "packages/ui/tests/token-observations.ts", "packages/ui/tests/provenance.json",
        "packages/ui/package.json", "packages/ui/tsconfig.json", "packages/ui/tsconfig.test.json",
        "packages/ui/README.md", "docs/design/monochrome-token-contract.md", "bun.lock",
    ]
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
            "pins": {name: pin(ROOT / name) for name in names}}


def observe(page):
    return page.evaluate("""({roles,scopes,contents,controls}) => {
        const get = id => document.getElementById(id);
        const style = id => getComputedStyle(get(id));
        const variables = id => Object.fromEntries(roles.map(role =>
            [role, style(id).getPropertyValue('--solace-' + role).trim()]));
        return {
          scopes: Object.fromEntries(scopes.map(id => [id, variables(id)])),
          contents: Object.fromEntries(contents.map(id => [id, {
            inlineStyle: get(id).getAttribute('style'),
            text: get(id).textContent, color: style(id).color,
            backgroundColor: style(id).backgroundColor,
            forcedColorAdjust: style(id).forcedColorAdjust,
          }])),
          controls: Object.fromEntries(controls.map(id => [id, {
            color: style(id).color, backgroundColor: style(id).backgroundColor,
          }])),
          forcedColorsActive: matchMedia('(forced-colors: active)').matches,
        };
    }""", {"roles": ROLES, "scopes": SCOPES, "contents": CONTENTS, "controls": CONTROLS})


def rgb(hex_color):
    return "rgb({}, {}, {})".format(*(int(hex_color[i:i + 2], 16) for i in (1, 3, 5)))


def check(phase, actual, modes, initial):
    absent = dict.fromkeys(ROLES, "")
    for scope, mode in zip(SCOPES, modes, strict=True):
        require(actual["scopes"][scope] == (absent if mode is None else EXPECTED[mode]),
                phase + "-scope-" + scope)
    require(actual["contents"] == initial["contents"], phase + "-authored-content")
    if modes[0] is not None:
        for control, mode in zip(CONTROLS, modes[:3], strict=True):
            tokens = EXPECTED[mode]
            require(actual["controls"][control] == {
                "color": rgb(tokens["text"]), "backgroundColor": rgb(tokens["canvas"]),
            }, phase + "-" + control)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--browser-executable", type=Path, required=True)
    p.add_argument("--receipt-dir", type=Path, required=True)
    a = p.parse_args()
    out = a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):
        raise SystemExit("fresh external receipt directory required")
    out.mkdir()
    receipt = {"schema": "solace.ui002-theme-scope-browser.v1", "status": "Not run",
               "scope": "actual original synthetic scoped CSS variables; no product UI or accessibility claim",
               "browserExecuted": False, "observations": {}}
    stage = "optimized-python-refused"
    try:
        require(__debug__, stage)
        stage = "source-identity"
        before = source_identity()
        receipt["source"] = before
        stage = "browser-prerequisite"
        browser_bin = a.browser_executable.resolve()
        require(browser_bin.is_file() and pin(browser_bin)["sha256"] == BROWSER_SHA256, stage)
        receipt["browserArtifact"] = pin(browser_bin)
        receipt["playwright"] = importlib.metadata.version("playwright")
        require(receipt["playwright"] == "1.62.0", "playwright-version")
        stage = "local-fixture"
        # Only this original fixed HTML/CSS, no arbitrary path or network source.
        served = {
            "/": ((HERE / "theme-scope.html").read_bytes(), "text/html; charset=utf-8"),
            "/theme.css": ((HERE.parent / "src/theme.css").read_bytes(), "text/css; charset=utf-8"),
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
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                stage = "browser-launch"
                browser = pw.chromium.launch(
                    executable_path=str(browser_bin), headless=True,
                    chromium_sandbox=True, args=["--enable-automation"], timeout=60000,
                )
                try:
                    stage = "sandbox"
                    args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == BROWSER_VERSION and not any(
                        "--no-sandbox" in item or "--disable-setuid-sandbox" in item for item in args), stage)
                    receipt.update({"status": "Fail", "browserExecuted": True,
                                    "browserVersion": browser.version, "sandboxActualArgsVerified": True,
                                    "viewport": {"width": 1024, "height": 768}})
                    ctx = browser.new_context(viewport=receipt["viewport"])
                    try:
                        requests, errors, console = [], [], []
                        local = lambda url: url in {origin + path for path in ["/", "/theme.css", "/favicon.ico"]}
                        ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = ctx.new_page()
                        page.on("request", lambda item: requests.append(item.url))
                        page.on("pageerror", lambda _error: errors.append("pageerror"))
                        page.on("console", lambda item: console.append(item.type))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        stage = "before-opt-in"
                        initial = observe(page)
                        receipt["observations"][stage] = initial
                        check(stage, initial, [None] * 4, initial)
                        require(len({row["color"] for row in initial["contents"].values()}) == 4,
                                "authored-distinct-colors")
                        stage = "opt-in-css"
                        page.add_style_tag(url=origin + "/theme.css")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        check(stage, actual, ["light", "dark", "dark", None], initial)
                        stage = "switch-primary"
                        page.locator("#primary").evaluate("(node) => node.dataset.solaceTheme = 'dark'")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        check(stage, actual, ["dark", "dark", "dark", None], initial)
                        stage = "switch-nested"
                        page.locator("#nested").evaluate("(node) => node.dataset.solaceTheme = 'light'")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        check(stage, actual, ["dark", "light", "dark", None], initial)
                        stage = "inherit-parent"
                        page.locator("#nested").evaluate("(node) => node.removeAttribute('data-solace-theme')")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        check(stage, actual, ["dark", "dark", "dark", None], initial)
                        stage = "restore-primary"
                        page.locator("#primary").evaluate("(node) => node.dataset.solaceTheme = 'light'")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        check(stage, actual, ["light", "light", "dark", None], initial)
                        stage = "forced-colors"
                        page.emulate_media(forced_colors="active")
                        actual = observe(page)
                        receipt["observations"][stage] = actual
                        require(actual["forcedColorsActive"], "forced-colors-active")
                        for key in CONTENTS:
                            require(actual["contents"][key]["inlineStyle"] == initial["contents"][key]["inlineStyle"]
                                    and actual["contents"][key]["text"] == initial["contents"][key]["text"]
                                    and actual["contents"][key]["forcedColorAdjust"] == "auto", "forced-colors-content")
                        # The UA may override computed colors in forced-colors mode.
                        # Do not treat those system choices as author edits.
                        receipt.update({"allRequestsLocal": all(map(local, requests)),
                                        "requestPaths": [url[len(origin):] for url in requests if local(url)],
                                        "pageErrorCount": len(errors), "consoleCount": len(console)})
                        require(receipt["allRequestsLocal"] and not errors and not console, "local-clean-browser")
                    finally:
                        ctx.close()
                finally:
                    browser.close()
        finally:
            server.shutdown()
            server.server_close()
            thread.join(5)
        stage = "post-source-identity"
        require(source_identity() == before and pin(browser_bin) == receipt["browserArtifact"], stage)
        receipt.update({"status": "Pass", "sourceUnchanged": True})
    except Exception as error:
        receipt["failureStage"] = stage
        receipt["failureClass"] = type(error).__name__
    (out / "browser-receipt.json").write_text(json.dumps(receipt, sort_keys=True, separators=(",", ":")) + "\n")
    print(receipt["status"], receipt.get("failureStage", "complete"))
    return 0 if receipt["status"] == "Pass" else 4 if receipt["status"] == "Not run" else 2


if __name__ == "__main__":
    # Explicit non-assert optimized-Python guard, so checks cannot be skipped.
    raise SystemExit(main())
