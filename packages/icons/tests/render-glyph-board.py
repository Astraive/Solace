#!/usr/bin/env python3
"""Render exact registered original sources, not a product renderer or device qualification.

Only trusted local Solace suites and statically validated catalog markup enter a
fresh genuine Chromium document. No remote URL, external art or script is loaded.
"""
import argparse
import hashlib
from html import escape
import importlib.metadata
import io
import json
from pathlib import Path
import re
import subprocess

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parents[1]
SIZES = (16, 20, 24)
DPRS = (1, 2)
PALETTE = {
    "light": {"canvas": "#ffffff", "text": "#171717", "hover": "#e5e5e5",
              "pressed": "#d4d4d4", "solid-surface": "#171717", "solid-text": "#ffffff"},
    "dark": {"canvas": "#111111", "text": "#f5f5f5", "hover": "#333333",
             "pressed": "#414141", "solid-surface": "#f5f5f5", "solid-text": "#111111"},
}
STATES = ("normal", "hover", "pressed", "inverse")
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION = "156.0.8078.159"


def require(value, reason):
    if not value:
        raise ValueError(reason)


def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def read_local(path, limit):
    require(path.is_file() and not path.is_symlink(), "missing-regular-input")
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    require(len(data) <= limit, "input-extent")
    return data


def pair(palette, state):
    if state == "inverse":
        return palette["solid-text"], palette["solid-surface"]
    return palette["text"], palette["canvas" if state == "normal" else state]


def rgb(hex_color):
    return tuple(bytes.fromhex(hex_color[1:]))


def contrast(foreground, background):
    def luminance(color):
        channels = [c / 255 for c in rgb(color)]
        channels = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in channels]
        return sum(c * w for c, w in zip(channels, (0.2126, 0.7152, 0.0722)))
    a, b = sorted((luminance(foreground), luminance(background)))
    return (b + 0.05) / (a + 0.05)


def measure_pixels(image, background):
    image = image.convert("RGB")
    pixels = image.get_flattened_data()
    mask = bytes(pixel != background for pixel in pixels)
    width = image.width
    rows = [index for index, bit in enumerate(mask) if bit]
    require(rows, "empty-painted-support")
    xs = [i % width for i in rows]
    ys = [i // width for i in rows]
    return {"paintBounds": [min(xs), min(ys), max(xs), max(ys)],
            "paintedPixels": len(rows), "maskSha256": pin(mask)["sha256"]}


def inside_aperture(measurement, extent):
    # The 240px geometry diagnostic uses ten device pixels per source unit.
    # Any pixel support inside the protected two-unit margin is a failure.
    require(extent % 24 == 0, "nonintegral-geometry-scale")
    lo, hi = extent // 12, extent - extent // 12 - 1
    x0, y0, x1, y1 = measurement["paintBounds"]
    return lo <= x0 <= x1 <= hi and lo <= y0 <= y1 <= hi


def load_suite(suite_path, bun_path):
    folder = ROOT / "tests/visual"
    require(suite_path.is_file() and suite_path.parent.resolve() == folder and
            suite_path.suffix == ".json", "suite-path")
    suite_raw = read_local(suite_path, 16384)
    suite = json.loads(suite_raw)
    require(set(suite) == {"schemaVersion", "id", "entries", "pairs", "negative"} and
            suite["schemaVersion"] == 1 and suite["id"] == suite_path.stem, "suite-schema")
    require(1 <= len(suite["entries"]) <= 16 and 0 <= len(suite["pairs"]) <= 32, "suite-count")
    names, labels = [], []
    for entry in suite["entries"]:
        require(set(entry) == {"concept", "label"} and
                re.fullmatch(r"[a-z][a-z0-9]*(?:-[a-z0-9]+)*", entry["concept"]) and
                re.fullmatch(r"[A-Za-z][A-Za-z0-9 -]{1,47}", entry["label"]), "suite-entry")
        names.append(entry["concept"])
        labels.append(entry["label"])
    require(len(set(names)) == len(names) and len(set(labels)) == len(labels), "suite-duplicate")
    for comparison in suite["pairs"]:
        require(isinstance(comparison, list) and len(comparison) == 2 and
                comparison[0] in names and comparison[1] in names and
                comparison[0] != comparison[1], "suite-pair")
    negative = suite["negative"]
    require(negative is None or (set(negative) == {"concept", "kind"} and
            negative["concept"] in names and negative["kind"] == "clipped-line"), "suite-negative")
    version = subprocess.check_output([str(bun_path), "--version"], timeout=10).decode().strip()
    require(version == "1.5.0", "wrong-bun")
    build = subprocess.check_output([str(bun_path), "--revision"], timeout=10).decode().strip()
    require(build.startswith("1.5.0+9749a871a") or build == "9749a871a", "wrong-bun-build")
    actual = subprocess.check_output([str(bun_path), str(ROOT / "scripts/validate-glyphs.ts")],
                                     cwd=REPO, timeout=15)
    registry = json.loads(actual)
    require(actual == read_local(ROOT / "glyphs.json", 1048576), "noncanonical-registry")
    sources = {}
    for name in names:
        row = registry["glyphs"][name]["default"]
        require(row["source"] == f"glyphs/{name}.svg", "suite-default-source")
        data = read_local(ROOT / row["source"], 65536)
        require(pin(data) == {key: row[key] for key in ("bytes", "sha256")}, "source-changed")
        sources[name] = data
    return suite, sources, {"suite": pin(suite_raw), "registry": pin(actual),
                            "procedure": pin(Path(__file__).read_bytes()),
                            "bunVersion": version, "bunRevision": build,
                            "sources": {name: pin(data) for name, data in sources.items()}}


def host_svg(source):
    # Only validated exact original root markup. Host supplies accessibility
    # attributes and sizing; no source mutation or embedded accessible name.
    return source.decode("utf-8").replace("<svg ", '<svg aria-hidden="true" focusable="false" ', 1)


def board_html(suite, sources, theme):
    p = PALETTE[theme]
    rows = []
    for size in SIZES:
        for state in STATES:
            fg, bg = pair(p, state)
            cells = []
            for entry in suite["entries"]:
                name, label = entry["concept"], entry["label"]
                cells.append(f'<div class="cell"><button type="button" aria-label="{escape(label)}" '
                             f'data-glyph="{name}" data-state="{state}" data-size="{size}" '
                             f'style="--fg:{fg};--bg:{bg};--size:{size}px">'
                             f'{host_svg(sources[name])}</button><div>{escape(label)}</div></div>')
            rows.append(f'<div class="row"><div class="key">{size}px {state}</div>{"".join(cells)}</div>')
    return ('<!doctype html><meta charset="utf-8"><style>'
            f'body{{margin:0;padding:8px;background:{p["canvas"]};color:{p["text"]};font:12px sans-serif}}'
            '.row{display:flex;gap:4px;margin:0 0 3px;align-items:center}.key{width:100px;flex-shrink:0}'
            '.cell{text-align:center;width:100px;flex-shrink:0;font-size:10px}'
            'button{appearance:none;padding:4px;margin:0;border:0;display:inline-flex;'
            'align-items:center;justify-content:center;border-radius:0;background:var(--bg);color:var(--fg)}'
            'button>svg{display:block;width:var(--size);height:var(--size);overflow:hidden}'
            '</style>' + "".join(rows))


def browser_crop(page, locator, full_image, dpr):
    bounds = locator.bounding_box()
    require(bounds is not None, "missing-rendered-bounds")
    values = [bounds[k] * dpr for k in ("x", "y", "width", "height")]
    require(all(v == round(v) for v in values), "nonintegral-device-pixel-box")
    x, y, w, h = map(round, values)
    require(0 <= x < x+w <= full_image.width and 0 <= y < y+h <= full_image.height,
            "crop-outside-canvas")
    return full_image.crop((x, y, x+w, y+h)), [x, y, w, h]


def run_board(browser, suite, sources, theme, dpr, out):
    context = browser.new_context(viewport={"width": 120 + 104 * len(suite["entries"]), "height": 520},
                                  device_scale_factor=dpr, color_scheme=theme)
    try:
        page = context.new_page()
        errors, requests = [], []
        page.on("pageerror", lambda err: errors.append(str(type(err).__name__)))
        page.on("request", lambda request: requests.append(request.url))
        context.route("**/*", lambda route: route.abort())
        page.set_content(board_html(suite, sources, theme), wait_until="load")
        require(page.evaluate("devicePixelRatio") == dpr, "dpr-mismatch")
        require(page.evaluate("visualViewport.scale") == 1, "zoom-mismatch")
        for entry in suite["entries"]:
            require(page.get_by_role("button", name=entry["label"], exact=True).count() ==
                    len(SIZES) * len(STATES), "accessible-host-label")
        name = f"board-{theme}-dpr{dpr}.png"
        captured = page.screenshot(path=str(out / name), full_page=True, animations="disabled", scale="device")
        image = Image.open(io.BytesIO(captured))
        actual = []
        for size in SIZES:
            for state in STATES:
                fg, bg = pair(PALETTE[theme], state)
                for entry in suite["entries"]:
                    concept = entry["concept"]
                    button = page.locator(f'[data-glyph="{concept}"][data-state="{state}"][data-size="{size}"]')
                    svg = button.locator("svg")
                    require(svg.count() == 1 and svg.get_attribute("aria-hidden") == "true" and
                            svg.get_attribute("focusable") == "false", "decorative-host-semantics")
                    observed = svg.evaluate("""el=>({width:el.getBoundingClientRect().width,
                        height:el.getBoundingClientRect().height, stroke:getComputedStyle(el).stroke,
                        bg:getComputedStyle(el.parentElement).backgroundColor,
                        fill:getComputedStyle(el).fill, strokeWidth:getComputedStyle(el).strokeWidth})""")
                    color = lambda s: "rgb(" + ", ".join(map(str, rgb(s))) + ")"
                    require(observed == {"width": size, "height": size, "stroke": color(fg),
                                         "bg": color(bg), "fill": "none", "strokeWidth": "2px"},
                            "rendered-style")
                    crop, rectangle = browser_crop(page, svg, image, dpr)
                    require(crop.size == (size*dpr, size*dpr), "actual-icon-size")
                    measurement = measure_pixels(crop, rgb(bg))
                    r = contrast(fg, bg)
                    require(r >= 4.5, "contrast-under-review-threshold")
                    actual.append({"concept": concept, "label": entry["label"], "sizeCssPx": size,
                                   "state": state, "cropDevicePx": rectangle, "actualStyle": observed,
                                   "foreground": fg, "background": bg, "contrastRatio": r, **measurement})
        comparisons = 0
        for size in SIZES:
            for state in STATES:
                masks = {row["concept"]: row["maskSha256"] for row in actual
                         if row["sizeCssPx"] == size and row["state"] == state}
                for a, b in suite["pairs"]:
                    require(masks[a] != masks[b], "indistinguishable-rendered-mask")
                    comparisons += 1
        require(not requests and not errors, "unexpected-request-or-page-error")
        return {"theme": theme, "devicePixelRatio": dpr, "zoom": 1,
                "file": name, "imageSizeDevicePx": list(image.size), **pin(captured),
                "actualSamples": actual, "distinctPairsChecked": comparisons,
                "localRequests": len(requests), "pageErrors": len(errors)}
    finally:
        context.close()


def geometry_probe(browser, suite, sources, out):
    # Deliberately enlarged *geometry diagnostic*, never toolbar-size evidence.
    context = browser.new_context(viewport={"width": 244 * (len(sources) + 1), "height": 244},
                                  device_scale_factor=1)
    try:
        page = context.new_page()
        context.route("**/*", lambda route: route.abort())
        columns = [f'<div id="{concept}">{host_svg(source)}</div>' for concept, source in sources.items()]
        negative = suite["negative"]
        if negative:
            columns.append(f'<div id="negative">{host_svg(sources[negative["concept"]])}</div>')
        page.set_content('<!doctype html><style>body{margin:0;display:flex;gap:4px;background:#fff;color:#171717}'
                         'svg{width:240px;height:240px;display:block;overflow:hidden}</style>' + "".join(columns),
                         wait_until="load")
        control = None
        if negative:
            target = page.locator("#negative svg line").first
            require(target.count() == 1, "missing-negative-line")
            control = target.evaluate("""line=>{const before=[line.getAttribute("x1"),line.getAttribute("x2")];
                line.setAttribute("x1","0");line.setAttribute("x2","0");
                return {before,after:[line.getAttribute("x1"),line.getAttribute("x2")]};}""")
            require(control["before"] != control["after"] and control["after"] == ["0", "0"],
                    "negative-not-mutated")
        image_bytes = page.screenshot(path=str(out/"geometry-240px.png"), full_page=True, scale="device")
        image = Image.open(io.BytesIO(image_bytes))
        observed = []
        for key in list(sources) + (["negative"] if negative else []):
            crop, rectangle = browser_crop(page, page.locator(f"#{key} svg"), image, 1)
            measure = measure_pixels(crop, (255, 255, 255))
            admissible = inside_aperture(measure, 240)
            require(admissible == (key != "negative"), "painted-aperture")
            observed.append({"concept": key, "cropDevicePx": rectangle,
                             "admissible": admissible, **measure})
        return {"file": "geometry-240px.png", **pin(image_bytes),
                "diagnosticOnly": True, "sourceUnitsPerDevicePixel": 0.1,
                "outerMarginSourceUnits": 2, "negativeMutation": control, "observations": observed}
    finally:
        context.close()


def git(*args):
    return subprocess.check_output(["git", *args], cwd=REPO, timeout=10).decode().strip()


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bun-executable", type=Path, required=True)
    p.add_argument("--browser-executable", type=Path, required=True)
    p.add_argument("--suite", type=Path, required=True)
    p.add_argument("--receipt-dir", type=Path, required=True)
    args = p.parse_args()
    out = args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(REPO), "fresh-external-receipt-dir")
    out.mkdir()
    receipt = {"schema": "solace.icons.visual-board.v1", "actualStatus": "Not run",
               "scope": "Exact trusted local original default glyphs on static monochrome host samples; no product renderer, editor behavior, desktop WebView or shipped accessibility claim.",
               "desktopWebView": "Not run"}
    status = 4
    try:
        suite, sources, inputs = load_suite(args.suite.resolve(), args.bun_executable.resolve())
        require(pin(read_local(args.browser_executable.resolve(), 512*1024*1024))["sha256"] == BROWSER_SHA,
                "wrong-reviewed-browser")
        require(importlib.metadata.version("playwright") == "1.62.0", "wrong-playwright")
        receipt.update(inputs=inputs, suiteId=suite["id"], sourceRevision=git("rev-parse","HEAD"),
                       sourceTree=git("rev-parse","HEAD^{tree}"), sourceWasClean=(git("status","--porcelain")== ""),
                       browserExecutableSha256=BROWSER_SHA, playwrightVersion="1.62.0",
                       pillowVersion=importlib.metadata.version("Pillow"))
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=str(args.browser_executable.resolve()), headless=True,
                                        chromium_sandbox=True, timeout=60000, args=["--enable-automation"])
            try:
                argv = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version == BROWSER_VERSION and
                        not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),
                        "actual-browser-version-or-sandbox")
                status = 1
                receipt.update(browserVersion=browser.version, sandboxActualArgsVerified=True,
                               boards=[run_board(browser, suite, sources, theme, dpr, out)
                                       for theme in PALETTE for dpr in DPRS],
                               geometry=geometry_probe(browser, suite, sources, out))
            finally:
                browser.close()
        require(load_suite(args.suite.resolve(), args.bun_executable.resolve())[2] == inputs,
                "inputs-changed")
        receipt.update(actualStatus="Pass", inputsUnchanged=True,
                       visualDisposition="Independent optical review required; pixel support/contrast alone is not recognition.")
        status = 0
    except (Exception,) as err:
        receipt.update(actualStatus="Fail" if status == 1 else "Not run",
                       failureType=type(err).__name__, failure=str(err)[:400])
    (out/"render-receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
    print(receipt["actualStatus"], receipt.get("failure", receipt.get("suiteId")))
    return status


if __name__ == "__main__":
    raise SystemExit(main())
