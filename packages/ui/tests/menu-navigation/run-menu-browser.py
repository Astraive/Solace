#!/usr/bin/env python3
"""Original isolated UI-009 actual finite command-menu fixture."""
from pathlib import Path
from argparse import ArgumentParser
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
from urllib.parse import urlsplit
import hashlib,importlib.metadata,json,math,subprocess,threading

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[3]; UI=ROOT/"packages/ui"
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BANK_SHA="f48a27806adf47a2cec5e1c87b154cfd9440469cce4d2848b1ef4ad8a842b937"
def require(ok,reason):
    if not ok:raise RuntimeError(reason)
def pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
def file(path):
    require(path.is_file() and not path.is_symlink(),"file-role")
    return path.read_bytes()
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,timeout=30)
def source(bank):
    b=bank["source"];base=b["revision"];tree=b["tree"]
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    require(git("rev-parse",base+"^{tree}").decode().strip()==tree and subprocess.run(
        ["git","merge-base","--is-ancestor",base,"HEAD"],cwd=ROOT).returncode==0,"accepted-source")
    names=git("diff","--name-only",base,"HEAD").decode().splitlines()
    require(names and all(n in ("packages/ui/src/Menu.tsx","packages/ui/src/MenuItem.tsx","packages/ui/src/menu.css","packages/ui/tests/menu-navigation.test.tsx") or
                          n.startswith("packages/ui/tests/menu-navigation/") for n in names),"non-owned-change")
    pins={}
    for name,value in b["sourcePins"].items():
        raw=file(ROOT/name);require(pin(raw)==value and git("show",base+":"+name)==raw,"accepted-pin:"+name);pins[name]=value
    for name in names:pins[name]=pin(file(ROOT/name))
    return {"revision":git("rev-parse","HEAD").decode().strip(),"tree":git("rev-parse","HEAD^{tree}").decode().strip(),
            "acceptedRevision":base,"acceptedTree":tree,"pins":pins}
def dependencies(bank):
    vendor=bank["source"]["installedVendorPins"];out={}
    for name,p in vendor.items():
        path=(ROOT/"node_modules"/name).resolve(strict=True)
        require(path.is_relative_to(ROOT) and pin(file(path))==p,"vendor-pin:"+name);out[name]=p
    for name,version in (("@ui-sdk/core","0.1.0-beta.26"),("@ui-sdk/react","0.1.0-beta.26"),("react","19.3.1"),("react-dom","19.3.1")):
        raw=file((ROOT/"node_modules"/name/"package.json").resolve(strict=True));meta=json.loads(raw)
        require(meta["name"]==name and meta["version"]==version and f"{name}@{version}" in file(ROOT/"bun.lock").decode(),"installed-package")
        out[name]={"version":version,"identity":pin(raw)}
    return out
def run(argv,out,name):
    p=subprocess.run([str(x) for x in argv],cwd=ROOT,capture_output=True,timeout=120)
    (out/(name+".stdout")).write_bytes(p.stdout);(out/(name+".stderr")).write_bytes(p.stderr)
    return {"id":name,"exit":p.returncode,"stdout":pin(p.stdout),"stderr":pin(p.stderr)}
def graph(meta):
    names=meta["inputs"];out=meta["outputs"]
    require(any("packages/ui/src/Menu.tsx" in n for n in names) and any("packages/ui/src/MenuItem.tsx" in n for n in names) and
            any("node_modules/@ui-sdk/react/dist/menu.js" in n for n in names) and
            any("node_modules/@ui-sdk/core/dist/components/menu/menu.js" in n for n in names),"actual-wrapper-vendor-graph")
    require(len(out)==1 and not next(iter(out.values()))["imports"],"emitted-external-imports")
    require(all(n.startswith(("packages/ui/","node_modules/react/","node_modules/react-dom/","node_modules/scheduler/","node_modules/@ui-sdk/")) for n in names),"unexpected-graph")
    return {"inputCount":len(names),"inputs":sorted(names),"outputImports":0}
def rgb(x):
    require(x.startswith("rgb("),"computed-color")
    return [int(v.strip()) for v in x[4:-1].split(",")]
def composite(x,under):
    if x.startswith("rgb("):return rgb(x)
    require(x.startswith("rgba("),"computed-rgba-color")
    vals=[float(v.strip()) for v in x[5:-1].split(",")]
    require(len(vals)==4 and 0<=vals[3]<=1,"computed-rgba-components")
    return [round(c*vals[3]+u*(1-vals[3])) for c,u in zip(vals[:3],under)]
def hexrgb(x):return [int(x[i:i+2],16) for i in (1,3,5)]
def lum(v):
    def ch(x):return x/12.92 if x<=0.04045 else ((x+0.055)/1.055)**2.4
    return sum(k*ch(i/255) for k,i in zip((.2126,.7152,.0722),v))
def ratio(a,b):
    m,n=sorted((lum(a),lum(b)));return (n+.05)/(m+.05)

OBSERVE="""() => {
 const visible=e=>!!e&&e.getClientRects().length>0&&getComputedStyle(e).visibility==='visible'&&getComputedStyle(e).display!=='none';
 const rect=e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height}};
 const css=e=>{const s=getComputedStyle(e);return {color:s.color,background:s.backgroundColor,outline:s.outlineColor,outlineStyle:s.outlineStyle,outlineWidth:s.outlineWidth,visibility:s.visibility,transition:s.transitionDuration,animation:s.animationDuration}};
 const roleIds=['document-actions','unavailable-actions'],focus=document.activeElement;
 const panels=roleIds.map(owner=>{
  const host=document.getElementById(owner), trigger=host.querySelector('.solace-menu-trigger'), panel=host.querySelector('.solace-menu-content');
  const same=trigger&&window.menuOriginalTriggers.get(owner)===trigger;
  const open=visible(panel)&&trigger?.getAttribute('aria-expanded')==='true';
  const rows=open?Array.from(panel.querySelectorAll('[data-solace-menu-id]')).map(e=>{
   const cue=e.querySelector('.solace-menu-active-cue'),disabled=e.querySelector('.solace-menu-disabled-cue'),label=e.children[1];
   return {id:e.dataset.solaceMenuId,role:e.getAttribute('role'),label:label.textContent,disabled:e.getAttribute('aria-disabled')==='true',
    active:e.hasAttribute('data-highlighted'),focused:focus===e||e.contains(focus),tabindex:e.getAttribute('tabindex'),marker:visible(cue)?cue.textContent:null,
    markerHidden:cue.getAttribute('aria-hidden'),disabledCue:disabled?.textContent??null,css:css(e),labelCss:css(label),markerCss:css(cue),disabledCss:disabled?css(disabled):null,
    rowBox:rect(e),labelBox:rect(label),markerBox:rect(cue),disabledBox:disabled?rect(disabled):null};
  }):[];
  return {owner,trigger:trigger?{name:trigger.textContent,expanded:trigger.getAttribute('aria-expanded'),hasPopup:trigger.getAttribute('aria-haspopup'),same,focused:focus===trigger,type:trigger.type}:null,
   open,panel:open?{role:panel.getAttribute('role'),css:css(panel),theme:panel.closest('[data-solace-theme]')?.dataset.solaceTheme,local:host.contains(panel)&&panel.closest('.solace-menu-owner')===trigger.closest('.solace-menu-owner'),
    groups:[...panel.querySelectorAll('.solace-menu-group-label')].map(e=>e.textContent),separators:panel.querySelectorAll('[role=separator]').length}:null,rows};
 });
 const focusId=focus?.closest('[data-solace-menu-id]')?.dataset.solaceMenuId??(focus?.classList.contains('solace-menu-content')?'menu-content':focus?.classList.contains('solace-menu-trigger')?focus.closest('section').id:focus?.id||null);
 const active=panels.flatMap(p=>p.rows.filter(r=>r.active)).map(r=>r.id);const opened=panels.filter(p=>p.open).map(p=>p.owner);
 const note=document.getElementById('authored');
 return {panels,opened,active,focus:focusId,authored:{text:note.textContent,inline:note.getAttribute('style'),color:getComputedStyle(note).color},system:css(document.getElementById('system')),
  forced:matchMedia('(forced-colors:active)').matches,reduced:matchMedia('(prefers-reduced-motion:reduce)').matches};
}"""
def browser_run(browser,assets,bank,supplements,out,receipt):
    requests=[];served=[];errors=[];console=[]
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            parsed=urlsplit(self.path)
            if parsed.path not in assets or parsed.query:
                self.send_response(404);self.end_headers();return
            data,mime=assets[parsed.path];served.append({"path":parsed.path,"identity":pin(data)})
            self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)))
            self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(data)
        def log_message(self,*args):pass
    server=ThreadingHTTPServer(("127.0.0.1",0),Handler);worker=threading.Thread(target=server.serve_forever,daemon=True);worker.start()
    origin="http://127.0.0.1:"+str(server.server_port);contexts=[];rows=[];receipt["observations"]=rows
    by_owner={bank["fixture"][k]["id"]:bank["fixture"][k] for k in ("main","allDisabled")}
    def new_page(forced=False):
        c=browser.new_context(viewport={"width":900,"height":560},service_workers="block",forced_colors="active" if forced else "none",
                              reduced_motion="reduce" if forced else "no-preference")
        contexts.append(c);page=c.new_page()
        page.on("request",lambda e:requests.append(e.url))
        page.on("pageerror",lambda e:errors.append(str(e)[:350]))
        page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:500]}))
        allowed={origin+p for p in assets};page.route("**/*",lambda r:r.continue_() if r.request.url in allowed else r.abort())
        page.goto(origin+"/fixture.html");page.wait_for_function("typeof window.menuFixture==='object' && document.querySelectorAll('.solace-menu-trigger').length===2")
        page.evaluate("window.menuOriginalTriggers=new Map(['document-actions','unavailable-actions'].map(id=>[id,document.querySelector('#'+id+' .solace-menu-trigger')]))")
        return page
    def trigger(page,owner="document-actions"):return page.locator("#"+owner+" .solace-menu-trigger")
    def item(page,id):return page.locator('[data-solace-menu-id="'+id+'"]')
    def observe(page):return page.evaluate(OBSERVE)
    def semantic(page,obs,forced=False):
        require(len(obs["opened"])<=1 and len(obs["active"])<=1,"more-than-one-visible-menu")
        require(obs["authored"]["text"]=="Original sample note" and "43, 110, 145" in obs["authored"]["inline"],"authored-inline-changed")
        if not forced:require(obs["authored"]["color"]=="rgb(43, 110, 145)","authored-theme-repaint")
        result={}
        for p in obs["panels"]:
            spec=by_owner[p["owner"]];t=p["trigger"]
            if t is not None:
                require(t["name"]==spec["label"] and t["type"]=="button" and t["hasPopup"]=="menu" and t["same"] and
                        (t["expanded"]=="true")==p["open"] and page.get_by_role("button",name=spec["label"],exact=True).count()==1,"trigger-identity-or-native-role")
            if not p["open"]:continue
            panel=p["panel"];require(panel["role"]=="menu" and panel["local"] and panel["theme"]==spec["theme"],"menu-role-or-theme")
            require(panel["groups"]==[g["label"] for g in spec["groups"]] and panel["separators"]==len(spec["groups"])-1,"group-separators")
            menu=page.locator("#"+spec["id"]+" [role=menu]");require(menu.count()==1,"local-visible-menu")
            ax=menu.aria_snapshot();result[p["owner"]]=ax
            require(len(p["rows"])==sum(len(g["items"]) for g in spec["groups"]),"row-inventory")
            for g in spec["groups"]:
                require(menu.get_by_role("group",name=g["label"],exact=True).count()==1,"actual-named-group:"+g["label"])
            expected=[(i["id"],i["label"],i["disabled"]) for g in spec["groups"] for i in g["items"]]
            require([(r["id"],r["label"],r["disabled"]) for r in p["rows"]]==expected,"exact-menu-items")
            for r in p["rows"]:
                actual=menu.get_by_role("menuitem",name=r["label"],exact=True)
                require(actual.count()==1 and r["role"]=="menuitem" and r["markerHidden"]=="true" and
                        (r["marker"]=="›")==r["active"],"named-row-or-marker:"+r["id"])
                if r["disabled"]:
                    require(actual.is_disabled() and not r["active"] and not r["focused"] and r["tabindex"] is None and r["disabledCue"]=="Unavailable",
                            "disabled-nonnavigable-row:"+r["id"])
                if not forced:
                    bg=r["css"]["background"]
                    if bg=="rgba(0, 0, 0, 0)":bg=panel["css"]["background"]
                    r["labelContrast"]=ratio(rgb(r["labelCss"]["color"]),rgb(bg))
                    require(r["labelContrast"]>=4.5,"normal-menu-label-contrast:"+r["id"])
                    if r["marker"]:
                        r["markerContrast"]=ratio(rgb(r["markerCss"]["color"]),rgb(bg));require(r["markerContrast"]>=3,"normal-active-marker-contrast")
        if not obs["opened"]:require(page.get_by_role("menu").count()==0,"closed-active-menu-role")
        return result
    def expect(page,step,detail=None):
        tag=step["id"];wanted=step["expected"];opened=[] if wanted["open"] is None else [wanted["open"]];active=[] if wanted["active"] is None else [wanted["active"]]
        until={"opened":opened,"active":active,"focus":wanted["focus"]}
        try:
            page.wait_for_function("""([fn,e])=>{const o=eval('('+fn+')')();return JSON.stringify(o.opened)===JSON.stringify(e.opened)&&JSON.stringify(o.active)===JSON.stringify(e.active)&&(e.focus==='actual-unowned-or-declared-current-outside'||o.focus===e.focus)}""",arg=[OBSERVE,until],timeout=2200)
        except Exception:pass
        obs=observe(page);ledger=page.evaluate("menuFixture.ledger()");row={"id":tag,"actual":obs,"ledger":ledger,"agentResult":detail};rows.append(row)
        row["ax"]=semantic(page,obs)
        require(obs["opened"]==opened and obs["active"]==active and ledger["actions"]==wanted["actions"],"actual-open-active-requests:"+tag)
        if wanted["focus"]=="actual-unowned-or-declared-current-outside":
            require(obs["focus"] in (None,"before-menu","after-menu","outside-focus") and obs["panels"][0]["trigger"] is None,"invalidated-invoker-focus:"+tag)
        else:require(obs["focus"]==wanted["focus"],"actual-focus:"+tag)
        if wanted.get("restoreExactSameLiveTrigger"):
            t=next(p["trigger"] for p in obs["panels"] if p["owner"]==wanted["focus"])
            require(t["same"] and t["focused"],"same-valid-trigger:"+tag)
        if wanted.get("untrustedEvent"):require(ledger["actorEvents"][-1]["type"]=="click" and ledger["actorEvents"][-1]["trusted"] is False,"actual-untrusted-contrast")
        if detail is not None:require(ledger["decisions"][-1]["allowed"] is True,"actual-scoped-agent-step")
        previous=rows[-2]["ledger"]["actorEvents"] if len(rows)>1 else []
        events=ledger["actorEvents"][len(previous):]
        row["newActorEvents"]=events
        key_steps={"tab-main":"Tab","keyboard-open":"Enter","arrow-down-skip-disabled":"ArrowDown","arrow-up-skip-disabled":"ArrowUp","end-last":"End","home-first":"Home",
                   "arrow-up-wrap":"ArrowUp","arrow-down-wrap":"ArrowDown","keyboard-active-choose":"Enter","escape-open":"Enter","escape-close":"Escape",
                   "all-disabled-enter":"Enter","all-disabled-arrow":"ArrowDown","all-disabled-escape":"Escape"}
        if tag in key_steps:require(any(e["type"]=="keydown" and e.get("key")==key_steps[tag] and e["trusted"] for e in events),"actual-trusted-key:"+tag)
        targets={"disabled-click":"pin-note","pointer-reopen":"trigger","pointer-choice":"archive-note","outside-open":"trigger","outside-focus-dismiss":"outside-focus","agent-opened-for-press":"trigger","all-disabled-open":"trigger"}
        if tag in targets:require(any(e["type"]=="pointerdown" and e["target"]==targets[tag] and e["trusted"] and e.get("pointerType")=="mouse" for e in events),"actual-trusted-pointer:"+tag)
        if tag in ("keyboard-open","disabled-click","pointer-archive-highlight","all-disabled-open"):page.screenshot(path=str(out/(tag+".png")))
    def raster(path,box,ink,bg):
        from PIL import Image
        im=Image.open(path).convert("RGB");x0=max(0,math.floor(box["x"]));y0=max(0,math.floor(box["y"]));x1=min(im.width,math.ceil(box["x"]+box["width"]));y1=min(im.height,math.ceil(box["y"]+box["height"]))
        require(x1>x0 and y1>y0,"nonempty-raster-crop")
        px=list(im.crop((x0,y0,x1,y1)).getdata());a=tuple(ink);b=tuple(bg)
        return {"crop":[x0,y0,x1,y1],"pixels":len(px),"foreground":list(ink),"background":list(bg),"foregroundInk":sum(p==a for p in px),"backgroundInk":sum(p==b for p in px),"ratio":ratio(ink,bg)}
    try:
        page=new_page()
        for step in bank["trace"][:-1]:
            tag=step["id"];detail=None
            keys={"tab-main":"Tab","keyboard-open":"Enter","arrow-down-skip-disabled":"ArrowDown","arrow-up-skip-disabled":"ArrowUp","end-last":"End","home-first":"Home",
                  "arrow-up-wrap":"ArrowUp","arrow-down-wrap":"ArrowDown","keyboard-active-choose":"Enter","escape-open":"Enter","escape-close":"Escape",
                  "all-disabled-enter":"Enter","all-disabled-arrow":"ArrowDown","all-disabled-escape":"Escape"}
            if tag=="keyboard-active-choose":
                # Exact separate original independent fixture banks, not a rewrite
                # of the 31-row main bank. Both supplements share current owner.
                prevented,nested_bank,pointer_bank=supplements
                pe=prevented["expected"]
                page.evaluate("menuFixture.preventNextEnter()");page.keyboard.press("Enter")
                expect(page,{"id":pe["id"],"expected":{"open":"document-actions","active":pe["highlightedId"],
                    "focus":pe["focusId"],"actions":pe["actions"]}})
                require(any(e["type"]=="keydown" and e.get("key")=="Enter" and e["trusted"] and e["defaultPrevented"]
                    and e["target"]=="rename-note" for e in rows[-1]["newActorEvents"]) and
                    not any(e["type"]=="click" for e in rows[-1]["newActorEvents"]),"actual-prevented-trusted-native-key")
                ne=nested_bank["rows"][0]["expected"]
                page.evaluate("menuFixture.armNestedEnter()");page.keyboard.press("Enter")
                expect(page,{"id":nested_bank["rows"][0]["id"],"expected":{"open":"document-actions",
                    "active":ne["activeId"],"focus":ne["focusId"],"actions":ne["actions"]}})
                nested=rows[-1]["ledger"]["nestedAttempts"]
                require(nested==[{"nativeTrusted":ne["originalNativeKeyTrusted"],"nativePhase":ne["originalKeyPhaseAtInjection"],
                                  "samePanel":ne["originalKeyCurrentTargetAtInjection"]=="panel","before":0,"after":0,"prevented":True}]
                        and any(e["type"]=="keydown" and e.get("key")=="Enter" and e["trusted"] for e in rows[-1]["newActorEvents"])
                        and len([e for e in rows[-1]["newActorEvents"] if e["type"]=="click" and not e["trusted"]
                                 and e["target"]=="rename-note"])==1,"actual-nested-script-during-native-key")
                # Separate later browser call/task. Observe actual old event
                # phase/currentTarget before one false click on same owner and row.
                se=nested_bank["rows"][1]["expected"]
                page.evaluate("menuFixture.staleScript()")
                expect(page,{"id":nested_bank["rows"][1]["id"],"expected":{"open":"document-actions",
                    "active":se["activeId"],"focus":se["focusId"],"actions":se["actions"],"untrustedEvent":True}})
                require(rows[-1]["ledger"]["staleAttempts"]==[{"priorPhase":se["previousOriginalKeyPhase"],
                            "priorCurrentTargetNull":se["previousOriginalKeyCurrentTarget"] is None,"before":0,"after":0}]
                        and not any(e["type"]=="keydown" for e in rows[-1]["newActorEvents"]),"actual-stale-script-no-key")
            if tag in keys:page.keyboard.press(keys[tag])
            elif tag=="initial-closed":page.locator("#before-menu").focus()
            elif tag=="pointer-highlight":item(page,"rename-note").hover()
            elif tag=="disabled-hover":item(page,"pin-note").hover()
            elif tag=="disabled-click":
                b=item(page,"pin-note").bounding_box();require(b,"disabled-pointer-bounds")
                page.mouse.click(b["x"]+b["width"]/2,b["y"]+b["height"]/2)
            elif tag in ("pointer-reopen","outside-open","agent-opened-for-press"):trigger(page).click()
            elif tag=="pointer-archive-highlight":item(page,"archive-note").hover()
            elif tag=="pointer-choice":item(page,"archive-note").click()
            elif tag=="outside-focus-dismiss":page.locator("#outside-focus").click()
            elif tag=="untrusted-trigger-refused":
                negative=supplements[2]["rows"][1];prior=rows[-1]["ledger"]
                trigger(page).evaluate("""e=>{const init={bubbles:true,cancelable:true,pointerType:"mouse",button:0,isPrimary:true,pointerId:1};
                    e.dispatchEvent(new PointerEvent("pointerdown",init));e.dispatchEvent(new PointerEvent("pointerup",init));}""")
                expect(page,{"id":negative["id"],"expected":{"open":None,"active":None,"focus":"outside-focus","actions":prior["actions"]}})
                current=rows[-1];events=current["newActorEvents"]
                require([(e["type"],e["owner"],e["target"],e["trusted"],e.get("pointerType"),e.get("button")) for e in events if e["type"].startswith("pointer")]==
                    [("pointerdown","document-actions","trigger",False,"mouse",0),("pointerup","document-actions","trigger",False,"mouse",0)]
                    and current["ledger"]["outsideActions"]==prior["outsideActions"],"actual-false-pointer-no-open-or-action")
                trigger(page).evaluate("e=>e.click()")
            elif tag=="local-agent-open-refused":detail=page.evaluate("menuFixture.agentAttempt('setOpen')")
            elif tag=="untrusted-item-refused":item(page,"read-note").evaluate("e=>e.click()")
            elif tag=="local-agent-item-refused":detail=page.evaluate("menuFixture.agentAttempt('press')")
            elif tag=="invoker-revoked":page.evaluate("menuFixture.hideInvoker()")
            elif tag=="all-disabled-open":trigger(page,"unavailable-actions").click()
            else:raise RuntimeError("unknown-expectation:"+tag)
            expect(page,step,detail)
            if tag in ("pointer-reopen","all-disabled-open"):
                actual=rows[-1];pr=supplements[2]["rows"][0 if tag=="pointer-reopen" else 2]
                need=pr["expected"];a=actual["actual"];owner=pr["actor"]["target"]
                require(a["opened"]==need["opened"] and a["active"]==need["active"] and a["focus"]==need["focus"] and
                    any(e["type"]=="pointerdown" and e["owner"]==owner and e["target"]=="trigger" and e["trusted"] and
                        e.get("pointerType")=="mouse" and e.get("button")==0 for e in actual["newActorEvents"]),"actual-pointer-owner-opening")
                if tag=="pointer-reopen":require(actual["ledger"]["actions"]==need["actions"],"actual-pointer-first-enabled-action-free")
                if tag=="all-disabled-open":
                    require(all(r["disabled"] and r["tabindex"] is None for p in a["panels"] for r in p["rows"]),"actual-all-disabled-no-tab-stops")
                actual["pointerSupplementRow"]=pr["id"]
        ledger=rows[-1]["ledger"];require(ledger["actions"]==bank["expectedTotals"]["expectedNormalActionIds"] and ledger["outsideActions"]==1,"exact-final-host-ledger")
        page=new_page(forced=True);page.locator("#before-menu").focus();page.keyboard.press("Tab");page.keyboard.press("Enter");page.keyboard.press("ArrowDown")
        page.wait_for_function("document.querySelector('[data-solace-menu-id=rename-note][data-highlighted]')!==null")
        obs=observe(page);forced={"id":"forced-reduced","actual":obs,"ledger":page.evaluate("menuFixture.ledger()")};rows.append(forced);forced["ax"]=semantic(page,obs,True)
        active=obs["panels"][0]["rows"][2];disabled=obs["panels"][0]["rows"][1]
        require(obs["forced"] and obs["reduced"] and obs["opened"]==["document-actions"] and obs["active"]==["rename-note"] and obs["focus"]=="rename-note","actual-forced-reduced-active")
        require(active["css"]["transition"]=="0s" and active["css"]["animation"]=="0s" and obs["panels"][0]["panel"]["css"]["animation"]=="0s" and
                active["css"]["outlineWidth"]=="2px" and active["css"]["outlineStyle"]=="solid" and
                active["css"]["outline"]==obs["system"]["outline"],"actual-forced-outline-motion")
        path=out/"forced-reduced.png";page.screenshot(path=str(path))
        surface=rgb(obs["panels"][0]["panel"]["css"]["background"])
        forced["raster"]={name:raster(path,box,composite(fg,composite(bg,surface)),composite(bg,surface)) for name,box,fg,bg in (
            ("active-label",active["labelBox"],active["labelCss"]["color"],active["css"]["background"]),
            ("active-marker",active["markerBox"],active["markerCss"]["color"],active["css"]["background"]),
            ("disabled-cue",disabled["disabledBox"],disabled["disabledCss"]["color"],disabled["css"]["background"]),
            ("active-ring",active["rowBox"],active["css"]["outline"],active["css"]["background"]))}
        require(all(r["foregroundInk"]>=8 and r["backgroundInk"]>=8 and r["ratio"]>=3 for r in forced["raster"].values()),"actual-forced-raster-readability")
        page.keyboard.press("Escape");page.locator("#document-actions .solace-menu-content").wait_for(state="hidden")
        dismissed=observe(page);forced["dismissed"]=dismissed;forced["finalLedger"]=page.evaluate("menuFixture.ledger()")
        require(dismissed["focus"]=="document-actions" and dismissed["opened"]==[] and forced["finalLedger"]["actions"]==[],"forced-safe-escape")
        require(not errors and not console and all(u.startswith(origin+"/") for u in requests),"actual-local-routine-clean")
    finally:
        receipt.update(requestPaths=[u[len(origin):] if u.startswith(origin+"/") else "unexpected" for u in requests],
                       served=served,pageErrors=errors,console=console,screenshots={p.name:pin(file(p)) for p in sorted(out.glob("*.png"))})
        for c in contexts:c.close()
        server.shutdown();server.server_close();worker.join(timeout=5)

def main():
    p=ArgumentParser()
    for n in ("bun-executable","browser-executable","receipt-dir"):p.add_argument("--"+n,type=Path,required=True)
    a=p.parse_args();out=a.receipt_dir.resolve();require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-output");out.mkdir()
    receipt={"schema":"solace.ui009-private-command-menu-browser.v1","actualStatus":"Not run","browserExecuted":False,
             "scope":"Original local actual React/Chromium finite named local command menu, trusted selected host ID; source-only, no product/desktop/physical speech/touch claim.","steps":[]}
    rc=4
    try:
        require(__debug__,"optimized-python-refused");bun=a.bun_executable.resolve(strict=True);binary=a.browser_executable.resolve(strict=True)
        require(pin(file(bun))["sha256"]==BUN_SHA and pin(file(binary))["sha256"]==BROWSER_SHA and importlib.metadata.version("playwright")=="1.62.0","wrong-tool")
        raw=file(HERE/"independent-expectation-v1.json");require(pin(raw)["sha256"]==BANK_SHA,"independent-bank-drift");bank=json.loads(raw)
        extra=[("independent-default-prevented-key-supplement-v1.json","2ef7289b3069e0563063da082628b690f020354a76a0d3b6849b12feb601e755"),
               ("independent-ongoing-native-key-broker-negative-v1.json","adfdfa8a3000c1d9786f0526e8aec09e98264e3c87122e6e0232509a7f62a958"),
               ("independent-pointer-owner-opening-supplement-v1.json","b7e23ba752029b3c32cf125cd2fc0a1137620a2a603e136e25b737b9c1f9f59e")]
        supplements=[];supplement_pins={}
        for name,sha in extra:
            data=file(HERE/name);require(pin(data)["sha256"]==sha,"independent-supplement-drift");supplements.append(json.loads(data));supplement_pins[name]=pin(data)
        require(supplements[0]["originalBank"]==pin(raw) and supplements[1]["originalBank"]==pin(raw) and
                supplements[1]["priorPreventedSupplement"]==supplement_pins[extra[0][0]] and
                supplements[2]["basis"]["originalBank"]==pin(raw) and supplements[2]["basis"]["preventedBank"]==supplement_pins[extra[0][0]]
                and supplements[2]["basis"]["dispatchBank"]==supplement_pins[extra[1][0]],"independent-supplement-binding")
        src=source(bank);deps=dependencies(bank);receipt.update(source=src,dependencies=deps,bank=pin(raw),supplementBanks=supplement_pins,bun=pin(file(bun)),browser=pin(file(binary)))
        rc=1
        for cmd,name in (([bun,"--revision"],"bun-version"),([bun,"check","--no-script","-p","packages/ui/tests/menu-navigation/tsconfig.json"],"strict"),
            ([bun,"test","packages/ui/tests/menu-navigation.test.tsx"],"unit"),([bun,"build","packages/ui/tests/menu-navigation/fixture.tsx","--target=browser","--format=esm",
            '--define=process.env.NODE_ENV:"production"',"--outfile="+str(out/"fixture.js"),"--metafile="+str(out/"metafile.json")],"build")):
            step=run(cmd,out,name);receipt["steps"].append(step);require(step["exit"]==0,"actual-"+name+"-failed")
        require(file(out/"bun-version.stdout").decode().strip()=="1.5.0+9749a871a","wrong-bun-version")
        js=file(out/"fixture.js");meta=file(out/"metafile.json")
        receipt["artifact"]={"js":pin(js),"metafile":pin(meta),"graph":graph(json.loads(meta))}
        assets={"/fixture.html":(file(HERE/"fixture.html"),"text/html"),"/fixture.js":(js,"text/javascript"),
                "/theme.css":(file(UI/"src/theme.css"),"text/css"),"/menu.css":(file(UI/"src/menu.css"),"text/css")}
        from playwright.sync_api import sync_playwright
        with sync_playwright() as pw:
            browser=pw.chromium.launch(headless=True,executable_path=str(binary),chromium_sandbox=True,args=["--enable-automation"])
            try:
                argv=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version=="156.0.8078.159" and not any("--no-sandbox" in z or "--disable-setuid-sandbox" in z for z in argv),"actual-sandbox")
                receipt.update(browserExecuted=True,browserVersion=browser.version,sandboxActualArgsVerified=True)
                browser_run(browser,assets,bank,supplements,out,receipt)
            finally:browser.close()
        require(source(bank)==src and dependencies(bank)==deps,"source-dependency-drift")
        receipt.update(actualStatus="Pass",sourceUnchanged=True);rc=0
    except Exception as e:receipt.update(actualStatus="Not run" if rc==4 else "Fail",failureType=type(e).__name__,failure=str(e)[:500])
    (out/"receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"],receipt.get("failure","actual-source-only-menu"));return rc
if __name__=="__main__":raise SystemExit(main())
