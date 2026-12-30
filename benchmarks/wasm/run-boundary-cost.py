"""Execute preregistered original synthetic matched native/browser attempts.

Formal runs require separate actual measurement/ordinary artifact equivalence.
No product or general target qualification; no silent replacement/resume.
"""
import argparse
from collections import defaultdict
from datetime import datetime, UTC
import hashlib
import json
import math
import os
from pathlib import Path
import platform
import re
import runpy
import shutil
import signal
import subprocess
import time
import tomllib

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
SIZES=(1000,10000,50000)
SCENARIOS=("cold-open","warm-open","edit","snapshot")
CHUNK=1_048_576
ATTEMPT_TIMEOUT=120
RUN_TIMEOUT=10_800
MEASUREMENT="wasm011-boundary-cost-fixture-v1"
ORDINARY="wasm007-explicit-exchange-v1"
PIN=HERE/"fixture-pins-v1.json"
SCHEDULE=HERE/"schedule-v1.json"
MAX_RECEIPT=1_048_576


def require(v, label):
    if not v: raise ValueError(label)


def unique(pairs):
    result={}
    for k,v in pairs:
        require(k not in result,"duplicate-json-key")
        result[k]=v
    return result


def parse(raw):
    return json.loads(raw,object_pairs_hook=unique,parse_constant=lambda _: (_ for _ in ()).throw(ValueError("nonfinite-json")))


def record(path):
    h=hashlib.sha256();n=0
    with Path(path).open("rb") as f:
        while (b:=f.read(1_048_576)):
            n+=len(b);h.update(b)
    return {"bytes":n,"sha256":h.hexdigest()}


def bytes_pin(raw):
    return {"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}


def exact_pin(value):
    return {k:value[k] for k in ("bytes","sha256")}


def dump(value):
    return json.dumps(value,sort_keys=True,separators=(",",":"),allow_nan=False)


def seal(path,value):
    with Path(path).open("x") as f:
        f.write(dump(value)+"\n");f.flush();os.fsync(f.fileno())


def load_schedule():
    plan=parse(SCHEDULE.read_bytes())
    expected=runpy.run_path(str(HERE/"schedule-v1.py"))["schedule"]()
    require(plan==expected and len(plan["pairs"])==360,"schedule-pin")
    ids=[a for p in plan["pairs"] for a in p["attemptIds"]]
    require(len(set(ids))==720,"schedule-attempts")
    return plan


def expected_calls(scenario,size,target):
    require(scenario in SCENARIOS and size in SIZES and target in ("native","browser","ordinary"),"scenario")
    pins=next(x for x in parse(PIN.read_bytes())["fixtures"] if x["size"]==size)
    if scenario=="edit":
        return [("dispatch",(2,2,4))]+([] if target=="native" else [("read-patch-bytes",()),("read-patch",())])
    if scenario=="snapshot":
        return ([("begin-snapshot",(2,5,6,7))]+[("read-chunk",(8,))]*len(pins["initialSnapshot"]["chunks"])+
                [("complete-transfer",(9,)),("adopt-snapshot",(2,10))])
    return (([] if target=="native" else [("wrapper-load",None)])+[("init",(1,)),("begin-import",(11,6))]+
            [("push-import-chunk",(12,))]*len(pins["initialPortable"]["chunks"])+[("preview-import",(13,)),("accept-import",(14,))])


def finite(x):
    return isinstance(x,(int,float)) and not isinstance(x,bool) and math.isfinite(x)


def validate_calls(rows,expected,ordinary=False):
    require(isinstance(rows,list) and len(rows)==len(expected) and rows,"stage-inventory")
    prior=0.0; totals={"outerMs":0.0,"ownerMs":0.0,"residualMs":0.0,"unprobedHostMs":0.0,
                       "resolutionLimitedIntervals":0,"resolutionLimitedOuterCalls":0,"stages":{}}
    for row,(name,tags) in zip(rows,expected,strict=True):
        require(row["stage"]==name,"stage-order")
        start,end=row["startMs"],row["endMs"]
        require(finite(start) and finite(end) and prior<=start<=end,"outer-clock")
        prior=end; outer=end-start;durations=[];probe=row["probe"]
        if ordinary or tags is None:
            require(probe is None,"unexpected-probe")
            owner=None;residual=None;unprobed=outer
        else:
            require(isinstance(probe,list) and len(probe)==3+3*len(tags) and all(finite(x) for x in probe),"probe-shape")
            require(probe[:3]==[1,0,len(tags)],"probe-status")
            p=start
            for i,tag in enumerate(tags):
                observed,a,b=probe[3+3*i:6+3*i]
                require(observed==tag and p<=a<=b<=end,"probe-order-containment")
                durations.append(b-a);p=b
            if tags:
                owner=sum(durations); residual=outer-owner
                require(finite(owner) and finite(residual) and residual>=0,"negative-residual")
                unprobed=0.0
            else:
                # Actual empty probe on host-only copies, not a claimed
                # zero-cost engine sample.
                owner=None;residual=None;unprobed=outer
        totals["outerMs"]+=outer
        totals["ownerMs"]+=owner if owner is not None else 0.0
        totals["residualMs"]+=residual if residual is not None else 0.0
        totals["unprobedHostMs"]+=unprobed
        totals["resolutionLimitedOuterCalls"]+=outer==0
        z=sum(v==0 for v in durations)
        totals["resolutionLimitedIntervals"]+=z
        s=totals["stages"].setdefault(name,{"calls":0,"outerMs":0.0,"ownerMs":None if owner is None else 0.0,
                     "residualMs":None if residual is None else 0.0,"resolutionLimitedIntervals":0,"resolutionLimitedOuterCalls":0})
        s["calls"]+=1;s["outerMs"]+=outer;s["resolutionLimitedIntervals"]+=z;s["resolutionLimitedOuterCalls"]+=outer==0
        if owner is not None:s["ownerMs"]+=owner;s["residualMs"]+=residual
    require(totals["outerMs"]>0 and (ordinary or totals["ownerMs"]>0),"unresolved-selected-timing")
    if ordinary:
        totals["ownerMs"]=None;totals["residualMs"]=None
    if not any(ordinary or tags is None or not tags for _,tags in expected):
        totals["unprobedHostMs"]=None
    return totals


def nearest_rank(values,p):
    require(values and 0<p<=1 and all(finite(x) for x in values),"summary-values")
    return sorted(values)[math.ceil(p*len(values))-1]


def source_identity():
    def git(*args):return subprocess.check_output(["git",*args],cwd=ROOT,text=True).strip()
    require(not git("status","--porcelain=v1","--untracked-files=all"),"dirty-source")
    return {"sourceRevision":git("rev-parse","HEAD"),"sourceTree":git("rev-parse","HEAD^{tree}"),
            "locks":{x:record(ROOT/x) for x in ("Cargo.lock","bun.lock","rust-toolchain.toml")},
            "fixtureManifest":record(PIN),"schedule":record(SCHEDULE)}


def host_identity():
    proc={}
    for k,path,pat in [("cpuModel","/proc/cpuinfo",r"model name\s*:\s*([^\n]+)"),
                       ("memory","/proc/meminfo",r"MemTotal:\s*([^\n]+)")]:
        try:
            v=re.search(pat,Path(path).read_text());proc[k]=v.group(1).strip() if v else None
        except OSError:proc[k]=None
    cg={}
    for k,p in (("cpuMax","/sys/fs/cgroup/cpu.max"),("memoryMax","/sys/fs/cgroup/memory.max")):
        try:cg[k]=Path(p).read_text().strip()
        except OSError:cg[k]=None
    return {"system":platform.system(),"release":platform.release(),"machine":platform.machine(),
            "logicalCpus":os.cpu_count(),"affinityCount":len(os.sched_getaffinity(0)),
            **proc,"cgroup":cg,"python":platform.python_version(),"sharedHost":True,
            "cachePolicy":"No OS cache flush; cold/warm process reset as preregistered; no HTTP cache claim."}


def external_new(path):
    path=path.resolve()
    require(not path.exists() and not path.is_relative_to(ROOT),"fresh-external-output")
    path.mkdir(parents=False)
    return path


def run_process(cmd,timeout,stdout_path,stderr_path,env=None):
    started_utc=datetime.now(UTC).isoformat()
    started=time.monotonic_ns();timed_out=False
    with stdout_path.open("xb") as stdout,stderr_path.open("xb") as stderr:
        p=subprocess.Popen([str(x) for x in cmd],cwd=ROOT,env=env,stdout=stdout,stderr=stderr,start_new_session=True)
        try:p.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out=True
            try:os.killpg(p.pid,signal.SIGTERM)
            except ProcessLookupError:pass
            try:p.wait(timeout=2)
            except subprocess.TimeoutExpired:
                try:os.killpg(p.pid,signal.SIGKILL)
                except ProcessLookupError:pass
                p.wait()
    elapsed=time.monotonic_ns()-started
    return {"exitCode":p.returncode,"timedOut":timed_out,"wallNs":elapsed,"startedUtc":started_utc,"finishedUtc":datetime.now(UTC).isoformat(),"stdout":record(stdout_path),"stderr":record(stderr_path)}


def lock_archives(cache):
    lock=tomllib.loads((ROOT/"Cargo.lock").read_text())
    rows=[]
    for x in lock["package"]:
        if "checksum" not in x:continue
        matches=list((cache/"registry/cache").glob("*/"+x["name"]+"-"+x["version"]+".crate"))
        require(len(matches)==1 and matches[0].is_file() and not matches[0].is_symlink(),"native-lock-archive")
        pin=record(matches[0]);require(pin["sha256"]==x["checksum"],"native-lock-checksum")
        rows.append({"name":x["name"],"version":x["version"],**pin})
    return rows


def native_executable_from_log(out):
    rows=[json.loads(line) for line in (out/"compiler.jsonl").read_text().splitlines()]
    files=[x for x in rows if x.get("reason")=="compiler-artifact" and x.get("target",{}).get("name")=="boundary_cost_native" and x.get("executable")]
    require(len(files)==1 and files[0]["profile"]["opt_level"]=="3","native-compiler-artifact")
    require(Path(files[0]["manifest_path"]).resolve()==ROOT/"crates/solace-wasm/Cargo.toml","native-manifest-path")
    executable=Path(files[0]["executable"]).resolve();require(executable.is_relative_to(out/"target"),"native-executable-path")
    return executable


def prepare_native(a):
    out=external_new(a.receipt_dir);identity=source_identity()
    cargo=a.toolchain_dir.resolve()/"cargo";rustc=a.toolchain_dir.resolve()/"rustc"
    source_cache=a.cargo_cache_dir.resolve();archives=lock_archives(source_cache)
    cache=out/"cargo-home";cache.mkdir()
    # Match accepted producer: copy archive cache and index only.
    # Fresh Cargo extracts from verified archives, never stale unpacked
    # source, ambient credentials or config.
    for name in ("cache","index"):
        src=source_cache/"registry"/name
        require(src.is_dir() and not src.is_symlink() and not any(x.is_symlink() for x in src.rglob("*")),"native-cache-source")
        shutil.copytree(src,cache/"registry"/name)
    require(lock_archives(cache)==archives,"native-cache-copy")
    env=os.environ.copy();env.update({"PATH":str(cargo.parent)+os.pathsep+"/usr/bin:/bin",
         "CARGO_HOME":str(cache),"CARGO_TARGET_DIR":str(out/"target"),"CARGO_NET_OFFLINE":"true"})
    require(not any(k in env for k in ("RUSTFLAGS","CARGO_ENCODED_RUSTFLAGS","RUSTC","RUSTC_WRAPPER","RUSTC_WORKSPACE_WRAPPER","CC","LD","CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER")),"ambient-compiler-overrides")
    cc=Path(shutil.which("cc",path=env["PATH"])).resolve();ld=Path(shutil.which("ld",path=env["PATH"])).resolve()
    tool_paths={"cargo":cargo,"rustc":rustc,"cc":cc,"ld":ld}
    tools={k:{"pin":record(v),"version":subprocess.check_output([v,"--version"],env=env,text=True).splitlines()[0]} for k,v in tool_paths.items()}
    accepted_tools=parse((ROOT/"scripts/toolchain-pins-v1.json").read_bytes())
    require(all(tools[k]["pin"]["sha256"]==accepted_tools["rust"]["binarySha256"][k] for k in ("cargo","rustc"))
            and tools["cc"]["pin"]["sha256"]==accepted_tools["browserHostCandidate"]["hostCcBinarySha256"],"native-tool-pin")
    env.update({"RUSTC":str(rustc),"RUSTDOC":str(cargo.parent/"rustdoc")})
    version=subprocess.check_output([rustc,"-vV"],env=env,text=True)
    require("release: 1.101.0" in version and "host: x86_64-unknown-linux-gnu" in version,"native-toolchain")
    command=[cargo,"build","--locked","--offline","--release","-p","solace-wasm","--features","boundary-cost-verification",
             "--example","boundary_cost_native","--jobs","2","--message-format=json"]
    facts=run_process(command,300,out/"compiler.jsonl",out/"compiler.log",env)
    require(facts["exitCode"]==0 and not facts["timedOut"],"native-compile")
    executable=native_executable_from_log(out)
    require(source_identity()==identity and lock_archives(cache)==archives
            and all(record(v)==tools[k]["pin"] for k,v in tool_paths.items()),"source-or-tool-changed")
    receipt={"schema":"solace.wasm011-native-build.v1","status":"Pass","runtimeStatus":"Not run","identity":identity,"rustc":version,
             "cargoVersion":subprocess.check_output([cargo,"--version"],env=env,text=True).strip(),
             "tools":tools,"lockedArchives":archives,"executable":str(executable.relative_to(out)),"executablePin":record(executable),
             "compilerJSON":record(out/"compiler.jsonl"),"compilerLog":record(out/"compiler.log"),"actualBuildProcess":facts}
    seal(out/"native-build-receipt.json",receipt)
    return 0


def verified_native(out,identity):
    out=out.resolve();r=parse((out/"native-build-receipt.json").read_bytes())
    exe=(out/r["executable"]).resolve()
    require(r["status"]=="Pass" and r["runtimeStatus"]=="Not run" and r["identity"]==identity
            and exe.is_relative_to(out/"target") and record(exe)==r["executablePin"],"native-build-identity")
    require(record(out/"compiler.jsonl")==r["compilerJSON"] and record(out/"compiler.log")==r["compilerLog"]
            and native_executable_from_log(out)==exe and lock_archives(out/"cargo-home")==r["lockedArchives"],"native-build-log")
    return exe,{"receipt":record(out/"native-build-receipt.json"),"executable":r["executablePin"]}


def verified_browser(out,identity,scope):
    root=out.resolve();r=parse((root/"browser-build-receipt.json").read_bytes())
    approved_file=root/"approved-build-candidate.json";a=parse(approved_file.read_bytes())
    m=root/"dist/artifact-manifest.json";manifest=parse(m.read_bytes())
    require(r["status"]=="Pass" and r["browserRuntimeStatus"]=="Not run"
            and r["sourceRevision"]==identity["sourceRevision"] and r["sourceTree"]==identity["sourceTree"]
            and a["manifest"]==manifest and manifest["scope"]==scope
            and r["manifestSha256"]==record(m)["sha256"] and r["expectedRecordSha256"]==record(approved_file)["sha256"]
            and r["buildPairId"]==manifest["buildPairId"],"browser-build-identity")
    for x in r["artifacts"]:
        p=(root/x["path"]).resolve()
        require(p.is_relative_to(root) and record(p)=={"bytes":x["sizeBytes"],"sha256":x["sha256"]},"browser-artifact-pin")
    for x in r["steps"]:
        require(x["exitCode"]==0 and record(root/x["log"])["sha256"]==x["logSha256"],"browser-build-log")
    return {"scope":scope,"manifestSha256":r["manifestSha256"],"buildPairId":r["buildPairId"],
            "approvedRecordSha256":r["expectedRecordSha256"],"producerReceipt":record(root/"browser-build-receipt.json"),
            "artifacts":r["artifacts"]}


def verify_fixture_dir(directory):
    generated,files=runpy.run_path(str(HERE/"reference-fixtures.py"))["manifest_and_inputs"]()
    manifest=parse(PIN.read_bytes())
    require(manifest==generated,"fixture-reference")
    require(len(files)==18 and set(p.name for p in directory.iterdir())==set(files),"fixture-inventory")
    for name,raw in files.items():
        require((directory/name).is_file() and not (directory/name).is_symlink() and record(directory/name)==bytes_pin(raw),"fixture-bytes")
    return {r["size"]:r for r in manifest["fixtures"]}


def expected_outputs(pin,scenario):
    if scenario=="edit":
        return {k:exact_pin(pin[v]) for k,v in [("snapshot","editedSnapshot"),("portable","editedPortable"),("response","response")]}
    return {k:exact_pin(pin[v]) for k,v in [("snapshot","initialSnapshot"),("portable","initialPortable")]}


def browser_clock(r):
    c=r["clockCalibration"];samples=c["samplesMs"]
    require(c["kind"]=="ok" and len(samples)==513 and all(finite(x) and x>=0 for x in samples),"browser-clock")
    d=[b-a for a,b in zip(samples,samples[1:])]
    positive=[x for x in d if x>0]
    require(positive and min(d)>=0 and c["equalEndpoints"]==d.count(0)
            and c["minPositiveStepMs"]==min(positive) and c["maxPositiveStepMs"]==max(positive),"browser-clock-calibration")


def run_attempt(a,where,attempt,target,scenario,size,pins,identity,artifacts,native_exe,deadline):
    work=where/"work"/attempt;work.mkdir()
    row={"attemptId":attempt,"target":target,"scenario":scenario,"size":size,"status":"Not run"}
    remaining=(deadline-time.monotonic_ns())/1_000_000_000
    if remaining<=0:
        row["reason"]="formal-watchdog"
        return row
    limit=min(ATTEMPT_TIMEOUT,remaining);fixture=pins[size];expected=expected_outputs(fixture,scenario)
    if target=="native":
        cmd=[native_exe,scenario,str(size),a.fixture_dir,work/"outputs",attempt]
    else:
        build=a.measurement_build_dir if target=="browser" else a.ordinary_build_dir
        cmd=["python3",ROOT/"tests/browser/wasm/run-boundary-cost-browser.py",
             "--artifact-root",build/"dist","--approved-record",build/"approved-build-candidate.json",
             "--browser-executable",a.browser_executable,"--fixture-dir",a.fixture_dir,
             "--fixture-manifest",PIN,"--profile","measurement" if target=="browser" else "ordinary",
             "--scenario",scenario,"--size",str(size),"--attempt-id",attempt,"--receipt-dir",work/"browser"]
    try:
        process=run_process(cmd,limit,work/"stdout.log",work/"stderr.log")
        row["process"]=process
        if process["timedOut"]:
            row.update(status="Inconclusive",reason="attempt-watchdog");return row
        receipt_path=work/"stdout.log" if target=="native" else work/"browser/attempt-receipt.json"
        if not receipt_path.is_file():
            row.update(status="Inconclusive",reason="absent-actual-receipt");return row
        require(receipt_path.stat().st_size<=MAX_RECEIPT,"receipt-limit")
        raw=receipt_path.read_bytes();receipt=parse(raw)
        row["rawReceipt"]=raw.decode("utf-8");row["receipt"]=bytes_pin(raw)
        if process["exitCode"]!=0 or receipt["actualStatus"]!="Pass":
            row.update(status="Inconclusive",reason="actual-attempt-not-pass");return row
        require(receipt["attemptId"]==attempt and receipt["scenario"]==scenario and receipt["size"]==size,"attempt-identity")
        expected_inputs=([fixture["command"]["bytes"]] if scenario=="edit" else
                         [x["bytes"] for x in fixture["initialPortable"]["chunks"]] if scenario in ("cold-open","warm-open") else [])
        expected_outputs_binary=([fixture["response"]["bytes"]] if scenario=="edit" else
                                 [x["bytes"] for x in fixture["initialSnapshot"]["chunks"]] if scenario=="snapshot" else [])
        if target=="native":
            require(receipt["target"]=="native" and receipt["actualLiveAfterTeardown"]==0 and receipt["actualOutputFilesVerified"] is True,"native-outcome")
            c=receipt["clock"]
            require(c["reads"]==512 and 0<=c["equalTicks"]<512 and finite(c["positiveMinMs"]) and c["positiveMinMs"]>0,"native-clock")
            files={"snapshot":"snapshot.bin","portable":"portable.json"}
            if scenario=="edit":files["response"]="response.bin"
            observed={k:record(work/"outputs"/v) for k,v in files.items()}
            require(set(p.name for p in (work/"outputs").iterdir())==set(files.values()),"native-output-inventory")
            require(receipt["selectedBinaryInputBodies"]==expected_inputs and receipt["selectedBinaryOutputBodies"]==expected_outputs_binary,"binary-transfer-scope")
            row["actualSelectedBinaryTraffic"]={"inputs":receipt["selectedBinaryInputBodies"],"outputs":receipt["selectedBinaryOutputBodies"]}
        else:
            ident=artifacts[target]
            require(receipt["sourceRevision"]==identity["sourceRevision"] and receipt["sourceTree"]==identity["sourceTree"]
                    and all(receipt[k]==ident[k] for k in ("manifestSha256","buildPairId","approvedRecordSha256"))
                    and receipt["profile"]==("measurement" if target=="browser" else "ordinary")
                    and receipt["fixtureManifestSha256"]==identity["fixtureManifest"]["sha256"]
                    and receipt["browserSha256"]==artifacts["browserExecutable"]["sha256"]
                    and receipt["browserExecuted"] is True and receipt["identityUnchanged"] is True
                    and receipt["sandboxActualArgsVerified"] is True and receipt["allRequestsLocal"] is True
                    and receipt["pageErrorCount"]==receipt["consoleCount"]==0,"browser-attempt-identity")
            browser_clock(receipt)
            observed={k:exact_pin(v) for k,v in receipt["outputs"].items()}
            selected=receipt["selectedSummary"]
            require(selected["binaryInputBodies"]==expected_inputs and selected["binaryOutputBodies"]==expected_outputs_binary,"binary-transfer-scope")
            row["actualSelectedBinaryTraffic"]={"inputs":selected["binaryInputBodies"],"outputs":selected["binaryOutputBodies"]}
        require(observed==expected,"output-oracle")
        row["actualOutputs"]=observed
        row["metrics"]=validate_calls(receipt["selectedCalls"],expected_calls(scenario,size,target),ordinary=target=="ordinary")
        require(row["metrics"]["outerMs"]*1_000_000<=process["wallNs"],"selected-exceeds-process")
        row["status"]="Pass"
    except (OSError,ValueError,KeyError,TypeError,OverflowError,UnicodeError):
        row.update(status="Inconclusive",reason="attempt-admission-refusal")
    return row


def append_row(stream,row):
    stream.write(dump(row)+"\n");stream.flush();os.fsync(stream.fileno())


def summary(rows,pairs):
    by_id={r["attemptId"]:r for r in rows};by_cell=defaultdict(list)
    for pair in pairs:
        rs=[by_id.get(i) for i in pair["attemptIds"]]
        if all(r is not None and r["status"]=="Pass" for r in rs):
            by_cell[(pair["size"],pair["scenario"])].append({r["target"]:r for r in rs})
    cells=[]
    for size in SIZES:
        for scenario in SCENARIOS:
            pairs=by_cell[(size,scenario)];entry={"size":size,"scenario":scenario,"validPairs":len(pairs),"status":"Pass" if len(pairs)==30 else "Incomplete"}
            if len(pairs)==30:
                entry["metrics"]={}
                for target in ("native","browser"):
                    metrics=[p[target]["metrics"] for p in pairs]
                    def stats(v):return {"count":len(v),"min":min(v),"p50":nearest_rank(v,.5),"p95":nearest_rank(v,.95),"max":max(v)}
                    s={k:stats([m[k] for m in metrics]) for k in ("outerMs","ownerMs","residualMs","unprobedHostMs") if metrics[0][k] is not None}
                    s["resolutionLimitedIntervals"]=sum(m["resolutionLimitedIntervals"] for m in metrics)
                    s["resolutionLimitedOuterCalls"]=sum(m["resolutionLimitedOuterCalls"] for m in metrics)
                    s["stages"]={}
                    for stage in metrics[0]["stages"]:
                        stage_values=[m["stages"][stage] for m in metrics]
                        s["stages"][stage]={k:stats([v[k] for v in stage_values]) for k in ("outerMs","ownerMs","residualMs") if stage_values[0][k] is not None}
                        s["stages"][stage]["resolutionLimitedIntervals"]=sum(v["resolutionLimitedIntervals"] for v in stage_values)
                        s["stages"][stage]["resolutionLimitedOuterCalls"]=sum(v["resolutionLimitedOuterCalls"] for v in stage_values)
                    entry["metrics"][target]=s
            cells.append(entry)
    return cells


def execute(a):
    identity=source_identity();host=host_identity()
    a.fixture_dir=a.fixture_dir.resolve();a.browser_executable=a.browser_executable.resolve()
    a.measurement_build_dir=a.measurement_build_dir.resolve();a.ordinary_build_dir=a.ordinary_build_dir.resolve()
    pins=verify_fixture_dir(a.fixture_dir);plan=load_schedule();exe,native=verified_native(a.native_build_dir,identity)
    builds={"native":native,"browser":verified_browser(a.measurement_build_dir,identity,MEASUREMENT),
            "ordinary":verified_browser(a.ordinary_build_dir,identity,ORDINARY),"browserExecutable":record(a.browser_executable)}
    require(builds["browser"]["buildPairId"]!=builds["ordinary"]["buildPairId"],"profile-pair-alias")
    if a.mode=="formal":
        require(a.equivalence_dir is not None,"equivalence-required")
        equivalence=parse((a.equivalence_dir/"result.json").read_bytes())
        require(equivalence["status"]=="Pass" and equivalence["mode"]=="equivalence" and equivalence["identity"]==identity
                and equivalence["artifacts"]==builds and equivalence["host"]==host
                and equivalence["raw"]==record(a.equivalence_dir/"attempts.jsonl"),"equivalence-gate")
        shared=[parse(x) for x in (a.equivalence_dir/"attempts.jsonl").read_bytes().splitlines()]
        require(len(shared)==36 and all(r["status"]=="Pass" for r in shared)
                and {(r["size"],r["scenario"],r["target"]) for r in shared}=={(n,s,t) for n in SIZES for s in SCENARIOS for t in ("native","browser","ordinary")},"equivalence-inventory")
        for r in shared:require(r["actualOutputs"]==expected_outputs(pins[r["size"]],r["scenario"]),"equivalence-output")
    where=external_new(a.receipt_dir);(where/"work").mkdir()
    seal(where/"identity.json",{"mode":a.mode,"identity":identity,"artifacts":builds,"host":host,"watchdogSeconds":ATTEMPT_TIMEOUT,"wholeRunSeconds":RUN_TIMEOUT})
    deadline=time.monotonic_ns()+RUN_TIMEOUT*1_000_000_000;rows=[]
    if a.mode=="equivalence":
        specs=[(f"equiv-rich-{n}-{s}-{t}",t,s,n,None,None,None) for n in SIZES for s in SCENARIOS for t in ("native","ordinary","browser")]
    else:
        specs=[(attempt,target,p["scenario"],p["size"],p["pairId"],p["sequence"],i) for p in plan["pairs"] for i,(target,attempt) in enumerate(zip(p["order"],p["attemptIds"],strict=True),1)]
    with (where/"attempts.jsonl").open("x") as stream:
        for attempt,target,scenario,size,pair_id,sequence,arm_order in specs:
            row=run_attempt(a,where,attempt,target,scenario,size,pins,identity,builds,exe,deadline)
            row["pairId"]=pair_id;row["pairSequence"]=sequence;row["armOrder"]=arm_order
            append_row(stream,row);rows.append(row)
            if row["status"]=="Pass":
                # Only generated synthetic data already checked against
                # exact actual outputs and durably recorded. Failed data
                # stays in its scoped private attempt directory.
                shutil.rmtree(where/"work"/attempt)
            print(f"{len(rows)}/{len(specs)} {attempt} {row['status']}",flush=True)
    try:
        unchanged=source_identity()==identity and verify_fixture_dir(a.fixture_dir)==pins and host_identity()==host
        unchanged=unchanged and verified_native(a.native_build_dir,identity)[1]==builds["native"]
        unchanged=unchanged and verified_browser(a.measurement_build_dir,identity,MEASUREMENT)==builds["browser"]
        unchanged=unchanged and verified_browser(a.ordinary_build_dir,identity,ORDINARY)==builds["ordinary"]
        unchanged=unchanged and record(a.browser_executable)==builds["browserExecutable"]
    except (ValueError,OSError,KeyError,TypeError):
        unchanged=False
    ok=unchanged and len(rows)==len(specs) and all(r["status"]=="Pass" for r in rows)
    result={"schema":"solace.wasm011-matched-boundary-run.v1","mode":a.mode,"status":"Pass" if ok else "Incomplete" if unchanged else "Inconclusive",
            "identity":identity,"artifacts":builds,"host":host,"identityUnchanged":unchanged,"raw":record(where/"attempts.jsonl"),
            "plannedAttempts":len(specs),"passed":sum(r["status"]=="Pass" for r in rows),
            "scope":"Exact original rich known-only measured owner calls; same-domain outer and inner residual, not pure JS/core or SLO."}
    if a.mode=="formal":
        result["cells"]=summary(rows,plan["pairs"]) if unchanged else [
            {"size":n,"scenario":s,"status":"Inconclusive","validPairs":None}
            for n in SIZES for s in SCENARIOS]
    seal(where/"result.json",result)
    return 0 if ok else 2


def main():
    require(__debug__,"optimized-python-refused")
    p=argparse.ArgumentParser(description=__doc__);subs=p.add_subparsers(dest="mode",required=True)
    n=subs.add_parser("prepare-native")
    for x in ("toolchain-dir","cargo-cache-dir","receipt-dir"):n.add_argument("--"+x,type=Path,required=True)
    for mode in ("equivalence","formal"):
        s=subs.add_parser(mode)
        for x in ("native-build-dir","measurement-build-dir","ordinary-build-dir","fixture-dir","browser-executable","receipt-dir"):
            s.add_argument("--"+x,type=Path,required=True)
        if mode=="formal":s.add_argument("--equivalence-dir",type=Path,required=True)
    a=p.parse_args()
    try:
        return prepare_native(a) if a.mode=="prepare-native" else execute(a)
    except (OSError,ValueError,KeyError,TypeError,subprocess.SubprocessError):
        # A mismatch before actual collection must be classified as
        # inconclusive, not as an empty passing benchmark.
        target=a.receipt_dir.resolve()
        if not target.exists() and not target.is_relative_to(ROOT):
            target.mkdir(parents=False)
            seal(target/"result.json",{"schema":"solace.wasm011-matched-boundary-run.v1",
                  "mode":a.mode,"status":"Inconclusive","reason":"preflight-refused",
                  "runtimeStatus":"Not run","plannedAttempts":720 if a.mode=="formal" else 36 if a.mode=="equivalence" else 0})
        return 4


if __name__=="__main__":
    raise SystemExit(main())
