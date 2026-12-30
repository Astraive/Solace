"""Actual isolated original UI-012 browser fixture; DOM/AX semantics, not AT speech."""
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
    provenance = json.loads((HERE / "provenance.json").read_text())
    require(provenance["issue"] == 225 and provenance["target"] == "original-local-react-status-browser-v1", "provenance-scope")
    pins = {}
    for item in provenance["sourceInputs"]:
        relative = item["path"]
        require(relative not in pins and not (ROOT / relative).is_symlink()
                and (ROOT / relative).resolve().is_relative_to(ROOT), "source-input-path")
        actual = pin(ROOT / relative)
        require(actual == item["identity"], "source-input-identity")
        pins[relative] = actual
    dependency = provenance["acceptedDependencyOnlySource"]
    accepted = provenance["acceptedMainSource"]
    for source in (dependency, accepted):
        require(git("rev-parse", source["revision"] + "^{tree}") == source["tree"]
                and subprocess.run(["git", "merge-base", "--is-ancestor", source["revision"], "HEAD"],
                                   cwd=ROOT, check=False).returncode == 0, "accepted-dependency-source")
    require(pin(ROOT / "bun.lock")["sha256"] == accepted["bunLockSha256"], "exact-accepted-lock")
    for item in provenance["acceptedSourcePins"]:
        raw = subprocess.check_output(["git", "show", accepted["revision"] + ":" + item["path"]], cwd=ROOT)
        require({"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()} == item["identity"], "accepted-source-input")
        if item["currentEquivalent"]:
            require(pins[item["path"]] == item["identity"], "unchanged-accepted-input")
    pins[str((HERE / "provenance.json").relative_to(ROOT))] = pin(HERE / "provenance.json")
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"), "pins": pins}


def installed_dependencies():
    expected = {
        "@ui-sdk/core": ("0.1.0-beta.26", "059d00c4cb3d031dd931bae3165d056a1f46f1d2f47a7cec7dbc45c5aad6905c"),
        "@ui-sdk/react": ("0.1.0-beta.26", "547b8f1654bd2946dd8923b2d184a91e32106e0aafd251fa4009afb64f4b44d4"),
        "react": ("19.3.1", None), "react-dom": ("19.3.1", None),
    }
    result = {}
    lock = (ROOT / "bun.lock").read_text()
    for name, (version, manifest_sha) in expected.items():
        path = (UI / "node_modules" / name / "package.json").resolve(strict=True)
        require(path.is_relative_to(ROOT) and f"{name}@{version}" in lock, "installed-package-path")
        body = json.loads(path.read_text())
        identity = pin(path)
        require(body["name"] == name and body["version"] == version
                and (manifest_sha is None or identity["sha256"] == manifest_sha), "installed-package-identity")
        result[name] = {"version": version, "manifest": identity}
    root = (UI / "node_modules/@ui-sdk/react").resolve(strict=True)
    docs = {name: pin(root / name) for name in ("docs/components/toast.md", "dist/toast.d.ts")}
    require(docs["docs/components/toast.md"]["sha256"] == "50dc42b565ae8ab233a41b9f224d97109f66773f8f236bd0cd6854029a625d19"
            and docs["dist/toast.d.ts"]["sha256"] == "e2b77d8a73053be034a7a0931735053f594a0bb468508738347bfc9adec177df", "toast-version-docs")
    return {"packages": result, "reviewedToast": docs, "decision": "native passive live regions; no UI SDK import or second queue"}


PROBE = """() => {
  const region = document.querySelector('[data-solace-notification-region]');
  const channels = Object.fromEntries(['polite','urgent'].map(k=>[k,region.querySelector(`[data-solace-announcement=${k}]`)]));
  const buffered = []; let batches = 0;
  const entry = node => node.nodeType === Node.ELEMENT_NODE && node.hasAttribute('data-solace-announcement-sequence')
    ? [Number(node.getAttribute('data-solace-announcement-sequence')), node.textContent] : {kind:node.nodeType,text:node.textContent};
  const observers = Object.entries(channels).map(([channel,element])=>{
    const ob = new MutationObserver(records=>{
      batches++;
      for (const record of records) buffered.push({ channel, type:record.type,
        added:[...record.addedNodes].map(entry), removed:[...record.removedNodes].map(entry),
        value:record.type === 'characterData' ? record.target.textContent : null });
    });
    ob.observe(element,{childList:true,subtree:true,characterData:true}); return ob;
  });
  function paint(el) {const s=getComputedStyle(el);return {color:s.color,background:s.backgroundColor};}
  function authored(id) { const el=document.getElementById(id); return {...paint(el),style:el.getAttribute('style'),text:el.textContent}; }
  window.statusProbe = {
    snapshot() {
      const observations={};
      for(const [key,node] of Object.entries(channels)) {
        const current=region.querySelector(`[data-solace-announcement=${key}]`);
        const child=current.querySelector('[data-solace-announcement-sequence]');
        observations[key]={same:current===node, connected:node.isConnected, role:current.getAttribute('role'),
          atomic:current.getAttribute('aria-atomic'), explicitLive:current.getAttribute('aria-live'),
          value:child?[Number(child.dataset.solaceAnnouncementSequence),child.textContent]:null,
          hidden:current.hidden, display:getComputedStyle(current).display, visibility:getComputedStyle(current).visibility};
      }
      const editor=document.getElementById('editor');
      const items=[...region.querySelectorAll('[data-solace-notification-item]')].map(row=>{
        const button=row.querySelector('button');const glyph=row.querySelector('[data-solace-status-glyph]');
        const s=getComputedStyle(button);
        return {id:row.dataset.solaceNotificationId,tone:row.dataset.solaceStatusTone,urgency:row.dataset.solaceStatusUrgency,
          label:row.querySelector('[data-solace-status-label]').textContent,text:row.querySelector('[data-solace-status-text]').textContent,
          hasLive:row.querySelector('[role=status],[role=alert],[aria-live]')!==null,
          glyph:{value:glyph.textContent,hidden:glyph.getAttribute('aria-hidden')}, paint:paint(row),
          dismiss:{name:button.getAttribute('aria-label'),type:button.type,paint:paint(button),transition:s.transitionDuration,
            animation:s.animationName,focusVisible:button.matches(':focus-visible')}};
      });
      const inline=[...document.querySelectorAll('#inline-statuses [data-solace-status-message]')].map(node=>({
        tone:node.dataset.solaceStatusTone,urgency:node.dataset.solaceStatusUrgency,role:node.getAttribute('role'),
        label:node.querySelector('[data-solace-status-label]').textContent,text:node.querySelector('[data-solace-status-text]').textContent,
        glyph:node.querySelector('[data-solace-status-glyph]').textContent,paint:paint(node)}));
      const data={channels:observations,items,inline,mutations:buffered.splice(0),batches,editor:{value:editor.value,
        active:document.activeElement===editor, selection:[editor.selectionStart,editor.selectionEnd]},
        activeDismissId:document.activeElement?.closest('[data-solace-notification-item]')?.dataset.solaceNotificationId ?? null,
        authored:authored('authored'),outside:authored('outside'),theme:region.closest('[data-solace-theme]').dataset.solaceTheme,
        mediaReduced:matchMedia('(prefers-reduced-motion: reduce)').matches,
        globalTheme:[document.documentElement.getAttribute('data-solace-theme'),document.body.getAttribute('data-solace-theme')]};
      batches=0;return data;
    }, disconnect(){for(const ob of observers)ob.disconnect();delete window.statusProbe;return true;}
  };
}"""


def rgb(hex_color):
    return "rgb({}, {}, {})".format(*(int(hex_color[i:i+2], 16) for i in (1, 3, 5)))


def contrast(a, b):
    def lum(value):
        channels = [int(x) / 255 for x in value.removeprefix("rgb(").removesuffix(")").split(", ")]
        linear = [x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in channels]
        return sum(x * y for x, y in zip(linear, (0.2126, 0.7152, 0.0722), strict=True))
    high, low = sorted((lum(a), lum(b)), reverse=True)
    return (high + .05) / (low + .05)


def check_observation(actual, expected, oracle, initial, previous):
    label = expected["id"]
    require(actual["theme"] == expected["theme"] and actual["globalTheme"] == [None, None], label + "-scope")
    require(actual["mediaReduced"] == (expected["motion"] == "reduce"), label + "-media")
    require(actual["editor"] == {**oracle["editor"], "active": expected.get("editorActive", True)}, label + "-editor-focus-selection")
    require(actual["activeDismissId"] == ("import" if not expected.get("editorActive", True) else None), label + "-explicit-keyboard-focus")
    require(actual["authored"] == initial["authored"] and actual["outside"] == initial["outside"], label + "-authored-isolation")
    require(actual["authored"]["color"] == rgb("#c04521") and actual["authored"]["background"] == rgb("#2546ac")
            and actual["outside"]["color"] == rgb("#a8258f") and actual["outside"]["background"] == rgb("#2ab75d"), label + "-authored-colors")
    for channel, role in (("polite", "status"), ("urgent", "alert")):
        a = actual["channels"][channel]
        require(a == {"same": True, "connected": True, "role": role, "atomic": "true", "explicitLive": None,
                      "value": expected[channel], "hidden": False, "display": "block", "visibility": "visible"}, label + "-channel-" + channel)
    added, removed = [], []
    for record in actual["mutations"]:
        require(record["type"] == "childList" and record["value"] is None, label + "-mutation-kind")
        for node in record["added"]:
            require(isinstance(node, list) and len(node) == 2, label + "-mutation-shape")
            added.append([record["channel"], *node])
        for node in record["removed"]:
            require(isinstance(node, list) and len(node) == 2, label + "-mutation-shape")
            removed.append([record["channel"], *node])
    require(added == expected["added"], label + "-exact-added-announcements")
    expected_removed = [[event[0], *previous[event[0]]] for event in expected["added"] if previous and previous[event[0]]]
    require(removed == expected_removed, label + "-exact-removed-announcements")
    require(bool(actual["batches"]) == bool(expected["added"]) and (bool(actual["mutations"]) == bool(expected["added"])), label + "-mutation-callbacks")
    require([row["id"] for row in actual["items"]] == expected["items"], label + "-queue-order")
    colors = oracle["colors"][expected["theme"]]
    for row in actual["items"] + actual["inline"]:
        tone, urgency = row["tone"], row["urgency"]
        label_text = {"pending": "Pending:", "success": "Success:", "failure": "Error:"}[tone]
        require(row["label"] == label_text and bool(row["text"]) and (urgency != "urgent" or tone == "failure"), label + "-status-label")
        is_urgent = urgency == "urgent"
        expect_paint = {"color": rgb(colors["urgentText" if is_urgent else "normalText"]),
                        "background": rgb(colors["urgentBackground" if is_urgent else "normalBackground"])}
        require(row["paint"] == expect_paint, label + "-paint")
        row["textContrast"] = contrast(row["paint"]["color"], row["paint"]["background"])
        require(row["textContrast"] >= 4.5, label + "-contrast")
        if "dismiss" in row:
            require(not row["hasLive"] and row["glyph"]["hidden"] == "true", label + "-no-extra-live-glyph")
            button = row["dismiss"]
            require(button["name"] == "Dismiss " + label_text + " " + row["text"] and button["type"] == "button", label + "-dismiss-name")
            require(button["paint"] == {"color": rgb(colors["buttonText"]), "background": rgb(colors["buttonBackground"])}, label + "-button-paint")
            require(button["transition"] == ("0s" if expected["motion"] == "reduce" else "0.12s") and button["animation"] == "none", label + "-reduced-motion")
            button["contrast"] = contrast(button["paint"]["color"], button["paint"]["background"])
            require(button["contrast"] >= 4.5, label + "-button-contrast")
    require([row["role"] for row in actual["inline"]] == ["status", "status", "alert"], label + "-inline-roles")
    require(len(set(row["glyph"] for row in actual["inline"])) == 3, label + "-distinct-glyphs")


def focus_evidence(button, row_id, colors=None, forced=False):
    actual = button.evaluate("""el=>{
      const row=el.closest('[data-solace-notification-item]');const style=getComputedStyle(el);
      const probe=document.createElement('span');probe.style.color='Highlight';document.body.append(probe);
      const highlight=getComputedStyle(probe).color;probe.remove();
      return {id:row.dataset.solaceNotificationId,urgency:row.dataset.solaceStatusUrgency,
        focused:document.activeElement===el,visible:el.matches(':focus-visible'),name:el.getAttribute('aria-label'),
        outline:style.outlineStyle,width:style.outlineWidth,offset:style.outlineOffset,outlineColor:style.outlineColor,
        adjacent:getComputedStyle(row).backgroundColor,forcedColorAdjust:style.forcedColorAdjust,systemHighlight:highlight};
    }""")
    require(actual["id"] == row_id and actual["focused"] and actual["visible"] and actual["outline"] == "solid"
            and actual["width"] == "2px" and actual["offset"] == "2px", "keyboard-focus-outline")
    if forced:
        require(actual["outlineColor"] == actual["systemHighlight"] and actual["forcedColorAdjust"] == "auto", "system-highlight-focus")
    else:
        key = "urgentFocus" if actual["urgency"] == "urgent" else "normalFocus"
        surface = "urgentBackground" if actual["urgency"] == "urgent" else "normalBackground"
        require(actual["outlineColor"] == rgb(colors[key]) and actual["adjacent"] == rgb(colors[surface]), "focus-adjacent-paint")
        actual["adjacentContrast"] = contrast(actual["outlineColor"], actual["adjacent"])
        require(actual["adjacentContrast"] >= 3, "focus-adjacent-contrast")
    return actual


def main():
    parser = ArgumentParser()
    parser.add_argument("--browser-executable", type=Path, required=True)
    parser.add_argument("--bun-executable", type=Path, required=True)
    parser.add_argument("--receipt-dir", type=Path, required=True)
    args = parser.parse_args()
    out = args.receipt_dir.resolve()
    if out.exists() or out.is_relative_to(ROOT):
        raise SystemExit("fresh external receipt directory required")
    out.mkdir()
    receipt = {"schema": "solace.ui012-status-browser.v1", "actualStatus": "Not run", "browserExecuted": False,
               "scope": "Original isolated synthetic React DOM fixture; real live-region mutation/AX roles and keyboard focus, not screen reader speech, desktop/native device, or agent SDK actions.",
               "observations": [], "steps": []}
    stage = "optimized-python-refused"
    try:
        require(__debug__, stage)
        stage = "source-identity"
        source = source_identity()
        receipt["source"] = source
        expected = json.loads((HERE / "expected-v1.json").read_text())
        receipt["expectedFixture"] = pin(HERE / "expected-v1.json")
        stage = "tool-prerequisite"
        bun, binary = args.bun_executable.resolve(), args.browser_executable.resolve()
        require(bun.is_file() and pin(bun)["sha256"] == BUN_SHA, "bun-identity")
        require(binary.is_file() and pin(binary)["sha256"] == BROWSER_SHA, "browser-identity")
        require(subprocess.check_output([str(bun), "--revision"], text=True).strip() == "1.5.0+9749a871a", "bun-version")
        require(importlib.metadata.version("playwright") == "1.62.0", "playwright-version")
        receipt.update({"bunArtifact": pin(bun), "browserArtifact": pin(binary), "bunRevision": "1.5.0+9749a871a",
                        "playwright": "1.62.0", "installedDependencies": installed_dependencies()})
        stage = "actual-client-build"
        env = dict(os.environ, NODE_ENV="production")
        proc = subprocess.run([str(bun), "build", str(HERE / "client.tsx"), "--target=browser", "--format=esm", "--production",
                               "--outfile", str(out / "client.js"), "--metafile=" + str(out / "client-metafile.json")],
                              cwd=UI, env=env, capture_output=True, timeout=60)
        (out / "client-build.log").write_bytes(proc.stdout + proc.stderr)
        receipt["steps"].append({"id": stage, "exitCode": proc.returncode, "log": pin(out / "client-build.log")})
        require(proc.returncode == 0 and (out / "client.js").is_file() and (out / "client-metafile.json").is_file(), stage)
        receipt["clientArtifact"] = pin(out / "client.js")
        receipt["clientMetafile"] = pin(out / "client-metafile.json")
        meta = json.loads((out / "client-metafile.json").read_text())
        source_files = {"tests/status/client.tsx", "src/ThemeProvider.tsx", "src/status.tsx", "src/StatusMessage.tsx", "src/NotificationRegion.tsx", "src/notification-state.ts"}
        paths = set(meta["inputs"])
        require(source_files <= paths and all(p in source_files or (
            p.startswith("../../node_modules/.bun/") and any(f"/{name}/" in p for name in ("react", "react-dom", "scheduler"))) for p in paths), "client-closure-no-sdk")
        require(len(meta["outputs"]) == 1 and not next(iter(meta["outputs"].values()))["imports"], "client-closed-output")
        receipt["clientClosure"] = {"sourceInputs": sorted(source_files), "moduleCount": len(paths), "outputImports": 0, "vendorUiSdkImported": False}
        html = b'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Original status fixture</title><link rel="stylesheet" href="/theme.css"><link rel="stylesheet" href="/status.css"></head><body><div id="root"></div><script type="module" src="/client.js"></script></body></html>'
        served = {"/": (html, "text/html; charset=utf-8"), "/theme.css": ((UI / "src/theme.css").read_bytes(), "text/css"),
                  "/status.css": ((UI / "src/status.css").read_bytes(), "text/css"), "/client.js": ((out / "client.js").read_bytes(), "text/javascript")}
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                if self.path == "/favicon.ico":
                    self.send_response(204); self.end_headers(); return
                value = served.get(self.path)
                if not value:
                    self.send_error(404); return
                body, mime = value
                self.send_response(200); self.send_header("Content-Type", mime); self.send_header("Content-Length", str(len(body)))
                self.send_header("Cache-Control", "no-store"); self.end_headers(); self.wfile.write(body)
            def log_message(self, *_): pass
        server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        origin = f"http://127.0.0.1:{server.server_port}"
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                stage = "browser-launch"
                browser = pw.chromium.launch(executable_path=str(binary), headless=True, chromium_sandbox=True,
                                             args=["--enable-automation"], timeout=60000)
                try:
                    command = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == BROWSER_VERSION and not any("--no-sandbox" in v or "--disable-setuid-sandbox" in v for v in command), "actual-sandbox")
                    receipt.update({"actualStatus": "Fail", "browserExecuted": True, "browserVersion": browser.version,
                                    "sandboxActualArgsVerified": True, "viewport": {"width": 900, "height": 650}, "devicePixelRatio": 1})
                    ctx = browser.new_context(viewport=receipt["viewport"], device_scale_factor=1, reduced_motion="no-preference")
                    try:
                        allowed = {origin + path for path in [*served, "/favicon.ico"]}
                        local = lambda url: url in allowed
                        requests, errors, console = [], [], []
                        ctx.route("**/*", lambda route: route.continue_() if local(route.request.url) else route.abort())
                        page = ctx.new_page()
                        page.on("request", lambda item: requests.append(item.url))
                        page.on("pageerror", lambda _: errors.append("pageerror"))
                        page.on("console", lambda item: console.append(item.type))
                        page.goto(origin + "/", wait_until="load", timeout=60000)
                        page.wait_for_function("window.statusFixture && document.querySelector('[data-solace-notification-region]')", timeout=10000)
                        page.evaluate(PROBE)
                        page.locator("#editor").focus()
                        page.locator("#editor").evaluate("el=>el.setSelectionRange(2,7)")
                        initial = previous = None
                        totals = {"polite": 0, "urgent": 0}
                        region = page.get_by_role("region", name="Notifications", exact=True)
                        for row in expected["stages"]:
                            stage = row["id"]
                            action = row["action"]
                            if row["motion"] == "reduce" and (not previous or previous["motion"] != "reduce"):
                                page.emulate_media(reduced_motion="reduce")
                            result, keyboard = None, None
                            if action == "keyboard-escape":
                                page.keyboard.press("Escape")
                            elif action == "keyboard-dismiss":
                                page.keyboard.press("Tab")
                                urgent_button = region.get_by_role("button", name="Dismiss Error: Import failed", exact=True)
                                urgent_focus = focus_evidence(urgent_button, "import", expected["colors"]["light"])
                                page.keyboard.press("Tab")
                                normal_button = region.locator('[data-solace-notification-id="save"] button')
                                normal_focus = focus_evidence(normal_button, "save", expected["colors"]["light"])
                                page.keyboard.press("Shift+Tab")
                                require(urgent_button.evaluate("el=>document.activeElement===el"), "keyboard-return-to-dismiss")
                                keyboard = {"normal": normal_focus, "urgent": urgent_focus, "action": "Enter on focused import dismissal"}
                                page.keyboard.press("Enter")
                            elif action == "keyboard-focus-dark":
                                page.keyboard.press("Tab")
                                normal_button = region.locator('[data-solace-notification-id="save"] button')
                                normal_focus = focus_evidence(normal_button, "save", expected["colors"]["dark"])
                                for _ in range(3): page.keyboard.press("Tab")
                                urgent_button = region.get_by_role("button", name="Dismiss Error: Import failed", exact=True)
                                urgent_focus = focus_evidence(urgent_button, "import", expected["colors"]["dark"])
                                keyboard = {"normal": normal_focus, "urgent": urgent_focus, "action":"deliberate Tab navigation; no dismissal"}
                            elif action:
                                result = page.evaluate("step=>window.statusFixture.apply(step)", action)
                            require(result == row["result"], stage + "-host-action")
                            page.evaluate("()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok)))")
                            actual = page.evaluate("statusProbe.snapshot()")
                            if initial is None: initial = actual
                            entry = {"id": stage, "actionResult": result, "keyboard": keyboard, "actual": actual}
                            receipt["observations"].append(entry)
                            check_observation(actual, row, expected, initial, previous)
                            for record in actual["mutations"]:
                                totals[record["channel"]] += len(record["added"])
                            counts = {"statusRoles": region.get_by_role("status").count(), "alertRoles": region.get_by_role("alert").count(),
                                      "buttonRoles": region.get_by_role("button").count()}
                            require(counts == {"statusRoles": 1, "alertRoles": 1, "buttonRoles": len(row["items"])}, stage + "-ax-role-counts")
                            snapshot = region.aria_snapshot()
                            require(not any(glyph in snapshot for glyph in ("✓", "…", "!")), stage + "-ax-decorative-hidden")
                            inline_region = page.get_by_role("complementary", name="Inline status examples", exact=True)
                            inline_counts = {"statusRoles": inline_region.get_by_role("status").count(), "alertRoles": inline_region.get_by_role("alert").count()}
                            inline_snapshot = inline_region.aria_snapshot()
                            require(inline_counts == {"statusRoles":2,"alertRoles":1}
                                    and not any(glyph in inline_snapshot for glyph in ("✓", "…", "!")), stage + "-inline-ax")
                            entry["accessibility"] = {"regionSnapshot": snapshot, **counts, "inlineSnapshot": inline_snapshot, "inlineRoles": inline_counts}
                            if stage in {"urgent-import-error", "dark-keyboard-focus"}:
                                page.screenshot(path=str(out / (stage + ".png")))
                            previous = row
                        require(totals == expected["expectedAnnouncements"], "exact-announcement-total")
                        receipt["actualIntendedTextAdditions"] = totals
                        stage = "forced-colors-system-focus"
                        page.emulate_media(forced_colors="active", reduced_motion="reduce")
                        require(page.evaluate("matchMedia('(forced-colors: active)').matches"), "forced-colors-active")
                        page.evaluate("()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok)))")
                        forced_urgent = focus_evidence(region.get_by_role("button", name="Dismiss Error: Import failed", exact=True), "import", forced=True)
                        page.keyboard.press("Shift+Tab")
                        forced_normal = focus_evidence(region.locator('[data-solace-notification-id="sync"] button'), "sync", forced=True)
                        page.keyboard.press("Tab")
                        page.evaluate("()=>new Promise(ok=>requestAnimationFrame(()=>requestAnimationFrame(ok)))")
                        forced_actual = page.evaluate("statusProbe.snapshot()")
                        expected_forced = expected["forcedColors"]
                        require(forced_actual["theme"] == expected_forced["theme"] and forced_actual["mediaReduced"]
                                and forced_actual["activeDismissId"] == "import" and forced_actual["editor"] == {**expected["editor"],"active":False}
                                and [item["id"] for item in forced_actual["items"]] == expected_forced["items"]
                                and not forced_actual["mutations"] and not forced_actual["batches"], "forced-unchanged-state")
                        for channel, role in (("polite","status"),("urgent","alert")):
                            require(forced_actual["channels"][channel]["same"] and forced_actual["channels"][channel]["role"] == role
                                    and forced_actual["channels"][channel]["value"] == expected_forced[channel], "forced-live-channel")
                        for name in ("authored", "outside"):
                            require(all(forced_actual[name][key] == initial[name][key] for key in ("style","text")), "forced-authored-data")
                        forced_snapshot = region.aria_snapshot()
                        require(region.get_by_role("status").count()==1 and region.get_by_role("alert").count()==1
                                and region.get_by_role("button", name="Dismiss Error: Import failed", exact=True).count()==1
                                and "Error: Import failed" in forced_snapshot, "forced-semantic-role")
                        receipt["forcedColors"] = {"active":True,"actual":forced_actual,"normalFocus":forced_normal,"urgentFocus":forced_urgent,
                                                   "regionSnapshot":forced_snapshot,"scope":"actual UA system Highlight; no arbitrary system palette numeric claim"}
                        page.screenshot(path=str(out / "forced-focus.png"))
                        require(page.evaluate("statusProbe.disconnect()"), "observer-disconnect")
                        receipt.update({"observerDisconnected": True, "allRequestsLocal": all(map(local, requests)),
                                        "requestPaths": [url[len(origin):] for url in requests if local(url)],
                                        "pageErrorCount":len(errors), "consoleCount":len(console), "consoleTypes":console})
                        require(receipt["allRequestsLocal"] and set(receipt["requestPaths"]) >= set(served)
                                and not errors and not console, "local-clean-browser")
                    finally:
                        ctx.close()
                finally:
                    browser.close()
        finally:
            server.shutdown(); server.server_close(); thread.join(5)
        stage = "post-source-and-artifact"
        require(source_identity() == source and installed_dependencies() == receipt["installedDependencies"]
                and pin(bun) == receipt["bunArtifact"] and pin(binary) == receipt["browserArtifact"]
                and pin(out / "client.js") == receipt["clientArtifact"] and pin(out / "client-metafile.json") == receipt["clientMetafile"], stage)
        receipt["screenshots"] = {name: pin(out / name) for name in ("urgent-import-error.png", "dark-keyboard-focus.png", "forced-focus.png")}
        receipt.update({"actualStatus":"Pass", "sourceInputsArtifactsUnchanged": True})
    except Exception as error:
        receipt["failureStage"] = stage
        receipt["failureClass"] = type(error).__name__
        if isinstance(error, ValueError) and str(error).isascii() and str(error).replace("-", "").isalnum():
            receipt["failedCheck"] = str(error)[:120]
    (out / "browser-receipt.json").write_text(json.dumps(receipt, sort_keys=True, separators=(",", ":"))+"\n")
    print(receipt["actualStatus"], receipt.get("failureStage", "complete"), receipt.get("failedCheck", ""))
    return 0 if receipt["actualStatus"] == "Pass" else 4 if receipt["actualStatus"] == "Not run" else 2


if __name__ == "__main__":
    raise SystemExit(main())
