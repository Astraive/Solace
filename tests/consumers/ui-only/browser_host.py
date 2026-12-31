"""Actual installed synthetic host and token-only browser observation."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
from pathlib import Path
from package_stage import pin, require

SNAPSHOT = """(roles) => {
  const ids = ['outside-before','outside-after','light-authored','dark-authored'];
  const props = (node,keys) => Object.fromEntries(keys.map(k=>[k,getComputedStyle(node)[k]]));
  const globals = ['marginTop','backgroundColor','color','fontFamily','fontSize','lineHeight'];
  const external = ['backgroundColor','color','borderTopColor','borderTopWidth','borderTopStyle',
    'borderTopLeftRadius','paddingTop','paddingLeft','fontFamily','fontWeight','fontSize','lineHeight','boxSizing'];
  const vars = n => Object.fromEntries(roles.map(r=>[r,getComputedStyle(n).getPropertyValue('--solace-'+r).trim()]));
  const root = id => {
    const host = document.getElementById(id);
    const scope = host.querySelector('[data-solace-theme]');
    const canvas = scope.querySelector('[data-local-canvas]');
    return {mode:scope.getAttribute('data-solace-theme'),variables:vars(scope),
      canvas:props(canvas,['backgroundColor','color'])};
  };
  const action = id => {
    const native = document.querySelector('#'+id+' button');
    return {tag:native.localName,disabled:native.disabled,ariaDisabled:native.getAttribute('aria-disabled'),
      text:native.querySelector('[data-solace-label]').textContent,
      style:props(native,['backgroundColor','color','borderTopColor','outlineColor','outlineStyle','outlineWidth','outlineOffset'])};
  };
  const authored = id => {const n=document.getElementById(id);return {...props(n,['color','backgroundColor']),text:n.textContent};};
  return {body:props(document.body,globals),external:Object.fromEntries(ids.slice(0,2).map(id=>[id,props(document.getElementById(id),external)])),
    authored:Object.fromEntries(ids.slice(2).map(id=>[id,authored(id)])),
    outsideVariables:[document.documentElement,document.body,...ids.slice(0,2).map(id=>document.getElementById(id))].map(vars),
    documentTheme:[document.documentElement,document.body].map(n=>n.getAttribute('data-solace-theme')),
    roots:{'light-root':root('light-root'),'dark-root':root('dark-root')},
    actions:Object.fromEntries(['light-action','dark-action','disabled-action'].map(id=>[id,action(id)])),
    ledger:[...window.localUi015.ledger]};
}"""
ACTIVE = """() => {const n=document.activeElement;const host=n.closest('[data-local-action-id]');return {
  id:host?host.id:n.id,tag:n.localName,disabled:n.disabled===true,
  label:n.getAttribute('aria-label')||n.querySelector('[data-solace-label]')?.textContent||n.textContent,
  outline:{color:getComputedStyle(n).outlineColor,style:getComputedStyle(n).outlineStyle,
           width:getComputedStyle(n).outlineWidth,offset:getComputedStyle(n).outlineOffset},
  ledger:[...window.localUi015.ledger]};}"""


def token_check(actual, expected):
    want = expected["tokenOnly"]
    require(actual == {"runtimeExports": sorted(want["runtimeExports"]),
                       "roles": want["roles"], "themes": want["themes"],
                       "frozen": True, "rejected": want["negative"]["result"], "retained": True},
            "actual-token-observation")


def check_unrelated(row, expectation):
    e = expectation["hostFixture"]["expectedComputedUnaffected"]
    require(row["body"] == e["body"], "host-global-reset")
    require(all(x == e["external"] for x in row["external"].values()), "host-external-style-reset")
    require(all(x == e["authored"] for x in row["authored"].values()), "authored-style-changed")
    require(row["documentTheme"] == [None,None]
            and all(not value for bag in row["outsideVariables"] for value in bag.values()),
            "theme-escaped-scope")
    require(all(row["actions"][n]["tag"] == "button" and
                row["actions"][n]["text"] == expectation["hostFixture"]["labels"][n]
                for n in row["actions"]), "native-button-semantics")
    require(row["actions"]["disabled-action"]["disabled"] is True
            and not row["actions"]["light-action"]["disabled"]
            and not row["actions"]["dark-action"]["disabled"], "native-disabled")


def check_themed(row, expectation, light):
    check_unrelated(row, expectation)
    themes = expectation["tokenOnly"]["themes"]
    bank = expectation["hostFixture"]["expectedThemed"]
    for root_id, mode, button_id in (("light-root",light,"light-action"),("dark-root","dark","dark-action")):
        root = row["roots"][root_id]
        want = bank[mode]
        require(root["mode"] == mode and root["variables"] == themes[mode]
                and root["canvas"] == {"backgroundColor":want["canvas"],"color":want["canvasColor"]},
                "actual-theme-canvas-and-token-scope")
        style = row["actions"][button_id]["style"]
        # Snapshot only while the pointer is away from the native buttons.
        require(all(style[k] == want[v] for k,v in (("backgroundColor","buttonBG"),
                     ("color","buttonColor"),("borderTopColor","buttonBorder"))), "actual-button-theme")
    d = row["actions"]["disabled-action"]["style"]
    require(d["color"] == bank["dark"]["disabledColor"] and
            d["backgroundColor"] == bank["dark"]["disabledBG"], "actual-disabled-theme")


def check_ax(page, context, expected):
    labels = expected["hostFixture"]["labels"]
    for name in labels.values():
        require(page.get_by_role("button",name=name,exact=True).count() == 1, "actual-button-role-name")
    nodes = context.new_cdp_session(page).send("Accessibility.getFullAXTree")["nodes"]
    actual = [{"name":n.get("name",{}).get("value"), "disabled":any(
        p.get("name")=="disabled" and p.get("value",{}).get("value") is True for p in n.get("properties",[]))}
        for n in nodes if not n.get("ignored") and n.get("role",{}).get("value") == "button"]
    require(sorted(x["name"] for x in actual) == sorted(labels.values())
            and [x["name"] for x in actual if x["disabled"]] == [labels["disabled-action"]],
            "actual-accessibility-tree-buttons")
    return {"actualCDPButtons":actual,"snapshot":page.locator("body").aria_snapshot()}


def run_browser(browser, assets, expectation, out):
    # All served bytes are explicit actual inputs: host bundle, token bundle,
    # original fixture HTML, and two exact *installed archive* stylesheet bytes.
    requests = []
    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path not in assets:
                self.send_response(404); self.end_headers(); return
            raw, content_type = assets[self.path]
            requests.append({"path":self.path,**pin(raw)})
            self.send_response(200)
            self.send_header("Content-Type",content_type)
            self.send_header("Content-Length",str(len(raw)))
            self.send_header("Cache-Control","no-store")
            self.end_headers()
            self.wfile.write(raw)
        def log_message(self,*args):
            pass
    server = ThreadingHTTPServer(("127.0.0.1",0), Handler)
    thread = threading.Thread(target=server.serve_forever,daemon=True)
    thread.start()
    origin = "http://127.0.0.1:"+str(server.server_port)
    context = browser.new_context(viewport={"width":820,"height":760},device_scale_factor=1,
                                  color_scheme="light",reduced_motion="reduce",service_workers="block")
    paths, errors, console = [],[],[]
    def configure(page):
        page.on("request",lambda e:paths.append(e.url))
        page.on("pageerror",lambda e:errors.append(str(e)[:300]))
        page.on("console",lambda e:console.append({"type":e.type,"text":e.text[:300]}))
        page.route("**/*",lambda route: route.continue_() if route.request.url in
                   {origin+path for path in assets} else route.abort())
    try:
        token_page=context.new_page();configure(token_page)
        token_page.goto(origin+"/token.html")
        token_page.wait_for_function("typeof globalThis.localTokenObservation === 'object'")
        token_actual=token_page.evaluate("globalThis.localTokenObservation")
        token_check(token_actual,expectation)
        token_page.close()
        page=context.new_page();configure(page)
        page.goto(origin+"/host.html")
        page.wait_for_function("document.querySelectorAll('#local-host button').length===3")
        roles=expectation["tokenOnly"]["roles"]
        stages=[]
        def snapshot(name):
            row=page.evaluate(SNAPSHOT,roles)
            stages.append({"name":name,"actual":row})
            return row
        baseline=snapshot("pre-css")
        check_unrelated(baseline,expectation)
        require(not baseline["ledger"] and all(not value for root in baseline["roots"].values()
                for value in root["variables"].values()),"implicit-css-before-opt-in")
        before_ax=check_ax(page,context,expectation)
        for style in ("/theme.css","/buttons.css"):
            page.add_style_tag(url=origin+style)
        page.mouse.move(810,750)
        styled=snapshot("opt-in-styles")
        check_themed(styled,expectation,"light")
        require(not styled["ledger"],"css-triggered-action")
        after_ax=check_ax(page,context,expectation)
        page.evaluate("""() => {
          window.localUi015Events=[];
          const types=['keydown','keyup','pointerdown','pointerup','click'];
          for(const type of types) document.addEventListener(type,e=>{
            const node=e.target.closest('button');
            if (node) window.localUi015Events.push({type:e.type,trusted:e.isTrusted,
              key:typeof e.key==='string'?e.key:null,id:node.closest('[data-local-action-id]')?.id||node.id});
          },true);
        }""")
        key_trace=next(x for x in expectation["trace"] if x["id"]=="keyboard")["actions"]
        steps=[]
        for action,expect_id,expect_ledger in key_trace:
            if action.startswith("Focus outside"):
                page.locator("#outside-before").focus()
            else:
                page.keyboard.press(action)
            actual=page.evaluate(ACTIVE)
            steps.append({"action":action,"actual":actual})
            require(actual["id"]==expect_id and actual["tag"]=="button" and not actual["disabled"]
                    and actual["ledger"]==expect_ledger,"actual-keyboard-trace:"+action)
            if expect_id in {"light-action","dark-action"}:
                want=expectation["hostFixture"]["expectedThemed"][expect_id.split("-")[0]]
                require(actual["outline"]=={"color":want["focusColor"],"style":want["focusStyle"],
                    "width":want["focusWidth"],"offset":want["focusOffset"]},"actual-keyboard-focus-style")
        focus_png=out/"keyboard-focus.png"
        page.screenshot(path=str(focus_png))
        page.locator("#light-action button").click()
        expected_ledger=next(x for x in expectation["trace"] if x["id"]=="pointer-and-disabled")["actions"][0]["expectedLedger"]
        actual=page.evaluate(ACTIVE);steps.append({"action":"pointer-light","actual":actual})
        require(actual["ledger"]==expected_ledger,"actual-pointer-action")
        disabled=page.locator("#disabled-action button").bounding_box()
        require(disabled is not None,"disabled-visible")
        page.mouse.click(disabled["x"]+disabled["width"]/2,disabled["y"]+disabled["height"]/2)
        actual=page.evaluate(ACTIVE);steps.append({"action":"pointer-disabled","actual":actual})
        require(actual["id"]!="disabled-action" and actual["ledger"]==expected_ledger,"disabled-action-executed")
        page.mouse.move(810,750)
        page.evaluate("window.localUi015.setLight('dark')")
        page.wait_for_function("document.querySelector('#light-root [data-solace-theme]').getAttribute('data-solace-theme')==='dark'")
        switched=snapshot("scope-switch");check_themed(switched,expectation,"dark")
        require(switched["ledger"]==expected_ledger,"theme-switch-action")
        switched_png=out/"scopes-dark.png";page.screenshot(path=str(switched_png))
        page.evaluate("window.localUi015.setLight('light')")
        page.wait_for_function("document.querySelector('#light-root [data-solace-theme]').getAttribute('data-solace-theme')==='light'")
        restored=snapshot("scope-restored");check_themed(restored,expectation,"light")
        require(restored["ledger"]==expected_ledger,"theme-restore-action")
        restored_png=out/"scopes-restored.png";page.screenshot(path=str(restored_png))
        final_ax=check_ax(page,context,expectation)
        event_rows=page.evaluate("window.localUi015Events")
        require(all(e["trusted"] for e in event_rows),"untrusted-input-event")
        click_ids=[e["id"] for e in event_rows if e["type"]=="click"]
        require(click_ids==expected_ledger,"actual-native-click-events")
        require(any(e["id"]=="disabled-action" and e["type"]=="pointerdown" for e in event_rows),
                "no-real-disabled-hit")
        require(not errors and not console and all(p in {origin+q for q in assets} for p in paths)
                and sorted(p["path"] for p in requests)==sorted(assets),"local-browser-clean")
        return {"tokenActual":token_actual,"hostStages":stages,"nativeActions":steps,"events":event_rows,
                "accessibility":[before_ax,after_ax,final_ax],"requestPaths":[p[len(origin):] for p in paths],
                "served":requests,"pageErrors":errors,"console":console,
                "screenshots":{p.name:pin(p.read_bytes()) for p in (focus_png,switched_png,restored_png)}}
    finally:
        context.close();server.shutdown();server.server_close();thread.join(timeout=5)
