"""Run genuine React SSR and hydration of only the original UI-004 local fixture."""
from argparse import ArgumentParser
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import json
import os
from pathlib import Path
import subprocess
import threading

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
UI = HERE.parents[1]
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION = "156.0.8078.159"
# Literal independent oracle from UI-001; do not import product token values.
ROLES = ["canvas", "surface", "surface-raised", "text", "text-secondary", "border",
         "focus", "hover", "pressed", "selection", "selection-mark", "solid-surface", "solid-text"]
VALUES = {
    "light": dict(zip(ROLES, ["#ffffff", "#f5f5f5", "#ebebeb", "#171717", "#525252",
                              "#666666", "#171717", "#e5e5e5", "#d4d4d4", "#d4d4d4",
                              "#171717", "#171717", "#ffffff"], strict=True)),
    "dark": dict(zip(ROLES, ["#111111", "#1d1d1d", "#2a2a2a", "#f5f5f5", "#c7c7c7",
                             "#a0a0a0", "#f5f5f5", "#333333", "#414141", "#414141",
                             "#f5f5f5", "#f5f5f5", "#111111"], strict=True)),
}
SCOPES = ["light", "dark", "system", "nested", "outside"]
QUERY = "(prefers-color-scheme: dark)"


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
        "bun.lock", "package.json", "packages/ui/package.json",
        "packages/ui/tsconfig.json", "packages/ui/tsconfig.test.json",
        "packages/ui/tsconfig.web.json", "packages/ui/tsconfig.web-test.json",
        "packages/ui/src/tokens.ts", "packages/ui/src/token-data.ts",
        "packages/ui/src/theme.css", "packages/ui/src/ThemeProvider.tsx",
        "packages/ui/tests/theme-scope.test.tsx",
        "docs/design/monochrome-token-contract.md",
        *[str((HERE / name).relative_to(ROOT)) for name in (
            "dependency-pins-v1.json", "provenance.json", "fixture.tsx", "server.tsx",
            "client.tsx", "authored-swatch.svg", "run-theme-provider.py",
        )],
    ]
    pins = {name: pin(ROOT / name) for name in names}
    provenance = json.loads((HERE / "provenance.json").read_text())
    for item in provenance["inputs"] + provenance["acceptedSourcePins"]:
        require(item["path"] in pins and pins[item["path"]] == {
            "bytes": item["bytes"], "sha256": item["sha256"]}, "fixture-provenance")
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"),
            "pins": pins}


def installed_dependencies():
    rows = json.loads((HERE / "dependency-pins-v1.json").read_text())
    lock = (ROOT / "bun.lock").read_text()
    actual = []
    for row in rows:
        name, version = row["name"], row["version"]
        require(row["integrity"] in lock and name + "@" + version in lock
                and row["license"] == "MIT" and not row["installLifecycleScripts"], "locked-dependency")
        candidates = list((ROOT / "node_modules/.bun").glob(
            name.replace("/", "+") + "@" + version + "*/node_modules/" + name + "/package.json"))
        require(len(candidates) == 1 and candidates[0].is_file()
                and candidates[0].resolve().is_relative_to(ROOT), "installed-package-path")
        observed = json.loads(candidates[0].read_text())
        require(observed["name"] == name and observed["version"] == version
                and observed.get("license") == row["license"], "installed-package-metadata")
        actual.append({"name": name, "version": version, "packageManifest": pin(candidates[0]),
                       "integrity": row["integrity"]})
    return actual


# Test-only transparent observation of genuine browser MQL registrations.
# Keep native calls/return values unchanged; restore original descriptors at end.
PROBE = """query => {
  const proto = MediaQueryList.prototype;
  const addOwn = Object.getOwnPropertyDescriptor(proto, 'addEventListener');
  const removeOwn = Object.getOwnPropertyDescriptor(proto, 'removeEventListener');
  const originalAdd = proto.addEventListener, originalRemove = proto.removeEventListener;
  let adds = 0, removes = 0, invalid = 0;
  const active = new Map();
  Object.defineProperty(proto, 'addEventListener', {configurable:true, writable:true,
    value:function(type, listener, ...rest) {
      const returned = Reflect.apply(originalAdd, this, [type, listener, ...rest]);
      if (type === 'change' && this.media === query) {
        let listeners = active.get(this);
        if (!listeners) active.set(this, listeners = new Set());
        if (listeners.has(listener)) invalid++;
        listeners.add(listener); adds++;
      }
      return returned;
    }});
  Object.defineProperty(proto, 'removeEventListener', {configurable:true, writable:true,
    value:function(type, listener, ...rest) {
      const returned = Reflect.apply(originalRemove, this, [type, listener, ...rest]);
      if (type === 'change' && this.media === query) {
        const listeners = active.get(this);
        if (!listeners || !listeners.delete(listener)) invalid++;
        if (listeners && listeners.size === 0) active.delete(this);
        removes++;
      }
      return returned;
    }});
  const originalNodes = Object.fromEntries(
    ['light','dark','system','nested','outside'].map(name => [name, document.getElementById(name+'-scope')]));
  window.themeProbe = {
    listeners: () => ({adds, removes, invalid, active:[...active.values()].reduce((n,s)=>n+s.size,0)}),
    identity: () => Object.fromEntries(Object.entries(originalNodes).map(([name,node]) =>
      [name, {same: document.getElementById(name+'-scope') === node, connected: node.isConnected}])),
    restore: () => {
      if (addOwn) Object.defineProperty(proto, 'addEventListener', addOwn);
      else delete proto.addEventListener;
      if (removeOwn) Object.defineProperty(proto, 'removeEventListener', removeOwn);
      else delete proto.removeEventListener;
      return proto.addEventListener === originalAdd && proto.removeEventListener === originalRemove;
    },
  };
}"""


def observe(page):
    return page.evaluate("""({roles,scopes,query}) => {
      const rows = {};
      for (const name of scopes) {
        const section = document.getElementById(name+'-scope');
        if (!section) { rows[name] = null; continue; }
        const author = document.getElementById(name+'-authored');
        const image = document.getElementById(name+'-image');
        const chrome = document.getElementById(name+'-chrome');
        const scopeStyle = getComputedStyle(section), authorStyle = getComputedStyle(author);
        const imageStyle = getComputedStyle(image), chromeStyle = getComputedStyle(chrome);
        const canvas = document.createElement('canvas');
        canvas.width = image.naturalWidth; canvas.height = image.naturalHeight;
        const ctx = canvas.getContext('2d'); ctx.drawImage(image,0,0);
        // One actual row read preserves both pixel witnesses without repeated-readback advisory.
        const pixels = ctx.getImageData(0,8,image.naturalWidth,1).data;
        const rgba = x => [...pixels.slice(4*x,4*x+4)];
        rows[name] = {
          theme:section.closest('[data-solace-theme]')?.getAttribute('data-solace-theme') ?? null,
          tokens:Object.fromEntries(roles.map(role=>[role,scopeStyle.getPropertyValue('--solace-'+role).trim()])),
          chrome:{color:chromeStyle.color,backgroundColor:chromeStyle.backgroundColor},
          author:{style:author.getAttribute('style'),text:author.textContent,color:authorStyle.color,
            backgroundColor:authorStyle.backgroundColor,forcedColorAdjust:authorStyle.forcedColorAdjust},
          image:{src:image.getAttribute('src'),alt:image.alt,size:[image.naturalWidth,image.naturalHeight],
            complete:image.complete,filter:imageStyle.filter,opacity:imageStyle.opacity,
            colors:[rgba(3),rgba(20)]},
        };
      }
      return {
        rows, listeners:themeProbe.listeners(), identity:themeProbe.identity(), systemDark:matchMedia(query).matches,
        globalTheme:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')],
        hydration:window.themeFixture?.state() ?? null,
      };
    }""", {"roles": ROLES, "scopes": SCOPES, "query": QUERY})


def rgb(value):
    return "rgb({}, {}, {})".format(*(int(value[i:i+2], 16) for i in (1, 3, 5)))


def check(label, actual, modes, initial, listeners, system_dark, live):
    require(actual["globalTheme"] == [None, None] and actual["systemDark"] == system_dark,
            label + "-host-theme")
    require(actual["listeners"] == {"adds": listeners[0], "removes": listeners[1],
                                     "active": listeners[2], "invalid": 0}, label + "-listeners")
    expected_image = {"src": "/authored-swatch.svg", "alt": "Two colored bands",
                      "size": [24, 16], "complete": True, "filter": "none", "opacity": "1",
                      "colors": [[209, 75, 40, 255], [36, 82, 190, 255]]}
    for name, mode in zip(SCOPES, modes, strict=True):
        row = actual["rows"][name]
        if mode == "absent":
            require(row is None and actual["identity"][name] == {"same": False, "connected": False},
                    label + "-disposed-" + name)
            continue
        require(row["theme"] == mode and actual["identity"][name] == {"same": True, "connected": True},
                label + "-scope-" + name)
        tokens = VALUES[mode] if mode else dict.fromkeys(ROLES, "")
        require(row["tokens"] == tokens, label + "-token-" + name)
        if mode:
            require(row["chrome"] == {"color": rgb(tokens["text"]), "backgroundColor": rgb(tokens["canvas"])},
                    label + "-chrome-" + name)
        require(row["author"] == initial["rows"][name]["author"]
                and row["author"]["color"] == "rgb(192, 69, 33)"
                and row["author"]["backgroundColor"] == "rgb(37, 70, 172)"
                and row["author"]["text"] == "Authored color"
                and row["author"]["forcedColorAdjust"] == "auto"
                and row["image"] == expected_image, label + "-authored-" + name)
    if live is None:
        require(actual["hydration"] is None, label + "-not-hydrated")
    else:
        require(sorted(actual["hydration"]["hydrated"]) == ["dark", "light", "system"]
                and actual["hydration"]["live"] == live
                and not actual["hydration"]["recoverableErrors"], label + "-hydration")


def main():
    parser = ArgumentParser()
    parser.add_argument("--browser-executable", type=Path, required=True)
    parser.add_argument("--bun-executable", type=Path, required=True)
    parser.add_argument("--receipt-dir", type=Path, required=True)
    a = parser.parse_args()
    out = a.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):
        raise SystemExit("fresh external receipt directory required")
    out.mkdir()
    receipt = {"schema": "solace.ui004-theme-provider-browser.v1", "actualStatus": "Not run",
               "scope": "Actual isolated synthetic React server rendering, browser hydration, scoping and media lifetime; no product, desktop or native claim.",
               "browserExecuted": False, "steps": [], "observations": {}}
    stage = "optimized-python-refused"
    try:
        require(__debug__, stage)
        stage = "source-identity"
        source = source_identity()
        receipt["source"] = source
        stage = "tool-prerequisite"
        bun, binary = a.bun_executable.resolve(), a.browser_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"] == BUN_SHA, "bun-identity")
        require(binary.is_file() and pin(binary)["sha256"] == BROWSER_SHA, "browser-identity")
        require(subprocess.check_output([str(bun), "--revision"], text=True).strip()
                == "1.5.0+9749a871a", "bun-version")
        require(importlib.metadata.version("playwright") == "1.62.0", "playwright-version")
        receipt.update({"bunArtifact": pin(bun), "browserArtifact": pin(binary),
                        "bunRevision": "1.5.0+9749a871a", "playwright": "1.62.0",
                        "installedDependencies": installed_dependencies()})
        env = dict(os.environ, NODE_ENV="production")
        stage = "actual-ssr"
        proc = subprocess.run([str(bun), str(HERE / "server.tsx")], cwd=UI, env=env,
                              capture_output=True, timeout=60)
        (out / "ssr.html").write_bytes(proc.stdout)
        (out / "ssr-stderr.log").write_bytes(proc.stderr)
        receipt["steps"].append({"id": stage, "exitCode": proc.returncode,
                                 "html": pin(out / "ssr.html"), "stderr": pin(out / "ssr-stderr.log")})
        require(proc.returncode == 0 and not proc.stderr, stage)
        stage = "actual-client-build"
        proc = subprocess.run([str(bun), "build", str(HERE / "client.tsx"), "--target=browser",
                               "--format=esm", "--production", "--outfile", str(out / "client.js"),
                               "--metafile=" + str(out / "client-metafile.json")],
                              cwd=UI, env=env, capture_output=True, timeout=60)
        (out / "client-build.log").write_bytes(proc.stdout + proc.stderr)
        receipt["steps"].append({"id": stage, "exitCode": proc.returncode,
                                 "log": pin(out / "client-build.log")})
        require(proc.returncode == 0 and (out / "client.js").is_file()
                and (out / "client-metafile.json").is_file(), stage)
        receipt["clientArtifact"] = pin(out / "client.js")
        receipt["clientMetafile"] = pin(out / "client-metafile.json")
        stage = "local-host"
        served = {
            "/": ((out / "ssr.html").read_bytes(), "text/html; charset=utf-8"),
            "/theme.css": ((UI / "src/theme.css").read_bytes(), "text/css; charset=utf-8"),
            "/authored-swatch.svg": ((HERE / "authored-swatch.svg").read_bytes(), "image/svg+xml"),
            "/client.js": ((out / "client.js").read_bytes(), "text/javascript; charset=utf-8"),
        }

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *_):
                pass

            def do_GET(self):
                if self.path == "/favicon.ico":
                    self.send_response(204)
                    self.end_headers()
                    return
                if self.path not in served:
                    self.send_error(404)
                    return
                data, mime = served[self.path]
                self.send_response(200)
                self.send_header("Content-Type", mime)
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
                browser = pw.chromium.launch(executable_path=str(binary), headless=True,
                                             chromium_sandbox=True, args=["--enable-automation"], timeout=60000)
                try:
                    args = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == BROWSER_VERSION and not any(
                        "--no-sandbox" in item or "--disable-setuid-sandbox" in item for item in args), "actual-sandbox")
                    receipt.update({"actualStatus": "Fail", "browserExecuted": True, "browserVersion": browser.version,
                                    "sandboxActualArgsVerified": True, "viewport": {"width": 900, "height": 600},
                                    "devicePixelRatio": 1})
                    ctx = browser.new_context(viewport=receipt["viewport"], device_scale_factor=1, color_scheme="dark")
                    try:
                        requests, errors, console = [], [], []
                        local = lambda url: url in {origin + path for path in [*served, "/favicon.ico"]}
                        ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = ctx.new_page()
                        page.on("request", lambda item: requests.append(item.url))
                        page.on("pageerror", lambda _: errors.append("pageerror"))
                        page.on("console", lambda item: console.append(item.type))
                        stage = "server-html-before-hydration"
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.evaluate(PROBE, QUERY)
                        initial = observe(page)
                        receipt["observations"][stage] = initial
                        check(stage, initial, ["light","dark","light","light",None], initial, (0,0,0), True, None)
                        page.screenshot(path=str(out / "before-hydration.png"))
                        all_live = ["light", "dark", "system"]

                        def record(name, modes, counts, dark, live=all_live):
                            page.wait_for_function("""({scopes,modes,counts}) => {
                              const matches = scopes.every((name,i) => {
                                const section = document.getElementById(name+'-scope');
                                return modes[i] === 'absent' ? !section : section &&
                                  (section.closest('[data-solace-theme]')?.getAttribute('data-solace-theme') ?? null) === modes[i];
                              });
                              const s = themeProbe.listeners();
                              return matches && s.adds === counts[0] && s.removes === counts[1] && s.active === counts[2];
                            }""", arg={"scopes": SCOPES, "modes": modes, "counts": counts}, timeout=10000)
                            current = observe(page)
                            receipt["observations"][name] = current
                            check(name, current, modes, initial, counts, dark, live)

                        stage = "hydrate"
                        page.add_script_tag(url=origin + "/client.js", type="module")
                        page.wait_for_function("window.themeFixture && themeFixture.state().hydrated.length === 3", timeout=10000)
                        record(stage, ["light","dark","dark","light",None], (1,0,1), True)
                        page.screenshot(path=str(out / "hydrated-system-dark.png"))
                        stage = "system-light"
                        page.emulate_media(color_scheme="light")
                        record(stage, ["light","dark","light","light",None], (1,0,1), False)
                        page.screenshot(path=str(out / "system-light.png"))
                        stage = "system-dark"
                        page.emulate_media(color_scheme="dark")
                        record(stage, ["light","dark","dark","light",None], (1,0,1), True)
                        stage = "controlled-explicit"
                        page.evaluate("themeFixture.setPreference('system','light')")
                        record(stage, ["light","dark","light","light",None], (1,1,0), True)
                        stage = "explicit-ignores-media-light"
                        page.emulate_media(color_scheme="light")
                        record(stage, ["light","dark","light","light",None], (1,1,0), False)
                        stage = "explicit-ignores-media-dark"
                        page.emulate_media(color_scheme="dark")
                        record(stage, ["light","dark","light","light",None], (1,1,0), True)
                        stage = "return-to-system"
                        page.evaluate("themeFixture.setPreference('system','system')")
                        record(stage, ["light","dark","dark","light",None], (2,1,1), True)
                        stage = "dispose-system"
                        page.evaluate("themeFixture.dispose('system')")
                        record(stage, ["light","dark","absent","absent",None], (2,2,0), True, ["light","dark"])
                        stage = "disposed-ignores-media"
                        page.emulate_media(color_scheme="light")
                        record(stage, ["light","dark","absent","absent",None], (2,2,0), False, ["light","dark"])
                        stage = "dispose-explicit"
                        page.evaluate("themeFixture.dispose('light'); themeFixture.dispose('dark')")
                        record(stage, ["absent","absent","absent","absent",None], (2,2,0), False, [])
                        stage = "probe-restoration"
                        require(page.evaluate("themeProbe.restore()"), stage)
                        receipt["probeRestored"] = True
                        receipt.update({"allRequestsLocal": all(map(local, requests)),
                                        "requestPaths": [url[len(origin):] for url in requests if local(url)],
                                        "pageErrorCount": len(errors), "consoleCount": len(console),
                                        "consoleTypes": console})
                        require(receipt["allRequestsLocal"] and not errors and not console, "local-clean-browser")
                    finally:
                        ctx.close()
                finally:
                    browser.close()
        finally:
            server.shutdown()
            server.server_close()
            thread.join(5)
        stage = "post-source-and-artifact"
        require(source_identity() == source and installed_dependencies() == receipt["installedDependencies"]
                and pin(bun) == receipt["bunArtifact"] and pin(binary) == receipt["browserArtifact"]
                and pin(out / "client.js") == receipt["clientArtifact"]
                and pin(out / "client-metafile.json") == receipt["clientMetafile"]
                and (out / "ssr.html").read_bytes() == served["/"][0], stage)
        receipt["screenshots"] = {name: pin(out / name) for name in (
            "before-hydration.png", "hydrated-system-dark.png", "system-light.png")}
        receipt.update({"actualStatus": "Pass", "sourceInputsArtifactsUnchanged": True})
    except Exception as error:
        receipt["failureStage"] = stage
        receipt["failureClass"] = type(error).__name__
        # Finite check labels only; do not embed local paths or arbitrary exception messages.
        if isinstance(error, ValueError) and str(error).isascii() and str(error).replace("-", "").isalnum():
            receipt["failedCheck"] = str(error)[:120]
    (out / "browser-receipt.json").write_text(json.dumps(receipt, sort_keys=True, separators=(",", ":"))+"\n")
    print(receipt["actualStatus"], receipt.get("failureStage", "complete"), receipt.get("failedCheck", ""))
    return 0 if receipt["actualStatus"] == "Pass" else 4 if receipt["actualStatus"] == "Not run" else 2


if __name__ == "__main__":
    raise SystemExit(main())
