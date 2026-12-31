#!/usr/bin/env python3
"""ICON-008 actual repeated native DOM instances, no product renderer or public package."""
import argparse
import hashlib
import importlib.metadata
import importlib.util
import io
import json
from pathlib import Path
import re
import subprocess

from PIL import Image
from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
PACKAGE = ROOT / "packages/icons"
EXPECTED_PATH = ROOT / "tests/fixtures/icons/svg-instance-v1/expectations-v1.json"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
SPEC = importlib.util.spec_from_file_location("shared_glyph_board", PACKAGE/"tests/render-glyph-board.py")
BOARD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BOARD)

SOURCE_PATHS = (
    "bun.lock", "package.json", "packages/ui/package.json", "packages/icons/glyphs.json",
    "packages/icons/src/glyph-source.ts", "packages/icons/src/svg-render.ts",
    "packages/icons/scripts/validate-glyphs.ts", "packages/icons/tests/glyph-source.test.ts",
    "packages/icons/tests/svg-accessibility.test.ts", "packages/icons/tests/render-glyph-board.py",
    "packages/icons/glyphs/undo.svg", "packages/icons/glyphs/warning.svg",
    "docs/design/icon-grammar.md", "docs/design/icon-provenance.md",
    "tests/browser/icons/svg-instance-fixture.ts", "tests/browser/icons/svg-instance-source.d.ts",
    "tests/browser/icons/tsconfig.svg-instance.json", "tests/browser/icons/run-svg-instance-browser.py",
    "tests/fixtures/icons/svg-instance-v1/expectations-v1.json",
)
GRAPH_INPUTS = {
    "packages/icons/glyphs/undo.svg", "packages/icons/glyphs/warning.svg",
    "packages/icons/src/glyph-source.ts", "packages/icons/src/svg-render.ts",
    "tests/browser/icons/svg-instance-fixture.ts",
}


def pin(path):
    return BOARD.pin(path.read_bytes())


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, timeout=20).decode().strip()


def source_identity(expected):
    BOARD.require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    base = expected["acceptedSource"]
    BOARD.require(git("rev-parse", base["revision"]+"^{tree}") == base["tree"] and
                  subprocess.run(["git","merge-base","--is-ancestor",base["revision"],"HEAD"],
                                 cwd=ROOT,check=False).returncode==0, "accepted-base-identity")
    pins = {name: pin(ROOT/name) for name in SOURCE_PATHS}
    registry_pin = expected["registry"]
    BOARD.require(pins[registry_pin["path"]] == {k:registry_pin[k] for k in ("bytes","sha256")},
                  "registry-pin")
    for selected in expected["sources"].values():
        BOARD.require(pins[selected["path"]] == {k:selected[k] for k in ("bytes","sha256")}, "glyph-source-pin")
    return {"revision":git("rev-parse","HEAD"),"tree":git("rev-parse","HEAD^{tree}"),"pins":pins}


def admitted_sources(expected, bun):
    actual = subprocess.check_output([str(bun), "packages/icons/scripts/validate-glyphs.ts"],cwd=ROOT,timeout=15)
    BOARD.require(actual == (PACKAGE/"glyphs.json").read_bytes(), "canonical-registry")
    registry=json.loads(actual)["glyphs"]
    BOARD.require(len(registry)==expected["registry"]["records"], "catalog-count")
    for key,want in expected["sources"].items():
        row=registry[key]["default"]
        BOARD.require("packages/icons/"+row["source"]==want["path"] and
                      row["provenance"]["direction"]==want["direction"] and row["revision"]==want["revision"] and
                      {k:row[k] for k in ("bytes","sha256")}=={k:want[k] for k in ("bytes","sha256")}, "admitted-glyph-pin")
    return BOARD.pin(actual)


def html(theme):
    p=BOARD.PALETTE[theme]
    # Deliberately original fixture host text, independent actual output is
    # compared to the authored expectation. No production component coupling.
    return (
        '<!doctype html><html lang="en"><meta charset="utf-8"><style>'
        f'body{{margin:0;padding:18px;background:{p["canvas"]};color:{p["text"]};font:14px/20px sans-serif}}'
        'h2{font-size:20px;line-height:24px;margin:0 0 8px}'
        '.row{display:flex;gap:10px;align-items:center;margin:6px 0;height:48px}'
        '.key{width:215px;flex-shrink:0}'
        f'button,.sample{{appearance:none;display:grid;place-items:center;width:76px;height:40px;'
        f'box-sizing:border-box;padding:0;border:1px solid currentColor;color:{p["text"]};background:{p["canvas"]};'
        'border-radius:0;font:12px sans-serif;flex-shrink:0}'
        'button>svg,.sample>svg{display:block;overflow:hidden}'
        'button:focus-visible{outline:2px solid currentColor;outline-offset:2px}'
        f'button[data-inverse="true"]{{background:{p["solid-surface"]};color:{p["solid-text"]}}}'
        '@media (forced-colors:active){body{color:CanvasText;background:Canvas}'
        'button,button[data-inverse="true"],#system-button{color:ButtonText;background:ButtonFace;border-color:ButtonText}'
        '.sample,#system-graphic{color:CanvasText;background:Canvas;border-color:CanvasText}'
        'button:focus-visible{outline-color:ButtonText}}'
        '</style><div id="system-button" style="position:absolute;width:0;height:0"></div>'
        '<div id="system-graphic" style="position:absolute;width:0;height:0"></div>'
        '<h2>Original instance fixture</h2><button id="before" type="button">Before</button>'
        '<div class="row"><span class="key">16px · decorative undo</span><button id="undo-a" type="button" aria-label="Undo draft change"></button></div>'
        '<div class="row"><span class="key">20px · decorative undo</span><button id="undo-b" type="button" aria-label="Undo local preview"></button></div>'
        '<div class="row"><span class="key">24px · decorative warning</span><button id="warning-button" type="button" aria-label="Review caution"></button></div>'
        '<div class="row"><span class="key">24px · meaningful undo</span><div class="sample" id="undo-meaningful"></div></div>'
        '<div class="row"><span class="key">16px · meaningful undo</span><div class="sample" id="undo-meaningful-b"></div></div>'
        '<div class="row"><span class="key">20px · meaningful warning</span><div class="sample" id="warning-meaningful"></div></div>'
        '<button id="after" type="button">After</button></html>'
    )


def rgb(value):
    match=re.fullmatch(r"rgb\((\d{1,3}), (\d{1,3}), (\d{1,3})\)",value)
    BOARD.require(match is not None,"nonopaque-computed-color")
    color=tuple(map(int,match.groups()))
    BOARD.require(all(0<=c<=255 for c in color),"invalid-computed-color")
    return color


def hex_color(value):
    return "#"+bytes(rgb(value)).hex()


def system_reference(page, selector):
    return page.locator(selector).evaluate("el=>({foreground:getComputedStyle(el).color,background:getComputedStyle(el).backgroundColor})")


def observe_instances(page, expected, theme, forced, system, *, updated=False):
    palette=BOARD.PALETTE[theme]
    rows=[]
    for wanted in expected["instances"]:
        id=wanted["id"]
        locator=page.locator("#"+id+">svg")
        BOARD.require(locator.count()==1,"single-native-instance")
        actual=locator.evaluate("""svg=>{
          const style=getComputedStyle(svg), parent=getComputedStyle(svg.parentElement), box=svg.getBoundingClientRect();
          const attrs=el=>Object.fromEntries([...el.attributes].map(a=>[a.name,a.value]));
          return {namespace:svg.namespaceURI,tag:svg.localName,attributes:attrs(svg),
            children:[...svg.children].map(el=>({namespace:el.namespaceURI,tag:el.localName,attributes:attrs(el)})),
            width:box.width,height:box.height,stroke:style.stroke,strokeWidth:style.strokeWidth,fill:style.fill,
            foreground:parent.color,background:parent.backgroundColor,adjustment:parent.forcedColorAdjust,
            svgAdjustment:style.forcedColorAdjust,tabIndex:svg.tabIndex,hostTag:svg.parentElement.tagName,
            svgIdCount:(svg.hasAttribute('id')?1:0)+svg.querySelectorAll('[id]').length,
            titleCount:svg.querySelectorAll('title').length};
        }""")
        size=24 if updated and id=="undo-a" else wanted["size"]
        wanted_attrs={"viewBox":"0 0 24 24","fill":"none","stroke":"currentColor","stroke-width":"2",
                      "stroke-linecap":"round","stroke-linejoin":"round","width":str(size),"height":str(size),"focusable":"false"}
        if wanted["mode"]=="decorative":
            wanted_attrs["aria-hidden"]="true"
        else:
            wanted_attrs.update(role="img",**{"aria-label":wanted["label"]})
        BOARD.require(actual["namespace"]=="http://www.w3.org/2000/svg" and actual["tag"]=="svg"
                      and actual["attributes"]==wanted_attrs and actual["width"]==actual["height"]==size
                      and actual["svgIdCount"]==actual["titleCount"]==0 and actual["tabIndex"]==-1,
                      "native-instance-geometry-or-semantics")
        paths=expected["expectedGeometry"][wanted["concept"]]
        BOARD.require(actual["children"]==[{"namespace":"http://www.w3.org/2000/svg","tag":"path",
                                            "attributes":{"d":path}} for path in paths],"exact-original-geometry")
        BOARD.require(actual["stroke"]==actual["foreground"] and actual["strokeWidth"]=="2px" and
                      actual["fill"]=="none","inherited-paint")
        if forced:
            reference=system["button" if wanted["mode"]=="decorative" else "graphic"]
            BOARD.require(actual["foreground"]==reference["foreground"] and actual["background"]==reference["background"]
                          and actual["adjustment"]=="auto" and actual["svgAdjustment"] in ("auto","preserve-parent-color"),
                          "actual-system-paint")
        else:
            fg,bg=(palette["solid-text"],palette["solid-surface"]) if updated and id=="undo-a" else (palette["text"],palette["canvas"])
            BOARD.require(hex_color(actual["foreground"])==fg and hex_color(actual["background"])==bg,"actual-host-paint")
        ratio=BOARD.contrast(hex_color(actual["foreground"]),hex_color(actual["background"]))
        BOARD.require(ratio>=3,"meaningful-shape-contrast")
        if wanted["mode"]=="decorative":
            host=page.locator("#"+id)
            name_count=page.get_by_role("button",name=wanted["hostLabel"],exact=True).and_(host).count()
            svg_img_count=page.get_by_role("img").and_(locator).count()
            snapshot=host.aria_snapshot()
            BOARD.require(name_count==1 and svg_img_count==0 and actual["hostTag"]=="BUTTON"
                          and "img" not in snapshot, "decorative-host-accessible-name")
        else:
            name_count=page.get_by_role("img",name=wanted["label"],exact=True).and_(locator).count()
            svg_img_count=page.get_by_role("img").and_(locator).count()
            snapshot=locator.aria_snapshot()
            BOARD.require(name_count==svg_img_count==1 and actual["hostTag"]=="DIV"
                          and bool(snapshot.strip()),"meaningful-accessible-name")
        rows.append({"id":id,"concept":wanted["concept"],"mode":wanted["mode"],"nameCount":name_count,
                     "svgImageRoleCount":svg_img_count,"ariaSnapshot":snapshot,
                     "contrastRatio":ratio,**actual})
    BOARD.require(page.get_by_role("img").count()==3 and page.locator("svg").count()==6,
                  "actual-repeated-role-inventory")
    ids=page.locator("[id]").evaluate_all("items=>items.map(el=>el.id)")
    BOARD.require(len(ids)==len(set(ids)) and page.locator("svg[id],svg [id],svg title").count()==0
                  and page.locator("before").count()==0,"actual-unique-instance-ids-or-label-markup")
    return rows,ids


def actual_ax_images(cdp, expected):
    # Playwright retains its actual YAML snapshot, which may quote a scalar
    # containing a colon. Inspect the independent actual Chromium AX role and
    # literal accessible name, never a brittle serialization prefix.
    tree=cdp.send("Accessibility.getFullAXTree")
    rows=[{"role":node.get("role",{}).get("value"),"name":node.get("name",{}).get("value"),
           "ignored":node.get("ignored")} for node in tree["nodes"]
          if node.get("role",{}).get("value") in ("image","img")]
    names=sorted(item["label"] for item in expected["instances"] if item["mode"]=="meaningful")
    exposed=[row for row in rows if row["ignored"] is False]
    BOARD.require(len(exposed)==len(names) and all(row["role"]=="image" and isinstance(row["name"],str)
                                                  for row in exposed)
                  and sorted(row["name"] for row in exposed)==names,"actual-independent-ax-image-inventory")
    return rows


def focus_observation(page,id):
    actual=page.evaluate("""() => {const node=document.activeElement,s=getComputedStyle(node);
      return {id:node.id,tag:node.tagName,focusVisible:node.matches(':focus-visible'),
        outlineStyle:s.outlineStyle,outlineWidth:s.outlineWidth,outlineColor:s.outlineColor,background:s.backgroundColor};}""")
    BOARD.require(actual["id"]==id and actual["tag"]=="BUTTON" and actual["focusVisible"] and
                  actual["outlineStyle"]=="solid" and actual["outlineWidth"]=="2px","native-keyboard-focus")
    BOARD.require(BOARD.contrast(hex_color(actual["outlineColor"]),hex_color(actual["background"]))>=3,
                  "native-focus-contrast")
    return actual


def context_run(browser, bundle, expected, theme, dpr, forced, out):
    ctx=browser.new_context(viewport={"width":640,"height":490},color_scheme=theme,
                            forced_colors="active" if forced else "none",device_scale_factor=dpr)
    try:
        page=ctx.new_page()
        requests=[];errors=[];console=[]
        page.on("request",lambda req:requests.append(req.url))
        page.on("pageerror",lambda err:errors.append(type(err).__name__))
        page.on("console",lambda msg:console.append(msg.type))
        ctx.route("**/*",lambda route:route.abort())
        page.set_content(html(theme),wait_until="load")
        page.add_script_tag(content=bundle.decode("utf-8"),type="module")
        page.wait_for_function("window.svgInstanceFixture !== undefined")
        BOARD.require(page.evaluate("devicePixelRatio") == dpr and page.evaluate("visualViewport.scale")==1 and
                      page.evaluate("matchMedia('(forced-colors: active)').matches") is forced,"actual-browser-environment")
        system=({"button":system_reference(page,"#system-button"),"graphic":system_reference(page,"#system-graphic")}
                if forced else None)
        cdp=ctx.new_cdp_session(page)
        rows,ids=observe_instances(page,expected,theme,forced,system)
        before_ax=actual_ax_images(cdp,expected)
        negatives=page.evaluate("svgInstanceFixture.negatives()")
        BOARD.require(negatives=={"before":6,"after":6,"creationCalls":0,"rows":expected["expectedRefusals"]},
                      "actual-invalid-definition-or-options-refusal")
        # Sequential real keyboard and pointer activation; SVGs are not Tab stops.
        tab=[]
        for id in expected["expectedTabOrder"]:
            page.keyboard.press("Tab")
            tab.append(focus_observation(page,id))
            if id=="undo-a":
                stem=f'{"forced" if forced else "normal"}-{theme}-dpr{dpr}.png'
                png=page.screenshot(path=str(out/stem),full_page=True,animations="disabled",scale="device")
                image=Image.open(io.BytesIO(png))
                for row in rows:
                    crop,box=BOARD.browser_crop(page,page.locator("#"+row["id"]+">svg"),image,dpr)
                    row["cropDevicePx"]=box
                    row["actualPaint"]=BOARD.measure_pixels(crop,rgb(row["background"]))
                page.keyboard.press("Enter")
            elif id=="undo-b":
                page.keyboard.press("Space")
            elif id=="warning-button":
                page.locator("#warning-button").click()
        BOARD.require(page.evaluate("svgInstanceFixture.readCalls()")==expected["expectedHostActions"],
                      "actual-native-host-action-sequence")
        # Meaningful graphics are intentionally not interactive controls.
        page.locator("#undo-meaningful>svg").click()
        BOARD.require(page.evaluate("svgInstanceFixture.readCalls()")==expected["expectedHostActions"] and
                      page.evaluate("document.activeElement.localName")!="svg","meaningful-graphic-not-control")
        update=page.evaluate("svgInstanceFixture.isolatedUpdate()")
        BOARD.require(update=={"priorDetached":True,"otherUntouched":True},"fresh-instance-replacement")
        after,after_ids=observe_instances(page,expected,theme,forced,system,updated=True)
        after_ax=actual_ax_images(cdp,expected)
        BOARD.require(ids==after_ids,"host-identities-unchanged")
        # The screenshot-derived crop and mask are distinct from actual DOM
        # comparison. Remove only those observations before sibling equality.
        for before,current in zip(rows,after):
            if before["id"]!="undo-a":
                BOARD.require({k:v for k,v in before.items() if k not in ("cropDevicePx","actualPaint")}==current,
                              "unrelated-instance-changed")
        BOARD.require(not requests and not errors and not console,"unexpected-network-or-browser-error")
        return {"theme":theme,"devicePixelRatio":dpr,"zoom":1,"forcedColorsActive":forced,
                "systemColors":system,"instances":rows,"actualIds":ids,"negativeControls":negatives,"actualAXImages":before_ax,
                "tabObservations":tab,"actualHostActions":page.evaluate("svgInstanceFixture.readCalls()"),
                "afterIsolatedUpdate":after,"afterAXImages":after_ax,"update":update,"file":stem,"imageSizeDevicePx":list(image.size),**BOARD.pin(png),
                "requestCount":len(requests),"pageErrorCount":len(errors),"consoleCount":len(console)}
    finally:ctx.close()


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bun-executable",type=Path,required=True)
    p.add_argument("--browser-executable",type=Path,required=True)
    p.add_argument("--receipt-dir",type=Path,required=True)
    args=p.parse_args()
    out=args.receipt_dir.resolve()
    BOARD.require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt-dir")
    out.mkdir()
    receipt={"schema":"solace.icons.svg-instance-browser.v1","scope":"Exact two previously admitted originals and six isolated native instances. Actual local browser source fixture only; no product React, package export, third-party content, device or AT qualification.",
             "actualStatus":"Not run","browserExecuted":False,"desktopWebView":"Not run","contexts":[]}
    status=4
    try:
        BOARD.require(__debug__,"optimized-python-refused")
        expected=json.loads(EXPECTED_PATH.read_bytes())
        before=source_identity(expected)
        bun=args.bun_executable.resolve();browser_exe=args.browser_executable.resolve()
        BOARD.require(BOARD.pin(BOARD.read_local(bun,512*1024*1024))["sha256"]==BUN_SHA,
                      "wrong-reviewed-bun")
        BOARD.require(BOARD.pin(BOARD.read_local(browser_exe,512*1024*1024))["sha256"]==BOARD.BROWSER_SHA,
                      "wrong-reviewed-browser")
        BOARD.require(importlib.metadata.version("playwright")=="1.62.0","wrong-playwright")
        version=subprocess.check_output([str(bun),"--version"],timeout=10).decode().strip()
        revision=subprocess.check_output([str(bun),"--revision"],timeout=10).decode().strip()
        BOARD.require(version=="1.5.0" and (revision.startswith("1.5.0+9749a871a") or revision=="9749a871a"),"wrong-bun")
        receipt.update(source=before,fixture=pin(EXPECTED_PATH),bunExecutableSha256=BUN_SHA,bunVersion=version,bunRevision=revision,
                       browserExecutableSha256=BOARD.BROWSER_SHA,playwrightVersion="1.62.0",
                       pillowVersion=importlib.metadata.version("Pillow"),canonicalRegistry=admitted_sources(expected,bun))
        bundle_path=out/"svg-instance-fixture.mjs";metafile=out/"metafile.json";buildlog=out/"build.log"
        result=subprocess.run([str(bun),"build","tests/browser/icons/svg-instance-fixture.ts","--target=browser","--format=esm",
                               "--packages=external","--outfile",str(bundle_path),"--metafile="+str(metafile)],
                              cwd=ROOT,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90,check=False)
        buildlog.write_bytes(result.stdout)
        receipt.update(buildExit=result.returncode,buildLog=pin(buildlog))
        BOARD.require(result.returncode==0 and bundle_path.is_file() and metafile.is_file(),"actual-browser-bundle")
        bundle=bundle_path.read_bytes();metadata=json.loads(metafile.read_bytes())
        GRAPH=set(metadata["inputs"])
        BOARD.require(GRAPH==GRAPH_INPUTS and len(metadata["outputs"])==1 and
                      all(not x["imports"] for x in metadata["outputs"].values()),"bounded-selected-bundle-graph")
        receipt.update(bundle=pin(bundle_path),metafile=pin(metafile),
                       actualGraph={"inputs":sorted(GRAPH),"outputImports":0,"outputCount":1})
        with sync_playwright() as pw:
            browser=pw.chromium.launch(executable_path=str(browser_exe),headless=True,chromium_sandbox=True,
                                        timeout=60000,args=["--enable-automation"])
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                BOARD.require(browser.version==BOARD.BROWSER_VERSION and
                              not any("--no-sandbox" in arg or "--disable-setuid-sandbox" in arg for arg in argv),
                              "actual-browser-version-or-sandbox")
                status=1;receipt.update(browserExecuted=True,browserVersion=browser.version,sandboxActualArgsVerified=True)
                for forced in (False,True):
                    for theme in BOARD.PALETTE:
                        for dpr in BOARD.DPRS:
                            receipt["contexts"].append(context_run(browser,bundle,expected,theme,dpr,forced,out))
            finally:browser.close()
        BOARD.require(source_identity(expected)==before and admitted_sources(expected,bun)==receipt["canonicalRegistry"]
                      and pin(bundle_path)==receipt["bundle"] and pin(metafile)==receipt["metafile"],"source-input-artifact-changed")
        receipt.update(actualStatus="Pass",sourceInputsArtifactsUnchanged=True,visualDisposition="Independent actual image and source review required.")
        status=0
    except Exception as err:
        receipt.update(actualStatus="Fail" if status==1 else "Not run",failureType=type(err).__name__,failure=str(err)[:400])
    (out/"svg-instance-receipt.json").write_text(json.dumps(receipt,sort_keys=True,indent=2)+"\n")
    print(receipt["actualStatus"],receipt.get("failure","svg-instance"))
    return status


if __name__=="__main__":
    raise SystemExit(main())
