#!/usr/bin/env python3
"""ICON-007 focused actual system-color and named-host review; no product renderer."""
import argparse
from html import escape
import importlib.metadata
import importlib.util
import io
import json
from pathlib import Path
import re

from PIL import Image
from playwright.sync_api import sync_playwright

SPEC = importlib.util.spec_from_file_location("shared_glyph_board", Path(__file__).with_name("render-glyph-board.py"))
BOARD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BOARD)

EXPECTED = ("check", "warning", "error", "lock", "trash", "remove-block")


def review_meaningful_host(named_count, unnamed_count, decoration_hidden, decoration_focusable):
    if not decoration_hidden or decoration_focusable:
        return "invalid-decoration-semantics"
    if (named_count, unnamed_count) == (1, 0):
        return "Pass"
    if (named_count, unnamed_count) == (0, 1):
        return "missing-meaningful-host-name"
    return "invalid-host-observation"


def adjustment_preserves_system(svg_adjustment, host_adjustment):
    # Chromium's UA default for inline SVG preserves the already-adjusted
    # inherited parent system color. Neither accepted value disables it.
    return host_adjustment == "auto" and svg_adjustment in ("auto", "preserve-parent-color")


def forced_html(suite, sources):
    rows = []
    for size in BOARD.SIZES:
        cells = []
        for entry in suite["entries"]:
            name, label = entry["concept"], entry["label"]
            cells.append(f'<button type="button" data-concept="{name}" data-size="{size}" '
                         f'data-label="{escape(label)}" style="--size:{size}px">'
                         f'{BOARD.host_svg(sources[name])}<span>{escape(label)}</span></button>')
        rows.append(f'<div class="row"><span class="key">{size}px</span>{"".join(cells)}</div>')
    # Identical warning graphics, with the meaningful name deliberately absent
    # from only the negative host. The SVGs themselves are decorative.
    source = BOARD.host_svg(sources["warning"])
    return ('<!doctype html><html lang="en"><meta charset="utf-8"><style>'
            'body{margin:0;padding:8px;background:#fff;color:#171717;font:12px sans-serif}'
            '.row{display:flex;gap:4px;align-items:center;margin:0 0 4px}.key{width:100px;flex-shrink:0}'
            'button{appearance:none;box-sizing:border-box;width:100px;height:58px;flex-shrink:0;'
            'display:grid;grid-template-rows:28px 22px;justify-items:center;align-items:center;'
            'padding:2px;border:1px solid currentColor;color:#171717;background:#fff;'
            'font:10px sans-serif;border-radius:0}'
            'button>svg{display:block;width:var(--size);height:var(--size);overflow:hidden}'
            '#graphic-examples{display:flex;gap:8px;align-items:center;margin-top:8px}'
            '#graphic-examples svg{width:24px;height:24px;display:block}'
            '@media (forced-colors:active){body{color:CanvasText;background:Canvas}'
            'button,#system-reference{color:ButtonText;background:ButtonFace;border-color:ButtonText}}'
            '</style><div id="system-reference" style="position:absolute;left:0;top:0;width:0;height:0"></div>'
            + "".join(rows) + '<div id="graphic-examples"><span>Named status host</span>'
            '<div id="named-graphic" role="img" aria-label="Warning">' + source + '</div>'
            '<span>Intentionally unnamed negative host</span><div id="unnamed-graphic" role="img">' + source + '</div>'
            '</div></html>')


def rgb_value(value):
    match = re.fullmatch(r"rgb\((\d{1,3}), (\d{1,3}), (\d{1,3})\)", value)
    BOARD.require(match is not None, "nonopaque-computed-system-color")
    channels = tuple(map(int, match.groups()))
    BOARD.require(all(0 <= c <= 255 for c in channels), "invalid-system-color")
    return channels


def observed_host(page, selector):
    target = page.locator(selector)
    graphic = target.locator("svg")
    BOARD.require(target.count() == graphic.count() == 1, "actual-meaningful-host-inventory")
    # Browser accessibility role/name queries and snapshot, not DOM aria-label
    # alone. Rejection is the fixture's independent review disposition, not an
    # application API or a browser failure.
    named = page.get_by_role("img", name="Warning", exact=True).and_(target).count()
    unnamed = page.get_by_role("img", name="", exact=True).and_(target).count()
    details = graphic.evaluate("""el=>({hidden:el.getAttribute('aria-hidden')==='true',
        focusable:el.getAttribute('focusable')!=='false'||el.hasAttribute('tabindex')||el.tabIndex>=0})""")
    snapshot = target.aria_snapshot()
    BOARD.require(named+unnamed == 1 and bool(snapshot.strip()), "actual-accessible-graphic-observation")
    disposition = review_meaningful_host(named, unnamed, details["hidden"], details["focusable"])
    return {"namedRoleCount": named, "unnamedRoleCount": unnamed, "ariaSnapshot": snapshot,
            "decorativeHidden": details["hidden"], "decorativeFocusable": details["focusable"],
            "reviewDisposition": disposition}


def run_forced_context(browser, suite, sources, theme, dpr, out):
    context = browser.new_context(viewport={"width": 120+104*len(EXPECTED), "height": 350},
                                  color_scheme=theme, forced_colors="active", device_scale_factor=dpr)
    try:
        page = context.new_page()
        requests, errors, console = [], [], []
        page.on("request", lambda req: requests.append(req.url))
        page.on("pageerror", lambda err: errors.append(type(err).__name__))
        page.on("console", lambda msg: console.append(msg.type))
        context.route("**/*", lambda route: route.abort())
        page.set_content(forced_html(suite, sources), wait_until="load")
        BOARD.require(page.evaluate("matchMedia('(forced-colors: active)').matches") is True and
                      page.evaluate("devicePixelRatio") == dpr and page.evaluate("visualViewport.scale")==1,
                      "actual-forced-colors-or-render-scale")
        reference = page.locator("#system-reference").evaluate("""el=>({foreground:getComputedStyle(el).color,
            background:getComputedStyle(el).backgroundColor})""")
        fg, bg = rgb_value(reference["foreground"]), rgb_value(reference["background"])
        ratio = BOARD.contrast("#"+bytes(fg).hex(), "#"+bytes(bg).hex())
        BOARD.require(ratio >= 4.5, "actual-system-label-and-icon-contrast")
        named, unnamed = observed_host(page, "#named-graphic"), observed_host(page, "#unnamed-graphic")
        BOARD.require(named["reviewDisposition"] == "Pass" and
                      unnamed["reviewDisposition"] == "missing-meaningful-host-name" and
                      named["ariaSnapshot"] != unnamed["ariaSnapshot"], "actual-meaningful-label-contrast")
        for entry in suite["entries"]:
            BOARD.require(page.get_by_role("button", name=entry["label"], exact=True).count() == len(BOARD.SIZES),
                          "actual-named-control")
        image_name = f"forced-{theme}-dpr{dpr}.png"
        png = page.screenshot(path=str(out/image_name), full_page=True, animations="disabled", scale="device")
        image = Image.open(io.BytesIO(png))
        samples = []
        for size in BOARD.SIZES:
            for entry in suite["entries"]:
                concept,label=entry["concept"],entry["label"]
                control=page.locator(f'button[data-concept="{concept}"][data-size="{size}"]')
                svg=control.locator("svg")
                style=svg.evaluate("""el=>({width:el.getBoundingClientRect().width,
                    height:el.getBoundingClientRect().height,stroke:getComputedStyle(el).stroke,
                    strokeWidth:getComputedStyle(el).strokeWidth,fill:getComputedStyle(el).fill,
                    labelColor:getComputedStyle(el.parentElement.querySelector('span')).color,
                    bg:getComputedStyle(el.parentElement).backgroundColor,
                    adjustment:getComputedStyle(el).forcedColorAdjust,
                    hostAdjustment:getComputedStyle(el.parentElement).forcedColorAdjust,
                    drawablePaint:[...el.children].map(child=>({stroke:getComputedStyle(child).stroke,
                      fill:getComputedStyle(child).fill,strokeWidth:getComputedStyle(child).strokeWidth,
                      adjustment:getComputedStyle(child).forcedColorAdjust})),
                    decorationHidden:el.getAttribute('aria-hidden')==='true',
                    decorationFocusable:el.getAttribute('focusable')!=='false'||el.hasAttribute('tabindex')||el.tabIndex>=0})""")
                BOARD.require({k:v for k,v in style.items() if k not in
                    ("adjustment","hostAdjustment","drawablePaint")} ==
                    {"width":size,"height":size,"stroke":reference["foreground"],
                    "strokeWidth":"2px","fill":"none","labelColor":reference["foreground"],
                    "bg":reference["background"],"decorationHidden":True,"decorationFocusable":False}
                    and adjustment_preserves_system(style["adjustment"],style["hostAdjustment"])
                    and bool(style["drawablePaint"]) and all(
                        child["stroke"]==reference["foreground"] and child["fill"]=="none" and
                        child["strokeWidth"]=="2px" and
                        adjustment_preserves_system(child["adjustment"],style["hostAdjustment"])
                        for child in style["drawablePaint"]), "actual-forced-outline-foreground-or-host")
                snapshot=control.aria_snapshot()
                BOARD.require(snapshot.strip().startswith(f'- button "{label}"') and "img" not in snapshot,
                              "actual-control-accessibility-tree")
                crop, rect=BOARD.browser_crop(page, svg, image, dpr)
                BOARD.require(crop.size==(size*dpr,size*dpr),"actual-forced-render-size")
                support=BOARD.measure_pixels(crop,bg)
                samples.append({"concept":concept,"label":label,"sizeCssPx":size,"cropDevicePx":rect,
                                "actualStyle":style,"ariaSnapshot":snapshot,"systemContrastRatio":ratio,**support})
        comparisons=[]
        for size in BOARD.SIZES:
            by_name={x["concept"]:x for x in samples if x["sizeCssPx"] == size}
            for left,right in suite["pairs"]:
                unequal=by_name[left]["maskSha256"]!=by_name[right]["maskSha256"]
                BOARD.require(unequal,"indistinguishable-forced-color-mask")
                comparisons.append({"sizeCssPx":size,"left":left,"right":right,"differentRenderedMasks":unequal})
        # Real Tab navigation across the paired host controls. SVGs and
        # standalone graphic examples must not acquire focus or extra tabs.
        focus=[]
        for size in BOARD.SIZES:
            for entry in suite["entries"]:
                page.keyboard.press("Tab")
                actual=page.evaluate("""()=>({tag:document.activeElement.tagName,
                    concept:document.activeElement.dataset.concept||null,
                    size:document.activeElement.dataset.size||null})""")
                BOARD.require(actual=={"tag":"BUTTON","concept":entry["concept"],"size":str(size)},
                              "actual-keyboard-host-order")
                focus.append(actual)
        BOARD.require(not requests and not errors and not console, "unexpected-network-or-browser-error")
        return {"theme":theme,"devicePixelRatio":dpr,"zoom":1,"forcedColorsActive":True,
                "actualSystemColors":reference,"systemContrastRatio":ratio,
                "file":image_name,"imageSizeDevicePx":list(image.size),**BOARD.pin(png),
                "actualSamples":samples,"comparisons":comparisons,"namedGraphic":named,
                "unnamedGraphic":unnamed,"actualKeyboardFocus":focus,
                "networkRequests":len(requests),"pageErrors":len(errors),"consoleMessages":len(console)}
    finally:
        context.close()


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for name in ("bun-executable","browser-executable","suite","receipt-dir"):
        parser.add_argument("--"+name,required=True,type=Path)
    a=parser.parse_args();out=a.receipt_dir.resolve()
    BOARD.require(not out.exists() and not out.is_relative_to(BOARD.REPO),"fresh-external-receipt-dir")
    out.mkdir();status=4
    receipt={"schema":"solace.icons.status-forced-colors.v1","actualStatus":"Not run","browserExecuted":False,
             "scope":"Original fixed status glyphs and existing remove-block neighbor on actual forced-colors static hosts only. No application state machine, product renderer, assistive-technology or release qualification.",
             "desktopWebView":"Not run"}
    try:
        BOARD.require(__debug__,"optimized-python-refused")
        BOARD.require(not BOARD.git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
        suite,sources,inputs=BOARD.load_suite(a.suite.resolve(),a.bun_executable.resolve())
        BOARD.require(suite["id"]=="status" and tuple(sources)==EXPECTED,"wrong-status-suite")
        BOARD.require(BOARD.pin(BOARD.read_local(a.browser_executable.resolve(),512*1024*1024))["sha256"]==BOARD.BROWSER_SHA,
                      "wrong-reviewed-browser")
        BOARD.require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        rev,tree=BOARD.git("rev-parse","HEAD"),BOARD.git("rev-parse","HEAD^{tree}")
        inputs["forcedProcedure"]=BOARD.pin(Path(__file__).read_bytes())
        receipt.update(sourceRevision=rev,sourceTree=tree,inputs=inputs,browserExecutableSha256=BOARD.BROWSER_SHA,
                       playwrightVersion="1.62.0",pillowVersion=importlib.metadata.version("Pillow"))
        with sync_playwright() as pw:
            browser=pw.chromium.launch(executable_path=str(a.browser_executable.resolve()),headless=True,
                                      chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                receipt["browserExecuted"]=True
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                BOARD.require(browser.version==BOARD.BROWSER_VERSION and not any("--no-sandbox" in x or
                    "--disable-setuid-sandbox" in x for x in argv),"actual-browser-version-or-sandbox")
                status=1
                receipt.update(browserVersion=browser.version,sandboxActualArgsVerified=True,contexts=[])
                for theme in BOARD.PALETTE:
                    for dpr in BOARD.DPRS:
                        receipt["contexts"].append(run_forced_context(browser,suite,sources,theme,dpr,out))
            finally:
                browser.close()
        after=BOARD.load_suite(a.suite.resolve(),a.bun_executable.resolve())[2]
        after["forcedProcedure"]=BOARD.pin(Path(__file__).read_bytes())
        BOARD.require(after==inputs and BOARD.git("rev-parse","HEAD")==rev and BOARD.git("rev-parse","HEAD^{tree}")==tree and
                      not BOARD.git("status","--porcelain=v1","--untracked-files=all"),"source-or-input-changed")
        receipt.update(actualStatus="Pass",sourceInputsUnchanged=True,
                       disposition="Independent optical and provenance review required. Browser host label review is not screen-reader or production accessibility qualification.")
        status=0
    except Exception as err:
        receipt.update(actualStatus="Fail" if status==1 else "Not run",failureType=type(err).__name__,
                       failureCode=str(err) if type(err) is ValueError else "browser-or-prerequisite-failure")
    (out/"status-forced-colors-receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"],receipt.get("failureCode","status-forced-colors"))
    return status


if __name__=="__main__":
    raise SystemExit(main())
