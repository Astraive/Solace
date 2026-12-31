"""Actual ordinary ABI5 local framing research. Never builds or modifies the product."""
import argparse, base64, collections, datetime, hashlib, importlib.metadata, json, math, os, platform, re, runpy, subprocess, threading, time
from pathlib import Path
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE=Path(__file__).resolve().parent; ROOT=HERE.parents[3]
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
EARLIER="789dcd055db7268556c0ece4afa24a949567463e"; CURRENT="dbc37c71cefee81914a833a71863893e2d9a078a"
PAIR="3458ad4c3dfc39c6a33549c4e02046d3526fb13970abd792225e30a248e1071f"; MANIFEST="6d64e3e550d8c2ef4f537837e1ab9321b02d030f55a5aa5353cf5f27d4ce5408"
SCOPE="wasm007-explicit-exchange-v1"
INPUTS=["crates/solace-core","crates/solace-codec","crates/solace-wasm","Cargo.toml","Cargo.lock","bun.lock","package.json","rust-toolchain.toml","scripts/build-wasm-bootstrap.py","scripts/verify-wasm-bootstrap-artifacts.py","scripts/toolchain-pins-v1.json"]
class Stop(Exception):pass
def need(ok,why):
    if not ok:raise Stop(why)
def pin(b):return {"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest()}
def read(p):return p.read_bytes()
def dump(p,x):p.write_text(json.dumps(x,indent=2,sort_keys=True)+"\n")
def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,timeout=30).decode().strip()
def source():
    need(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    head=git("rev-parse","HEAD"); need(subprocess.run(["git","merge-base","--is-ancestor",CURRENT,head],cwd=ROOT).returncode==0,"accepted-ancestor")
    need(not git("diff","--raw","--no-renames",EARLIER,head,"--",*INPUTS),"ordinary-source-drift")
    paths=sorted(p.relative_to(ROOT).as_posix() for p in HERE.iterdir() if p.is_file()); need(all(not (ROOT/p).is_symlink() for p in paths),"procedure-link")
    return {"revision":head,"tree":git("rev-parse","HEAD^{tree}"),"earlierRevision":EARLIER,"earlierTree":git("rev-parse",EARLIER+"^{tree}"),"acceptedBase":CURRENT,"acceptedTree":git("rev-parse",CURRENT+"^{tree}"),"relevantProductDiffEmpty":True,"productInventory":{p:git("ls-tree",head,"--",p) for p in INPUTS},"procedurePins":{p:pin(read(ROOT/p)) for p in paths}}
def artifacts(root,approved,producer):
    v=runpy.run_path(str(ROOT/"scripts/verify-wasm-bootstrap-artifacts.py")); data=v["verify"](root,approved,v["plan_for_scope"](SCOPE)); a=json.loads(read(approved)); m=a["manifest"]; r=json.loads(read(producer));
    need(data["status"]=="Pass" and data["sourceRevision"]==EARLIER and data["manifestSha256"]==MANIFEST and data["buildPairId"]==PAIR,"ordinary-approved-identity")
    need(r["status"]=="Pass" and r["browserRuntimeStatus"]=="Not run" and r["sourceRevision"]==EARLIER and r["sourceTree"]==git("rev-parse",EARLIER+"^{tree}") and r["mode"]=="browser-artifact-build" and r["scope"]=="actual clean emitted WASM007 explicit snapshot/portable exchange artifacts; browser runtime Not run" and m["scope"]==SCOPE and pin(read(producer))["sha256"]=="73566faa2b3463314ebd69443f2291f159964d63e3730a0d9b339843a2334b8e" and pin(read(approved))["sha256"]=="33cb9a2e00b0bd37b2556498883df3346b62f3816d910dc063054d831052f48e" and r["manifestSha256"]==MANIFEST and r["buildPairId"]==PAIR,"earlier-producer-identity")
    for row in r["artifacts"]:
        if row["path"].startswith("dist/"):p=root/row["path"].removeprefix("dist/")
        else:p=producer.parent/row["path"]
        need(p.is_file() and not p.is_symlink() and pin(read(p))=={"bytes":row["sizeBytes"],"sha256":row["sha256"]},"producer-role-byte-identity")
    need(m["buildInputs"]["cargoLockSha256"]==pin(read(ROOT/"Cargo.lock"))["sha256"] and m["buildInputs"]["bunLockSha256"]==pin(read(ROOT/"bun.lock"))["sha256"],"source-lock-drift")
    return a,{"earlierActualProducer":pin(read(producer)),"approvedRecord":pin(read(approved)),"manifest":pin(read(root/"artifact-manifest.json")),"pair":PAIR,"scope":SCOPE,"buildInputs":m["buildInputs"],"artifactRoles":r["artifacts"],"verifier":data}
def host():
    cpu=next((l.split(":",1)[1].strip() for l in Path("/proc/cpuinfo").read_text().splitlines() if l.startswith("model name")), "unknown")
    mem=next((int(l.split()[1]) for l in Path("/proc/meminfo").read_text().splitlines() if l.startswith("MemTotal:")),0)
    return {"architecture":platform.machine(),"kernel":platform.release(),"logicalCpuCount":os.cpu_count(),"cpuModel":cpu,"memoryKiB":mem,"scope":"shared host, not isolated benchmark hardware, no cold/download or product speed claim"}
def utc():return datetime.datetime.now(datetime.timezone.utc).isoformat()
def rank(values, clock=True):
    need(values and all(type(x) in (int,float) and math.isfinite(x) and x>=0 for x in values),"metric-numeric")
    s=sorted(values);return {"count":len(s),"min":s[0],"p50":s[math.ceil(len(s)*.5)-1],"p95":s[math.ceil(len(s)*.95)-1],"max":s[-1],**({"equalClockIntervals":sum(x==0 for x in s)} if clock else {})}
def verify_attempt(row,case,arm):
    need(row["status"]=="Pass" and row["caseId"]==case["id"] and row["arm"]==arm,"attempt-id")
    for k,expected in (("initial","initial"),("initialSnapshot","initialSnapshot"),("model","final"),("snapshot","finalSnapshot")):
        need({x:row[k][x] for x in ("bytes","sha256")}=={x:case[expected][x] for x in ("bytes","sha256")},"actual-model-pin")
    need(row["cleanup"]=={"close":"closed","teardown":"closed","liveAfter":0},"actual-cleanup")
    previous=None
    for role in ("command","delta"):
        item=row[role]
        for key in ("raw","frame","restored"):
            raw=bytes.fromhex(item[key]["hex"]);need(pin(raw)=={x:item[key][x] for x in ("bytes","sha256")},"actual-frame-pin")
        need(item["raw"]==item["restored"] and {x:item["raw"][x] for x in ("bytes","sha256")}=={x:case[role][x] for x in ("bytes","sha256")},"actual-exact-raw")
        frame=bytes.fromhex(item["frame"]["hex"])
        if arm=="baseline":need(item["frame"]==item["raw"],"baseline-copy")
        else:need(frame[:4]==b"SCF1" and int.from_bytes(frame[4:6],"little")==1 and frame[6]==(1 if role=="command" else 2) and frame[7]==0 and int.from_bytes(frame[8:12],"little")==item["raw"]["bytes"] and int.from_bytes(frame[12:16],"little")==len(frame)-16,"candidate-header")
        for stage in ("pack","unpack"):
            w=item[stage]; start,end,elapsed=(w[x] for x in ("startMs","endMs","elapsedMs"));need(all(type(x) in (int,float) and math.isfinite(x) for x in (start,end,elapsed)) and 0<=start<=end and elapsed==end-start and (previous is None or previous<=start),"clock-window");previous=end
    return row

def equivalent(a,b):
    need(all(a[k]==b[k] for k in ("initial","initialSnapshot","kind","projection","patch","context","model","snapshot","continuity","cleanup")),"paired-semantic-drift")
    need(all(a[k]["raw"]==b[k]["raw"] and a[k]["restored"]==b[k]["restored"] for k in ("command","delta")),"paired-wire-drift")
def summary(rows,cases):
    result={}
    for case in cases:
        result[case["id"]]={}
        for arm in ("baseline","candidate"):
            chosen=[r["actual"] for r in rows if r["case"]==case["id"] and r["arm"]==arm and r["status"]=="Pass"]
            if not chosen:continue
            metrics={}
            for role in ("command","delta"):
                for stage in ("pack","unpack"):metrics[role+"-"+stage+"-ms"]=rank([a[role][stage]["elapsedMs"] for a in chosen])
                metrics[role+"-frame-bytes"]=rank([a[role]["frame"]["bytes"] for a in chosen],clock=False)
            metrics["total-conversion-ms"]=rank([sum(a[k][s]["elapsedMs"] for k in ("command","delta") for s in ("pack","unpack")) for a in chosen]);metrics["total-frame-bytes"]=rank([sum(a[k]["frame"]["bytes"] for k in ("command","delta")) for a in chosen],clock=False);result[case["id"]][arm]=metrics
    return result

def bounded_call(page,method,args):
    return page.evaluate("""async ({method,args})=>{let timer;try{return await Promise.race([window[method](...args),new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error('attempt-watchdog')),20000);})]);}finally{clearTimeout(timer);}}""",{"method":method,"args":args})
def finite_error(e):
    if isinstance(e,Stop):return str(e)
    m=re.search(r"Error: ([a-z][a-z0-9-]{0,100})(?:\n|$)",str(e));return m.group(1) if m else type(e).__name__

def main():
    ap=argparse.ArgumentParser();ap.add_argument("--mode",choices=("calibration","formal"),required=True);ap.add_argument("--artifact-root",type=Path,required=True);ap.add_argument("--approved-record",type=Path,required=True);ap.add_argument("--producer-receipt",type=Path,required=True);ap.add_argument("--browser-executable",type=Path,required=True);ap.add_argument("--receipt-dir",type=Path,required=True);ap.add_argument("--calibration-receipt",type=Path);a=ap.parse_args();out=a.receipt_dir.resolve();need(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-output");out.mkdir();receipt={"schema":"solace.wasm014-framing-research.v2","protocolRevision":2,"mode":a.mode,"actualStatus":"Not run","browserExecuted":False,"attempts":0,"admittedPairs":0};rows=[];server=None;stage="optimized-python";schedule=[];cases=[];src=art=root=None;origin=None;traffic=[];errors=[];console=[];requests=collections.Counter();begin=time.monotonic();rawfile=out/"attempts.jsonl";rawfile.touch()
    def record(r):
        rows.append(r)
        with rawfile.open("a",encoding="utf8") as f:f.write(json.dumps(r,separators=(",",":"),sort_keys=True)+"\n");f.flush()
    try:
        need(__debug__,"optimized-python-refused");stage="source-and-artifact"; src=source(); root=a.artifact_root.resolve(); approved,art=artifacts(root,a.approved_record.resolve(),a.producer_receipt.resolve()); browser=a.browser_executable.resolve();need(browser.is_file() and pin(read(browser))["sha256"]==BROWSER_SHA,"browser-identity");need(importlib.metadata.version("playwright")=="1.62.0","playwright-version")
        fn=runpy.run_path(str(HERE/"reference.py"));m,inputs=fn["generate"]();need(m==json.loads(read(HERE/"manifest-v1.json")),"frozen-fixture-oracle");cases=m["cases"];case_map={x["id"]:x for x in cases}; h=host();identity={"source":src,"artifact":art,"fixtureManifest":pin(read(HERE/"manifest-v1.json")),"browser":pin(read(browser)),"browserVersion":"156.0.8078.159","playwright":"1.62.0","host":h};identity["protocolRevision"]=2;identity["pageLifetime"]="one-fresh-sandboxed-context-and-page-per-matched-pair; controls separate";receipt["identity"]=identity
        if a.mode=="formal":
            need(a.calibration_receipt is not None,"missing-calibration");cal=json.loads(read(a.calibration_receipt));need(cal.get("protocolRevision")==2 and cal.get("sourceArtifactUnchanged") is True and cal.get("browserClosed") is True and len(cal.get("clockPreparations",[]))==4 and all(x["status"]=="closed" for x in cal.get("contextLifetimes",[])) and cal["mode"]=="calibration" and cal["actualStatus"]=="Pass" and cal["browserExecuted"] and cal["identity"]==identity and cal["admittedPairs"]==3 and cal["attempts"]==6 and cal["negativeControls"].get("status")=="Pass" and len(cal["negativeControls"]["rows"])==7 and len(cal["negativeControls"]["ordinary"])==2,"calibration-mismatch");need(cal["attemptsFile"]==pin(read(a.calibration_receipt.parent/"attempts.jsonl")),"calibration-raw-pin");cal_rows=[json.loads(x) for x in read(a.calibration_receipt.parent/"attempts.jsonl").splitlines()];need(len(cal_rows)==6 and len({r["attemptId"] for r in cal_rows})==6 and not cal["unattempted"],"calibration-completeness")
            for case in cases:
                selected=[r for r in cal_rows if r["case"]==case["id"]];need(len(selected)==2 and {r["arm"] for r in selected}=={"baseline","candidate"},"calibration-case-coverage")
                equivalent(*(verify_attempt(r["actual"],case,r["arm"]) for r in selected))
            need([r["reason"] for r in cal["negativeControls"]["rows"]]==["frame-magic","unsupported-version","wrong-role","frame-reserved","frame-extent","unpacked-extent","semantic-drift"],"calibration-refusal-controls");receipt["calibrationReceipt"]=pin(read(a.calibration_receipt));schedule=m["schedule"]["pairs"]
        else:
            seen=set()
            for p in m["schedule"]["pairs"]:
                if p["case"] in seen:continue
                seen.add(p["case"]);q={**p,"id":"calibration-"+p["id"],"sequence":len(schedule)+1};q["attemptIds"]=[q["id"]+"-"+x for x in q["order"]];schedule.append(q)
        receipt["schedule"]={"pairs":len(schedule),"attempts":2*len(schedule),"sha256":hashlib.sha256(json.dumps(schedule,separators=(",",":"),sort_keys=True).encode()).hexdigest()}
        served={"/":(b'<!doctype html><meta charset="utf-8"><script type="module" src="/browser-fixture.mjs"></script>',"text/html"),"/browser-fixture.mjs":(read(HERE/"browser-fixture.mjs"),"text/javascript"),"/scf1.mjs":(read(HERE/"scf1.mjs"),"text/javascript"),"/dist/artifact-manifest.json":(read(root/"artifact-manifest.json"),"application/json")}
        for role in approved["manifest"]["artifacts"]:
            p=root/role["path"];served["/dist/"+role["path"]]=(read(p),"application/wasm" if p.suffix==".wasm" else "text/javascript" if p.suffix in (".js",".mjs") else "text/plain")
        class Handler(BaseHTTPRequestHandler):
            def do_GET(self):
                if self.path not in served:self.send_error(404);return
                requests[self.path]+=1;data,mime=served[self.path];self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store");self.send_header("Cross-Origin-Opener-Policy","same-origin");self.send_header("Cross-Origin-Embedder-Policy","require-corp");self.send_header("Cross-Origin-Resource-Policy","same-origin");self.end_headers();self.wfile.write(data)
            def log_message(self,*_):pass
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start();origin=f"http://127.0.0.1:{server.server_port}";from playwright.sync_api import sync_playwright
        stage="browser-launch";receipt["clockPreparations"]=[];receipt["contextLifetimes"]=[];receipt["browserLaunched"]=False;receipt["browserClosed"]=False
        with sync_playwright() as pw:
            br=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,args=["--enable-automation"],timeout=60000)
            receipt["browserLaunched"]=True
            try:
                cmd=br.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"];need(br.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in cmd),"sandbox-verification");receipt.update(browserExecuted=True,sandboxActualArgsVerified=True,actualStatus="Inconclusive")
                local=lambda url:url==origin or url.startswith(origin+"/")
                fixture_input={"approved":approved,"manifest":m,"inputs":{k:base64.b64encode(v).decode() for k,v in inputs.items()}}
                @contextmanager
                def pair_session(label):
                    ctx=None;life={"id":label,"status":"Not run"};receipt["contextLifetimes"].append(life)
                    try:
                        ctx=br.new_context(viewport={"width":900,"height":650},device_scale_factor=1);life["status"]="open"
                        ctx.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort());page=ctx.new_page();page.on("request",lambda r:traffic.append(r.url));page.on("console",lambda m:console.append(m.type) if m.type in ("error","warning") else None);page.on("pageerror",lambda _:errors.append("pageerror"));page.goto(origin,wait_until="load");page.wait_for_function("()=>typeof window.prepare==='function'")
                        clk=bounded_call(page,"prepare",[fixture_input]);receipt["clockPreparations"].append({"id":label,**clk});need(clk["deflateSupported"] and clk["crossOriginIsolated"] and clk["nondecreasing"] and clk["minimumPositiveStepMs"] is not None and len(clk["samples"])==513,"native-compression-or-clock-unsupported")
                        yield page,clk
                    finally:
                        if ctx is not None:
                            try:ctx.close();life["status"]="closed"
                            except Exception:life["status"]="Inconclusive"
                if a.mode=="calibration":
                    stage="candidate-negative-controls"
                    with pair_session("negative-controls") as (page,clk):
                        receipt["negativeControls"]=bounded_call(page,"negativeControls",[]);need(receipt["negativeControls"].get("status")=="Pass",receipt["negativeControls"].get("failure","negative-controls-failed"))
                for pair in schedule:
                    stage="prepare-pair-"+pair["id"];need(time.monotonic()-begin<1800,"whole-run-watchdog");actual=[]
                    with pair_session(pair["id"]) as (page,clk):
                        for arm,attempt_id in zip(pair["order"],pair["attemptIds"],strict=True):
                            need(time.monotonic()-begin<1800,"whole-run-watchdog");stage="attempt-"+attempt_id;start=utc();wall=time.monotonic_ns();row={"sequence":pair["sequence"],"pairId":pair["id"],"attemptId":attempt_id,"case":pair["case"],"arm":arm,"order":pair["order"],"startUTC":start}
                            try:
                                observed=bounded_call(page,"attempt",[pair["case"],arm]);row["actual"]=observed
                                need(observed.get("status")=="Pass",observed.get("failure","attempt-failed"));value=verify_attempt(observed,case_map[pair["case"]],arm)
                                elapsed_wall=time.monotonic_ns()-wall;need(sum(value[k][st]["elapsedMs"] for k in ("command","delta") for st in ("pack","unpack"))<=elapsed_wall/1e6+4*clk["minimumPositiveStepMs"],"conversion-outside-wall")
                                row.update(status="Pass");actual.append(value)
                            except Exception as error:
                                row.update(status="Fail",failure=finite_error(error));record({**row,"finishUTC":utc(),"wallNs":time.monotonic_ns()-wall});raise Stop(row["failure"])
                            record({**row,"finishUTC":utc(),"wallNs":elapsed_wall})
                        try:equivalent(*actual)
                        except Stop:receipt["failedPair"]=pair["id"];raise
                    need(receipt["contextLifetimes"][-1]["status"]=="closed","pair-context-cleanup");receipt["admittedPairs"]+=1
                    if receipt["admittedPairs"]%10==0:print("actual admitted pairs",receipt["admittedPairs"],"of",len(schedule),flush=True)
            finally:
                try:br.close();receipt["browserClosed"]=True
                except Exception:receipt["browserClosed"]=False
        need(receipt["admittedPairs"]==len(schedule) and len(rows)==len(schedule)*2,"incomplete-pairs");receipt["actualStatus"]="Pass"
    except Exception as error:receipt.update(failureStage=stage,failure=finite_error(error),actualStatus="Inconclusive" if receipt["browserExecuted"] else "Not run")
    finally:
        if server is not None:server.shutdown();server.server_close();thread.join(timeout=5)
        if origin is not None:
            receipt.update(allRequestsLocal=all(url==origin or url.startswith(origin+"/") for url in traffic),requestCounts=dict(requests),consoleCount=len(console),pageErrorCount=len(errors));receipt["trafficPostflightStatus"]="Pass" if receipt["allRequestsLocal"] and not console and not errors and receipt.get("browserClosed") and all(x["status"]=="closed" for x in receipt.get("contextLifetimes",[])) else "Inconclusive"
        if src is not None and art is not None:
            try:receipt["sourceArtifactUnchanged"]=source()==src and artifacts(root,a.approved_record.resolve(),a.producer_receipt.resolve())[1]==art
            except Exception:receipt["sourceArtifactUnchanged"]=False
        if receipt["actualStatus"]=="Pass" and (receipt.get("trafficPostflightStatus")!="Pass" or receipt.get("sourceArtifactUnchanged") is not True):receipt.update(actualStatus="Inconclusive",failureStage="terminal-postflight",failure="terminal-postflight")
    seen={r["attemptId"] for r in rows};receipt["unattempted"]=[{"sequence":p["sequence"],"pairId":p["id"],"attemptId":i,"case":p["case"],"arm":arm,"status":"Not run"} for p in schedule for i,arm in zip(p["attemptIds"],p["order"]) if i not in seen];receipt["attempts"]=len(rows);receipt["attemptsFile"]=pin(read(rawfile));receipt["summary"]=summary(rows,cases) if receipt["actualStatus"]=="Pass" and a.mode=="formal" else None;dump(out/"receipt.json",receipt);print(receipt["actualStatus"],receipt["admittedPairs"],receipt["attempts"],receipt.get("failureStage",""),receipt.get("failure",""),flush=True);return 0 if receipt["actualStatus"]=="Pass" else 4 if not receipt["browserExecuted"] else 1

if __name__=="__main__":raise SystemExit(main())
