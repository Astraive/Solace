"""Bounded real sandbox Chromium interaction against exact local emitted assets."""
import json
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from policy import BoundaryRefusal

INIT = """() => {
  const count = {};
  const calibration = {};
  const sentinel = new Error('fixture-watchpoint');
  function install(o,key,label,invoke){
    count[label]=0; const old=o[key];
    Object.defineProperty(o,key,{configurable:true,writable:true,value:function(){count[label]++;throw sentinel}});
    let caught=false;try{invoke(o[key])}catch(e){caught=e===sentinel}
    if(!caught||count[label]!==1)throw Error('watchpoint calibration:'+label);
    calibration[label]=1;count[label]=0;
  }
  install(window,'fetch','fetch',f=>f());
  install(window,'WebSocket','WebSocket',f=>new f());
  install(window,'EventSource','EventSource',f=>new f());
  install(window,'XMLHttpRequest','XMLHttpRequest',f=>new f());
  install(navigator,'sendBeacon','sendBeacon',f=>f());
  count.modelContextRead=0;
  Object.defineProperty(document,'modelContext',{configurable:true,get(){count.modelContextRead++;throw sentinel}});
  let caught=false;try{void document.modelContext}catch(e){caught=e===sentinel}
  if(!caught||count.modelContextRead!==1)throw Error('modelContext calibration');
  calibration.modelContextRead=1;count.modelContextRead=0;
  window.agent001Watches=()=>({count:{...count},calibration:{...calibration}});
}"""
OBSERVE = """() => {
  const scope=id=>document.querySelector('#'+id+' [data-solace-theme]');
  const theme=id=>scope(id)?.getAttribute('data-solace-theme')??null;
  const tokens=id=>Object.fromEntries(['canvas','text','surface'].map(k=>[k,getComputedStyle(scope(id)).getPropertyValue('--solace-'+k).trim()]));
  const hint=[...document.querySelectorAll('[role=tooltip]')].find(n=>{const r=n.getBoundingClientRect();return !!(r.width&&r.height&&getComputedStyle(n).visibility!=='hidden'&&n.getAttribute('aria-hidden')!=='true')});
  const focus=document.activeElement?.closest('[data-local-action]')?.id??document.activeElement?.id??'';
  return {localTheme:theme('local-light'),siblingTheme:theme('local-dark'),localTokens:tokens('local-light'),siblingTokens:tokens('local-dark'),
    ledger:window.agent001.ledger(),actors:window.agent001.actors(),
    focus,disabledDraft:document.querySelector('#disabled-draft button').disabled,
    tooltipOpen:!!hint,tooltipText:hint?.textContent?.trim()??null,
    authoredColor:getComputedStyle(document.getElementById('authored')).color,
    authoredText:document.getElementById('authored').textContent,
    authoredInline:document.getElementById('authored').style.color,
    watches:window.agent001Watches(),
    documentTheme:[document.documentElement,document.body].map(n=>n.getAttribute('data-solace-theme'))};
}"""


def require(ok, code):
    if not ok:raise BoundaryRefusal(code)


def normalized_hex(value):
    # The actual minified stylesheet can represent opaque RGB in either
    # CSS shorthand or full hexadecimal; retain the raw CSSOM spelling.
    if not isinstance(value,str) or not re.fullmatch(r"#[0-9a-fA-F]{3}(?:[0-9a-fA-F]{3})?",value):
        raise BoundaryRefusal("unexpected-css-hex")
    digits=value[1:].lower()
    if len(digits)==3:digits="".join(ch*2 for ch in digits)
    return "#"+digits

def observe_ax(page, context):
    session=context.new_cdp_session(page)
    try:
        nodes=session.send("Accessibility.getFullAXTree")["nodes"]
    finally:session.detach()
    buttons=[]
    for node in nodes:
        if node.get("ignored") or node.get("role",{}).get("value")!="button":continue
        buttons.append({"name":node.get("name",{}).get("value"),
                        "description":node.get("description",{}).get("value"),
                        "disabled":any(p.get("name")=="disabled" and p.get("value",{}).get("value") is True for p in node.get("properties",[]))})
    return {"buttons":buttons,"snapshot":page.locator("body").aria_snapshot()}


def run_browser(browser, assets, bank, output, pin):
    served=[]
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in assets:
                self.send_response(404);self.end_headers();return
            raw,mime=assets[self.path]
            served.append({"path":self.path,"mime":mime,**pin(raw)})
            self.send_response(200);self.send_header("Content-Type",mime)
            self.send_header("Content-Length",str(len(raw)));self.send_header("Cache-Control","no-store")
            self.end_headers();self.wfile.write(raw)
        def log_message(self,*args):pass
    server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
    thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
    origin=f"http://127.0.0.1:{server.server_port}"
    context=browser.new_context(viewport={"width":820,"height":620},device_scale_factor=1,color_scheme="light",reduced_motion="reduce",service_workers="block")
    page=context.new_page()
    requests=[];errors=[];console=[];blocked=[]
    page.on("request",lambda e:requests.append(e.url))
    page.on("pageerror",lambda e:errors.append(str(e)))
    page.on("console",lambda e:console.append({"type":e.type,"text":e.text}))
    allowed={origin+path for path in assets}
    def route(r):
        if r.request.url in allowed:r.continue_()
        else:blocked.append(r.request.url);r.abort()
    page.route("**/*",route)
    page.add_init_script("("+INIT+")()")
    expected={x["id"]:x["expected"] for x in bank["expectedStages"]}
    rows=[];last_actor_count=0
    def stage(id, transform=None):
        nonlocal last_actor_count
        raw=page.evaluate(OBSERVE);ax=observe_ax(page,context)
        events=raw["actors"][last_actor_count:];last_actor_count=len(raw["actors"])
        observed={k:raw[k] for k in ("localTheme","siblingTheme","ledger","focus","disabledDraft","tooltipOpen","tooltipText","authoredColor")}
        observed["namedButtons"]=[n["name"] for n in ax["buttons"]]
        actual=observed if transform is None else observed|transform(raw,ax,events)
        normalized={name:{k:normalized_hex(v) for k,v in raw[name].items()} for name in ("localTokens","siblingTokens")}
        rows.append({"id":id,"actual":actual,"actorEvents":events,"raw":{k:v for k,v in raw.items() if k!="actors"},"normalizedTokens":normalized,"accessibility":ax})
        (output/"browser-stages.json").write_text(json.dumps(rows,indent=2)+"\n")
        for k,want in expected[id].items():
            require(actual.get(k)==want,"stage:"+id+":"+k+":"+json.dumps(actual.get(k)))
        require(raw["authoredText"]==bank["fixture"]["authored"]["text"]
                and raw["authoredColor"]==bank["fixture"]["authored"]["computedColor"]
                and raw["documentTheme"]==[None,None],"unrelated-authored-or-theme")
        require(all(v==0 for v in raw["watches"]["count"].values()) and all(v==1 for v in raw["watches"]["calibration"].values()),"no-agent-watchpoints")
        themes=bank["fixture"]["theme"]["expectedTokens"]
        require(normalized["localTokens"]==themes[raw["localTheme"]] and normalized["siblingTokens"]==themes[raw["siblingTheme"]],"actual-theme-tokens")
        return raw
    def trusted(events, type_, target=None, key=None):
        return any(e["type"]==type_ and e["trusted"] and (target is None or e["target"]==target) and (key is None or e.get("key")==key) for e in events)
    def key_result(name,target,key=None):
        return lambda raw,ax,events:{"input":name,"trusted":trusted(events,"keydown",target,key or name)}
    def click_result(target):
        return lambda raw,ax,events:{"input":"pointer","trusted":trusted(events,"click",target),"target":target}
    def wait_hint(open_):
        page.wait_for_function("want=>{const hint=[...document.querySelectorAll('[role=tooltip]')].find(n=>{const r=n.getBoundingClientRect();return !!(r.width&&r.height&&getComputedStyle(n).visibility!=='hidden'&&n.getAttribute('aria-hidden')!=='true')});return !!hint===want}",arg=open_,timeout=2500)
    def point(locator):
        box=locator.bounding_box();require(box is not None,"pointer-target-box")
        return box["x"]+box["width"]/2,box["y"]+box["height"]/2
    try:
        page.goto(origin+"/host.html")
        page.wait_for_function("window.agent001 && document.querySelectorAll('#app button').length===3")
        draft=page.get_by_role("button",name="Local draft",exact=True)
        disabled=page.get_by_role("button",name="Disabled draft",exact=True)
        review=page.get_by_role("button",name="Review note",exact=True)
        outside=page.locator("#outside")
        page.mouse.move(*point(outside))
        stage("initial")
        page.screenshot(path=str(output/"initial.png"))
        page.keyboard.press("Tab")
        require(draft.evaluate("n=>n===document.activeElement"),"initial-native-tab")
        page.keyboard.press("Enter");stage("native-enter",key_result("Enter","local-draft"))
        page.keyboard.press("Space");stage("native-space",key_result("Space","local-draft"," "))
        page.keyboard.press("Tab");wait_hint(True)
        def focus_hint(raw,ax,events):
            node=next(n for n in ax["buttons"] if n["name"]=="Review note")
            return {"input":"Tab","trusted":trusted(events,"keydown","local-draft","Tab"),"disabledNotFocused":raw["focus"]!="disabled-draft",
                    "anchorName":node["name"],"anchorDescription":node["description"]}
        stage("skip-disabled-focus-hint",focus_hint)
        page.screenshot(path=str(output/"focus-hint.png"))
        page.keyboard.press("Escape");wait_hint(False)
        stage("escape-dismiss",lambda raw,ax,events:{"input":"Escape","trusted":trusted(events,"keydown","review-note","Escape"),"anchorName":next(n["name"] for n in ax["buttons"] if n["name"]=="Review note")})
        page.mouse.click(*point(review));page.mouse.move(*point(outside));wait_hint(False)
        stage("review-anchor-click",click_result("review-note"))
        page.mouse.click(*point(draft));stage("draft-pointer",click_result("local-draft"))
        x,y=point(disabled)
        target=page.evaluate("([x,y])=>document.elementFromPoint(x,y)?.closest('[data-local-action]')?.id",[x,y])
        require(target=="disabled-draft","disabled-coordinate-target")
        page.mouse.move(x,y);page.mouse.down();page.mouse.up()
        stage("disabled-pointer-refusal",lambda raw,ax,events:{"input":"pointer coordinates","trusted":trusted(events,"pointermove","disabled-draft") or trusted(events,"pointerdown","disabled-draft"),"target":target,"nativeDisabled":raw["disabledDraft"],"noDisabledActivation":"disabled" not in raw["ledger"]})
        before_focus=page.evaluate(OBSERVE)["focus"]
        page.mouse.move(*point(review));wait_hint(True)
        during=page.evaluate(OBSERVE)
        page.mouse.move(*point(outside));wait_hint(False)
        stage("hover-passive",lambda raw,ax,events:{"input":"pointer hover then outside","tooltipVisibleDuringHover":during["tooltipOpen"],"tooltipText":during["tooltipText"],"tooltipOpenAtEnd":raw["tooltipOpen"],"noFocusTheft":before_focus==during["focus"]==raw["focus"]})
        page.evaluate("window.agent001.setTheme('dark')")
        page.wait_for_function("document.querySelector('#local-light [data-solace-theme]').getAttribute('data-solace-theme')==='dark'")
        initial_names=rows[0]["actual"]["namedButtons"]
        stage("theme-switch",lambda raw,ax,events:{"sameControlNames":[n["name"] for n in ax["buttons"]]==initial_names})
        page.screenshot(path=str(output/"theme-dark.png"))
        require(not errors and not console and not blocked,"browser-errors-or-external-requests")
        require(set(requests)==allowed and sorted(r["path"] for r in served)==sorted(assets),"exact-local-resources")
        return {"stages":rows,"requestPaths":[u[len(origin):] for u in requests],"served":served,
                "pageErrors":errors,"console":console,"blockedExternal":blocked,
                "screenshots":{p.name:pin(p.read_bytes()) for p in output.glob("*.png")}}
    except Exception:
        (output/"browser-partial.json").write_text(json.dumps({"stages":rows,"requests":[r[len(origin):] if r.startswith(origin) else "external" for r in requests],"served":served,"errors":errors,"console":console,"blockedCount":len(blocked)},indent=2)+"\n")
        raise
    finally:
        context.close();server.shutdown();server.server_close();thread.join(timeout=5)
