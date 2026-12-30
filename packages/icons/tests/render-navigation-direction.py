#!/usr/bin/env python3
"""ICON-006 actual RTL/host-panel/system-color fixture; never a product renderer."""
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
DIRECTIONS = ("ltr", "rtl")
EXPECTED = {
    "chevron-end": "logical-inline", "chevron-down": "fixed", "close": "fixed",
    "more": "fixed", "search": "fixed", "panel-toggle": "host-panel", "drag-handle": "fixed",
}
# Four actual explicit panel host variants, not an inferred locale or
# product state. The reference source depicts an expanded left pane.
VARIANTS = (
    ("chevron-end", "chevron-end", "Next section", "", ""),
    ("chevron-down", "chevron-down", "Expand section", "", ""),
    ("close", "close", "Close menu", "", ""),
    ("more", "more", "More actions", "", ""),
    ("search", "search", "Search documents", "", ""),
    ("left-open", "panel-toggle", "Hide left panel", "left", "true"),
    ("left-closed", "panel-toggle", "Show left panel", "left", "false"),
    ("right-open", "panel-toggle", "Hide right panel", "right", "true"),
    ("right-closed", "panel-toggle", "Show right panel", "right", "false"),
    ("drag-handle", "drag-handle", "Drag handle", "", ""),
)


def expected_transform(policy, direction, placement, expanded):
    BOARD.require(direction in DIRECTIONS, "invalid-host-direction")
    if policy == "host-panel":
        BOARD.require(placement in ("left", "right") and expanded in ("true", "false"), "invalid-panel-host")
        return placement == "right", expanded == "false"
    BOARD.require(policy in ("fixed", "logical-inline") and not placement and not expanded, "invalid-host-policy")
    return policy == "logical-inline" and direction == "rtl", False


def compare_masks(left, right, width, relation):
    BOARD.require(width > 0 and len(left) > 0 and len(left) == len(right)
                  and len(left) % width == 0 and relation in ("same", "mirror", "different"),
                  "invalid-mask-relation")
    if relation == "same":
        return left == right
    if relation == "different":
        return left != right
    return b"".join(left[i:i + width][::-1] for i in range(0, len(left), width)) == right


def review_support(left, right, width, relation, foreground_background_signal):
    """Exact support retained; only tiny weak fringe XOR is calibrated.

    Signal is the maximum actual RGB channel distance from background, not
    inferred alpha. A matching same/mirror relationship permits at most
    two XOR support pixels, each at most 1/16 of the actual channel span.
    No common painted pixel's color is treated as a geometric mismatch.
    A "different" control must exceed this narrow equivalence relation.
    """
    BOARD.require(type(foreground_background_signal) is int and 0 < foreground_background_signal <= 255,
                  "invalid-foreground-background-signal")
    # Validate finite shape separately from the calibrated comparison.
    compare_masks(bytes(v != 0 for v in left), bytes(v != 0 for v in right), width, relation)
    if relation == "mirror":
        left = b"".join(left[i:i+width][::-1] for i in range(0, len(left), width))
    xor = [max(a,b) for a,b in zip(left,right) if bool(a) != bool(b)]
    exact = not xor
    maximum = max(xor, default=0)
    equivalent = len(xor) <= 2 and 16*maximum <= foreground_background_signal
    return {"exactMatch":not exact if relation == "different" else exact,
            "accepted":not equivalent if relation == "different" else equivalent,
            "supportXorPixels":len(xor),"maximumXorSignal":maximum,
            "foregroundBackgroundSignal":foreground_background_signal,
            "maximumWeakXorPixels":2,"maximumWeakSignalFraction":"1/16"}


def rgb_value(value):
    match = re.fullmatch(r"rgb\((\d{1,3}), (\d{1,3}), (\d{1,3})\)", value)
    BOARD.require(match is not None, "nonopaque-computed-color")
    result = tuple(map(int, match.groups()))
    BOARD.require(all(0 <= x <= 255 for x in result), "computed-color-range")
    return result


def as_hex(value):
    return "#" + bytes(rgb_value(value)).hex()


def actual_signal(mask_image, background):
    return bytes(max(abs(c-b) for c,b in zip(pixel,background))
                 for pixel in mask_image.convert("RGB").get_flattened_data())


def make_button(variant, source, policies, direction, size, state, *, focus=False):
    key, concept, label, placement, expanded = variant
    attrs = (f'data-key="{key}" data-concept="{concept}" data-policy="{policies[concept]}" '
             f'dir="{direction}" data-size="{size}" data-state="{state}"')
    if expanded:
        attrs += f' data-placement="{placement}" aria-expanded="{expanded}"'
    # Actual palette variables are supplied by the enclosing candidate board.
    return (f'<button type="button" {"data-focus=fixture " if focus else "data-sample=fixture "}{attrs} '
            f'aria-label="{escape(label)}" style="--size:{size}px">'
            f'{BOARD.host_svg(source)}<span>{escape(label)}</span></button>')


def html(sources, policies, theme):
    p = BOARD.PALETTE[theme]
    styles = "".join(
        f'button[data-state="{state}"]{{--fg:{BOARD.pair(p,state)[0]};--bg:{BOARD.pair(p,state)[1]}}}'
        for state in BOARD.STATES
    )
    rows = []
    for direction in DIRECTIONS:
        for size in BOARD.SIZES:
            for state in BOARD.STATES:
                buttons = "".join(make_button(v, sources[v[1]], policies, direction, size, state) for v in VARIANTS)
                rows.append(f'<div class="row"><span class="key">{direction} {size}px {state}</span>{buttons}</div>')
    # Focus-only controls are actual named buttons, with explicit placement,
    # in both directions. Their normal state is measured separately.
    focus_rows = []
    for direction in DIRECTIONS:
        buttons = "".join(make_button(v, sources[v[1]], policies, direction, 20, "normal", focus=True) for v in VARIANTS)
        focus_rows.append(f'<div class="row"><span class="key">Tab {direction}</span>{buttons}</div>')
    close = BOARD.host_svg(sources["close"])
    return (
        '<!doctype html><html lang="en"><meta charset="utf-8"><style>'
        f'body{{margin:0;padding:8px;background:{p["canvas"]};color:{p["text"]};font:12px sans-serif}}'
        '.row{direction:ltr;display:flex;gap:4px;align-items:center;margin:0 0 4px}'
        '.key{width:106px;flex-shrink:0}'
        'button{appearance:none;box-sizing:border-box;width:96px;height:52px;flex-shrink:0;'
        'display:grid;grid-template-rows:28px 16px;justify-items:center;align-items:center;'
        'padding:3px;border:1px solid transparent;color:var(--fg);background:var(--bg);'
        'font:10px sans-serif;border-radius:0}'
        'button>svg{display:block;width:var(--size);height:var(--size);overflow:hidden}'
        'button:focus-visible{outline:2px solid currentColor;outline-offset:1px}'
        + styles +
        '[data-policy="logical-inline"][dir="rtl"]>svg{transform:scaleX(-1)}'
        '[data-policy="host-panel"][data-placement="right"]>svg{transform:scaleX(-1)}'
        '[data-policy="host-panel"][aria-expanded="false"]>svg>path{transform-box:fill-box;'
        'transform-origin:center;transform:scaleX(-1)}'
        '#name-examples{display:flex;align-items:center;gap:8px;margin-top:8px}'
        '#name-examples button{--size:20px;--fg:' + p["text"] + ';--bg:' + p["canvas"] + '}'
        '@media (forced-colors:active){body{color:CanvasText;background:Canvas}'
        'button,#system-reference{color:ButtonText;background:ButtonFace;border-color:ButtonText}'
        'button:focus-visible{outline-color:ButtonText}}'
        '</style><div id="system-reference" style="position:absolute;left:0;top:0;width:0;height:0"></div>'
        + "".join(rows) + '<button id="focus-start" aria-label="Focus direction examples" data-state="normal">Tab start</button>'
        + "".join(focus_rows) +
        '<div id="name-examples"><span>Named closure</span><button id="named-control" type="button" aria-label="Dismiss dialog">'
        + close + '</button><span>Intentionally unnamed closure</span><button id="unnamed-control" type="button">'
        + close + '</button></div></html>'
    )


def identity(value):
    return "matrix(-1, 0, 0, 1, 0, 0)" if value else "none"


def actual_controls(page):
    result = []
    for selector, label, required in (("#named-control", "Dismiss dialog", True), ("#unnamed-control", "", False)):
        target = page.locator(selector)
        svg = target.locator("svg")
        count = page.get_by_role("button", name=label, exact=True).and_(target).count()
        snapshot = target.aria_snapshot()
        BOARD.require(count == 1 and svg.get_attribute("aria-hidden") == "true" and
                      svg.get_attribute("focusable") == "false" and bool(snapshot.strip()), "actual-host-name-observation")
        result.append({"namedRoleCount": count if required else 0, "unnamedRoleCount": 0 if required else count,
                       "ariaSnapshot": snapshot, "reviewDisposition": "Pass" if required else "missing-meaningful-host-name"})
    return result


def capture_context(browser, sources, policies, theme, dpr, forced, out):
    context = browser.new_context(viewport={"width": 1130, "height": 1600},
                                  color_scheme=theme, forced_colors="active" if forced else "none",
                                  device_scale_factor=dpr)
    try:
        page = context.new_page()
        requests, errors, console = [], [], []
        page.on("request", lambda req: requests.append(req.url))
        page.on("pageerror", lambda err: errors.append(type(err).__name__))
        page.on("console", lambda msg: console.append(msg.type))
        context.route("**/*", lambda route: route.abort())
        page.set_content(html(sources, policies, theme), wait_until="load")
        BOARD.require(page.evaluate("matchMedia('(forced-colors: active)').matches") is forced and
                      page.evaluate("devicePixelRatio") == dpr and page.evaluate("visualViewport.scale") == 1,
                      "actual-host-environment")
        reference = page.locator("#system-reference").evaluate(
            "el=>({fg:getComputedStyle(el).color,bg:getComputedStyle(el).backgroundColor})") if forced else None
        if reference:
            BOARD.require(BOARD.contrast(as_hex(reference["fg"]), as_hex(reference["bg"])) >= 4.5,
                          "system-host-contrast")
        for variant in VARIANTS:
            count = page.get_by_role("button", name=variant[2], exact=True).count()
            BOARD.require(count == len(DIRECTIONS) * (len(BOARD.SIZES) * len(BOARD.STATES) + 1),
                          "host-control-name")
        controls = actual_controls(page)
        data = page.locator("[data-sample]").evaluate_all("""items => items.map(button => {
          const svg=button.querySelector('svg'), path=svg.querySelector('path');
          const r=svg.getBoundingClientRect(), st=getComputedStyle(svg), host=getComputedStyle(button);
          return {key:button.dataset.key,concept:button.dataset.concept,policy:button.dataset.policy,
            dir:button.dir,actualDir:host.direction,size:Number(button.dataset.size),state:button.dataset.state,
            placement:button.dataset.placement||'',expanded:button.getAttribute('aria-expanded')||'',
            label:button.getAttribute('aria-label'),box:[r.x,r.y,r.width,r.height],
            fg:host.color,bg:host.backgroundColor,stroke:st.stroke,fill:st.fill,strokeWidth:st.strokeWidth,
            adjustment:host.forcedColorAdjust,svgAdjustment:st.forcedColorAdjust,transform:st.transform,
            arrowTransform:path?getComputedStyle(path).transform:'none',
            hidden:svg.getAttribute('aria-hidden')==='true',
            focusable:svg.getAttribute('focusable')!=='false'||svg.hasAttribute('tabindex')||svg.tabIndex>=0};
        })""")
        stem = f'{"forced" if forced else "rtl"}-{theme}-dpr{dpr}'
        image_name = stem+".png"
        png = page.screenshot(path=str(out/image_name), full_page=True, animations="disabled", scale="device")
        image = Image.open(io.BytesIO(png))
        signals, row_map, observed = {}, {}, []
        variants = {v[0]:v for v in VARIANTS}
        for row in data:
            key, concept, label, placement, expanded = variants[row["key"]]
            size, state, direction = row["size"], row["state"], row["dir"]
            expected = expected_transform(policies[concept], direction, placement, expanded)
            BOARD.require(row["concept"] == concept and row["policy"] == policies[concept]
                          and row["label"] == label and row["actualDir"] == direction
                          and row["placement"] == placement and row["expanded"] == expanded,
                          "host-direction-and-state")
            BOARD.require(row["transform"] == identity(expected[0]) and
                          row["arrowTransform"] == identity(expected[1]), "actual-mirror-policy")
            BOARD.require(row["hidden"] and not row["focusable"] and row["fill"] == "none"
                          and row["stroke"] == row["fg"] and row["strokeWidth"] == "2px",
                          "host-paint-or-decoration")
            if forced:
                BOARD.require(row["fg"] == reference["fg"] and row["bg"] == reference["bg"]
                              and row["adjustment"] == "auto"
                              and row["svgAdjustment"] in ("auto", "preserve-parent-color"), "forced-system-paint")
            else:
                fg, bg = BOARD.pair(BOARD.PALETTE[theme], state)
                BOARD.require(as_hex(row["fg"]) == fg and as_hex(row["bg"]) == bg, "normal-host-palette")
            ratio = BOARD.contrast(as_hex(row["fg"]), as_hex(row["bg"]))
            BOARD.require(ratio >= 4.5, "actual-foreground-contrast")
            values = [v*dpr for v in row.pop("box")]
            BOARD.require(all(v==round(v) for v in values), "device-pixel-box")
            x,y,w,h = map(round, values)
            BOARD.require(w==h==size*dpr and 0<=x<x+w<=image.width and 0<=y<y+h<=image.height, "actual-crop")
            crop = image.crop((x,y,x+w,y+h))
            bg = rgb_value(row["bg"])
            signal = actual_signal(crop, bg)
            foreground = rgb_value(row["fg"])
            signal_span = max(abs(f-b) for f,b in zip(foreground,bg))
            measured = BOARD.measure_pixels(crop, bg)
            index = (direction,size,state,key)
            BOARD.require(index not in signals, "duplicate-actual-sample")
            signals[index] = signal
            row_map[index] = {**measured,"foregroundBackgroundSignal":signal_span,"foreground":row["fg"],"background":row["bg"]}
            observed.append({**row,"cropBox":[x,y,w,h],"contrastRatio":ratio,**measured})
        BOARD.require(len(observed) == len(DIRECTIONS)*len(BOARD.SIZES)*len(BOARD.STATES)*len(VARIANTS),
                      "actual-sample-count")
        comparisons = []
        def observed_relation(a,b,relation):
            left,right = signals[a],signals[b]
            first,second = row_map[a],row_map[b]
            BOARD.require(first["foreground"]==second["foreground"] and first["background"]==second["background"]
                          and first["foregroundBackgroundSignal"]==second["foregroundBackgroundSignal"],
                          "nonmatching-comparison-paint")
            return {"a":list(a),"b":list(b),"relation":relation,
                    "aMaskSha256":first["maskSha256"],"bMaskSha256":second["maskSha256"],
                    **review_support(left,right,a[1]*dpr,relation,first["foregroundBackgroundSignal"])}
        def compare(a,b,relation):
            comparisons.append(observed_relation(a,b,relation))
        for size in BOARD.SIZES:
            for state in BOARD.STATES:
                for key,concept,*_ in VARIANTS:
                    compare(("ltr",size,state,key),("rtl",size,state,key),
                            "mirror" if concept=="chevron-end" else "same")
                compare(("ltr",size,state,"chevron-end"),("rtl",size,state,"chevron-end"),"different")
                for direction in DIRECTIONS:
                    for variant in ("open","closed"):
                        compare((direction,size,state,"left-"+variant),(direction,size,state,"right-"+variant),"mirror")
                    for placement in ("left","right"):
                        compare((direction,size,state,placement+"-open"),(direction,size,state,placement+"-closed"),"different")
        # A real observed logical mirror with wrong "same" policy and a
        # real fixed asymmetric search with wrong "mirror" policy must
        # refuse. The close art is symmetric; its exact matrix observation
        # above, not the pixels alone, establishes no transform.
        wrong_policy = [
            observed_relation(("ltr",16,"normal","chevron-end"),("rtl",16,"normal","chevron-end"),"same"),
            observed_relation(("ltr",16,"normal","search"),("rtl",16,"normal","search"),"mirror"),
        ]
        BOARD.require(not any(r["accepted"] for r in wrong_policy),"actual-wrong-policy-not-refused")
        focus = []
        page.locator("#focus-start").focus()
        for direction in DIRECTIONS:
            for key,concept,label,placement,expanded in VARIANTS:
                page.keyboard.press("Tab")
                actual = page.evaluate("""() => {const el=document.activeElement,s=getComputedStyle(el);
                  return {tag:el.tagName,key:el.dataset.key||null,dir:el.dir,focus:el.dataset.focus||null,
                    label:el.getAttribute('aria-label'),expanded:el.getAttribute('aria-expanded')||'',
                    visible:el.matches(':focus-visible'),outline:s.outlineStyle,outlineWidth:s.outlineWidth,
                    outlineColor:s.outlineColor,bg:s.backgroundColor};}""")
                BOARD.require(actual["tag"]=="BUTTON" and actual["key"]==key and actual["dir"]==direction
                              and actual["focus"]=="fixture" and actual["label"]==label and actual["expanded"]==expanded
                              and actual["visible"] and actual["outline"]=="solid" and actual["outlineWidth"]=="2px"
                              and BOARD.contrast(as_hex(actual["outlineColor"]),as_hex(actual["bg"]))>=3,
                              "actual-keyboard-focus-and-host-state")
                focus.append(actual)
        BOARD.require(not requests and not errors and not console, "unexpected-network-or-browser-error")
        return {"theme":theme,"devicePixelRatio":dpr,"zoom":1,"forcedColorsActive":forced,
                "actualSystemColors":reference,"file":image_name,"imageSizeDevicePx":list(image.size),**BOARD.pin(png),
                "samples":observed,"comparisons":comparisons,"focus":focus,"hostNameControls":controls,
                "wrongPolicyControls":wrong_policy,
                "rawExactMismatchCount":sum(not r["exactMatch"] for r in comparisons),
                "allComparisonsMatch":all(r["accepted"] for r in comparisons),
                "requestCount":len(requests),"pageErrorCount":len(errors),"consoleCount":len(console)}
    finally:
        context.close()


def main():
    if not __debug__:
        raise RuntimeError("optimized-python-refused")
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bun-executable",type=Path,required=True)
    p.add_argument("--browser-executable",type=Path,required=True)
    p.add_argument("--suite",type=Path,required=True)
    p.add_argument("--receipt-dir",type=Path,required=True)
    args=p.parse_args()
    out=args.receipt_dir.resolve()
    BOARD.require(not out.exists() and not out.is_relative_to(BOARD.REPO),"fresh-external-receipt-dir")
    out.mkdir()
    receipt={"schema":"solace.icons.navigation-direction.v1","actualStatus":"Not run",
             "scope":"Exact registered original navigation default sources and one accepted comparison, static fixture-only browser host direction, state, names and system colors; no product renderer, routing, device or assistive-technology qualification.",
             "desktopWebView":"Not run","contexts":[],
             "supportRelationPolicy":{"exactSupportRetained":True,"maximumWeakXorPixels":2,
                 "maximumWeakSignalFraction":"1/16 of actual foreground/background maximum RGB channel distance",
                 "rationale":"Bound only near-background antialias fringe quantization; shape interior and policy matrix still exact. Different control must exceed equivalence."}}
    status=4
    try:
        suite,sources,inputs=BOARD.load_suite(args.suite.resolve(),args.bun_executable.resolve())
        registry=json.loads((BOARD.ROOT/"glyphs.json").read_bytes())["glyphs"]
        policies={name:registry[name]["default"]["provenance"]["direction"] for name in sources}
        BOARD.require(suite["id"]=="navigation" and policies==EXPECTED,"declared-navigation-policy")
        BOARD.require(BOARD.pin(BOARD.read_local(args.browser_executable.resolve(),512*1024*1024))["sha256"]==BOARD.BROWSER_SHA,
                      "wrong-reviewed-browser")
        BOARD.require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        receipt.update(inputs=inputs,procedure=BOARD.pin(Path(__file__).read_bytes()),
                       sourceRevision=BOARD.git("rev-parse","HEAD"),sourceTree=BOARD.git("rev-parse","HEAD^{tree}"),
                       sourceWasClean=BOARD.git("status","--porcelain")=="",
                       browserExecutableSha256=BOARD.BROWSER_SHA,playwrightVersion="1.62.0",
                       pillowVersion=importlib.metadata.version("Pillow"),declaredPolicies=policies)
        BOARD.require(receipt["sourceWasClean"],"source-not-clean")
        with sync_playwright() as pw:
            browser=pw.chromium.launch(executable_path=str(args.browser_executable.resolve()),headless=True,
                                      chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                BOARD.require(browser.version==BOARD.BROWSER_VERSION and
                              not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in argv),
                              "actual-browser-version-or-sandbox")
                receipt.update(browserVersion=browser.version,sandboxActualArgsVerified=True)
                status=1
                for forced in (False,True):
                    for theme in BOARD.PALETTE:
                        for dpr in BOARD.DPRS:
                            row=capture_context(browser,sources,policies,theme,dpr,forced,out)
                            receipt["contexts"].append(row)
                BOARD.require(all(row["allComparisonsMatch"] for row in receipt["contexts"]),"actual-mask-relation")
            finally:
                browser.close()
        BOARD.require(BOARD.load_suite(args.suite.resolve(),args.bun_executable.resolve())[2]==inputs
                      and BOARD.git("status","--porcelain")=="","source-or-inputs-changed")
        receipt.update(actualStatus="Pass",inputsUnchanged=True,
                       visualDisposition="Independent optical review required; pixel support is not recognition.")
        status=0
    except Exception as err:
        receipt.update(actualStatus="Fail" if status==1 else "Not run",failureType=type(err).__name__,failure=str(err)[:400])
    (out/"navigation-receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
    print(receipt["actualStatus"],receipt.get("failure","navigation"))
    return status


if __name__=="__main__":
    raise SystemExit(main())
