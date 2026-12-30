#!/usr/bin/env python3
"""WASM-011 independent evidence-only admission, not a measurement runner.

Read terminal owning campaign records, retain original statuses and independently
classify identity, semantics, timing and schedule. This program never invokes
a product, benchmark, timing probe, compiler, fixture generator, or replacement
attempt. Actual artifact/file authenticity remains separately reviewed.
"""
from __future__ import annotations
import argparse
from collections import Counter, defaultdict
from datetime import datetime
import hashlib
import json
import math
from pathlib import Path
import re
import subprocess

SIZES=(1000,10000,50000)
SCENARIOS=("cold-open","warm-open","edit","snapshot")
TARGETS=("native","browser","ordinary")
MEASURED_REV="78a4fc94aa42f95435681f839745e092b0b2efc7"
MEASURED_TREE="86686305fcea113e210a00365961b4127121fe53"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
PROCEDURES=("scripts/build-wasm-bootstrap.py","scripts/build-wasm-boundary-cost.py",
 "scripts/verify-wasm-bootstrap-artifacts.py","scripts/verify-wasm-boundary-cost.py",
 "scripts/derive-wasm-boundary-cost-wrapper.py","crates/solace-wasm/browser/bootstrap.mjs",
 "crates/solace-wasm/browser/exchange.d.mts","tests/browser/wasm/boundary-cost-fixture-contract.json",
 "tests/browser/wasm/boundary-cost-intervals.mjs","tests/browser/wasm/boundary-cost-fixture.mjs",
 "tests/browser/wasm/run-boundary-cost-browser.py","tests/browser/wasm/test-boundary-cost-artifacts.py",
 "tests/browser/wasm/test-boundary-cost-runner.py","tests/browser/wasm/boundary-cost-intervals.test.ts",
 "tests/browser/wasm/boundary-cost.test.ts")
MAX_RAW=1_048_576
MAX_LINE=2_200_000
class Refusal(ValueError):
    def __init__(self,code,category="identity"):
        super().__init__(code);self.code=code;self.category=category

def check(ok,code,category="identity"):
    if not ok:raise Refusal(code,category)

def uniq(pairs):
    d={}
    for k,v in pairs:
        check(k not in d,"duplicate-json-key")
        d[k]=v
    return d

def strict(raw):
    return json.loads(raw,object_pairs_hook=uniq,parse_constant=lambda _: (_ for _ in ()).throw(Refusal("nonfinite-json")))

def pin(raw):
    return dict(bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest())

def filepin(path):
    h=hashlib.sha256();n=0
    with Path(path).open("rb") as f:
        while b:=f.read(1048576):h.update(b);n+=len(b)
    return dict(bytes=n,sha256=h.hexdigest())

def exact_pin(v):return {k:v[k] for k in ("bytes","sha256")}
def finite(x):return type(x) in (int,float) and math.isfinite(x)
def natural(x):return type(x) is int and x>=0

def compare_metrics(a,b,path="metric"):
    # Derived float summaries may differ by last binary rounding only;
    # raw containment/order, finite checks and nonnegative residual are
    # strict, never clamped. Counts/IDs/null/shape exact.
    if type(a) in (int,float) and type(b) in (int,float) and (type(a) is float or type(b) is float):
        check(finite(a) and finite(b) and math.isclose(a,b,rel_tol=1e-12,abs_tol=1e-9),path,"timing")
    elif isinstance(a,dict):
        check(isinstance(b,dict) and set(a)==set(b),path+"-keys","timing")
        for k,v in a.items():compare_metrics(v,b[k],path+"-"+k)
    elif isinstance(a,list):
        check(isinstance(b,list) and len(a)==len(b),path+"-len","timing")
        for x,y in zip(a,b,strict=True):compare_metrics(x,y,path)
    else:check(type(a) is type(b) and a==b,path,"timing")

def schedule_specs(mode,plan):
    pairs=plan["pairs"]
    check(len(pairs)==360 and plan["repetitionsPerCell"]==30 and plan["seed"]==20261228,"schedule-cardinality")
    check(tuple(plan["sizes"])==SIZES and tuple(plan["scenarios"])==SCENARIOS,"schedule-scope")
    cell=Counter();arms=Counter();pair_ids=set();attempt_ids=set();specs=[]
    for i,p in enumerate(pairs,1):
        n,s,index=p["size"],p["scenario"],p["pairIndex"]
        check(n in SIZES and s in SCENARIOS and 1<=index<=30,"schedule-cell")
        # Pair IDs in the frozen plan are two-digit indexed.
        check(p["pairId"]==f"rich-{n}-{s}-{index:02d}" and p["pairId"] not in pair_ids
              and p["sequence"]==i and tuple(p["order"]) in (("native","browser"),("browser","native")),"schedule-order")
        pair_ids.add(p["pairId"]);cell[(n,s)]+=1;arms[(n,s,p["order"][0])]+=1
        for j,(target,a) in enumerate(zip(p["order"],p["attemptIds"],strict=True),1):
            check(a==p["pairId"]+"-"+target and a not in attempt_ids,"schedule-attempt")
            attempt_ids.add(a)
            specs.append(dict(attemptId=a,target=target,scenario=s,size=n,pairId=p["pairId"],pairSequence=i,armOrder=j))
    check(set(cell.values())=={30} and len(cell)==12 and set(arms.values())=={15} and len(arms)==24 and len(attempt_ids)==720,"schedule-balance")
    # Independent reconstruction of the predeclared seeded ranking, not
    # invocation of the measured schedule generator.
    rank=lambda domain,pid:(hashlib.sha256(f"solace-wasm011-v1|20261228|{domain}|{pid}".encode("ascii")).hexdigest(),pid)
    check([p["pairId"] for p in pairs]==sorted(pair_ids,key=lambda pid:rank("sequence",pid)),"schedule-seeded-sequence")
    for n in SIZES:
        for s in SCENARIOS:
            ids=[f"rich-{n}-{s}-{i:02d}" for i in range(1,31)]
            native_first=set(sorted(ids,key=lambda pid:rank("order",pid))[:15])
            check(all((p["order"][0]=="native")==(p["pairId"] in native_first) for p in pairs if p["size"]==n and p["scenario"]==s),"schedule-seeded-arm-order")
    if mode=="formal":return specs
    check(mode=="equivalence","review-mode")
    return [dict(attemptId=f"equiv-rich-{n}-{s}-{t}",target=t,scenario=s,size=n,pairId=None,pairSequence=None,armOrder=None)
      for n in SIZES for s in SCENARIOS for t in ("native","ordinary","browser")]

def expected_calls(p,scenario,target):
    # Independently enumerated tags from frozen boundary_cost.rs protocol,
    # no call to the measured driver's expected_calls or validator.
    if scenario=="edit":
        return [("dispatch",(2,2,4))]+([] if target=="native" else [("read-patch-bytes",()),("read-patch",())])
    if scenario=="snapshot":
        return [("begin-snapshot",(2,5,6,7))]+[("read-chunk",(8,)) for _ in p["initialSnapshot"]["chunks"]]+[("complete-transfer",(9,)),("adopt-snapshot",(2,10))]
    return ([] if target=="native" else [("wrapper-load",None)])+[("init",(1,)),("begin-import",(11,6))]+[("push-import-chunk",(12,)) for _ in p["initialPortable"]["chunks"]]+[("preview-import",(13,)),("accept-import",(14,))]

def expected_outputs(p,s):
    out={"snapshot":exact_pin(p["editedSnapshot" if s=="edit" else "initialSnapshot"]),"portable":exact_pin(p["editedPortable" if s=="edit" else "initialPortable"])}
    if s=="edit":out["response"]=exact_pin(p["response"])
    return out

def expected_traffic(p,s):
    return {"inputs":[p["command"]["bytes"]] if s=="edit" else [x["bytes"] for x in p["initialPortable"]["chunks"]] if s.endswith("open") else [],
            "outputs":[p["response"]["bytes"]] if s=="edit" else [x["bytes"] for x in p["initialSnapshot"]["chunks"]] if s=="snapshot" else []}

def context(p,revision):
    return dict(stamp="1",documentId=p["documentId"],schemaId="solace.review-core",schemaVersion=1,
      validationProfile="core-validation-v1",segmentationProfile="uax29-17.0.0-default-egc",baseRevision=str(revision),revision=str(revision))

def clock(raw,target):
    if target=="native":
        c=raw["clock"]
        check(c["reads"]==512 and natural(c["equalTicks"]) and c["equalTicks"]<512 and finite(c["positiveMinMs"]) and c["positiveMinMs"]>0,"native-clock-unavailable","timing")
        return {"empiricalPositiveStepMs":c["positiveMinMs"],"equalCalibrationTicks":c["equalTicks"],"scope":"actual native observed summary, not individual readings"}
    c=raw["clockCalibration"]
    check(c==raw["observation"]["clock"] and c["kind"]=="ok","browser-clock-unavailable","timing")
    samples=c["samplesMs"]
    check(len(samples)==513 and all(finite(x) and x>=0 for x in samples),"browser-clock-readings","timing")
    delta=[b-a for a,b in zip(samples,samples[1:])];pos=[x for x in delta if x>0]
    check(bool(pos) and min(delta)>=0 and c["equalEndpoints"]==delta.count(0) and c["minPositiveStepMs"]==min(pos) and c["maxPositiveStepMs"]==max(pos),"browser-clock-resolution","timing")
    return {"empiricalPositiveStepMs":min(pos),"equalCalibrationTicks":delta.count(0),"scope":"actual browser same-clock 513 readings"}

def timing(raw,p,s,target,wall_ns):
    calls=raw["selectedCalls"];expected=expected_calls(p,s,target)
    check(len(calls)==len(expected) and bool(calls),"missing-or-extra-selected-call","timing")
    if target!="native":
        all_rows=raw["observation"]["intervals"]
        observed=[x for x in all_rows if x["phase"]=="selected"]
        check(len(observed)==len(calls) and bool(observed),"selected-phase-inventory","timing")
        previous=0.0
        for item in all_rows:
            lo,hi=item["startMs"],item["endMs"]
            check(item["phase"] in ("setup","warm-up","selected","correctness","cleanup") and finite(lo) and finite(hi) and previous<=lo<=hi,"actual-phase-clock-or-label","timing")
            previous=hi
        before=all_rows[:all_rows.index(observed[0])]
        check(not any(x["operation"] in ("begin-snapshot","begin-export","adopt-snapshot") for x in before),"capture-before-selected","timing")
        init_calls=["wrapper-load","init","begin-import"]+["push-import-chunk"]*len(p["initialPortable"]["chunks"])+["preview-import","accept-import"]
        warm=[x["operation"] for x in before if x["phase"]=="warm-up"]
        setup=[x["operation"] for x in before if x["phase"]=="setup"]
        check(warm==(init_calls+["close","live-count","teardown","live-count-closed"] if s=="warm-open" else []),"warmup-operation-scope","timing")
        check(setup==(init_calls if s in ("edit","snapshot") else []),"setup-operation-scope","timing")
        for c,e in zip(calls,observed,strict=True):
            check(c["evidence"]==e and c["stage"]==e["operation"] and c["startMs"]==e["startMs"] and c["endMs"]==e["endMs"] and c["probe"]==e["raw"],"selected-phase-binding","timing")
    stages={};outer_total=owner_total=resid_total=host_total=0.0;zero_outer=zero_inner=0;last=0.0
    for row,(name,tags) in zip(calls,expected,strict=True):
        a,b=row["startMs"],row["endMs"]
        check(row["stage"]==name and finite(a) and finite(b) and 0<=last<=a<=b,"selected-call-order","timing")
        last=b;dur=b-a;raw_probe=row["probe"];inner_durations=[]
        if target=="ordinary" or tags is None:
            check(raw_probe is None,"unexpected-uninstrumented-probe","timing")
            inner=resid=None;host=dur
        else:
            check(isinstance(raw_probe,list),"required-probe-unavailable","timing")
            check(len(raw_probe)==3+3*len(tags) and all(finite(v) for v in raw_probe),"probe-shape","timing")
            check(raw_probe[:3]==[1,0,len(tags)],"probe-status","timing")
            previous=a
            for i,tag in enumerate(tags):
                t,lo,hi=raw_probe[3+i*3:6+i*3]
                check(t==tag and previous<=lo<=hi<=b,"probe-order-containment","timing")
                inner_durations.append(hi-lo);previous=hi
            if tags:
                inner=sum(inner_durations);resid=dur-inner
                check(finite(inner) and finite(resid) and resid>=0,"negative-or-invalid-residual","timing")
                host=0.0
            else:
                # Actual empty probe for the specifically named JS host call;
                # absence of owner/residual value is not a zero-cost effect.
                inner=resid=None;host=dur
        outer_total+=dur;host_total+=host;zero_outer+=dur==0;z=inner_durations.count(0);zero_inner+=z
        if inner is not None:owner_total+=inner;resid_total+=resid
        stage=stages.setdefault(name,{"calls":0,"outerMs":0.0,"ownerMs":None if inner is None else 0.0,
            "residualMs":None if resid is None else 0.0,"resolutionLimitedIntervals":0,"resolutionLimitedOuterCalls":0})
        stage["calls"]+=1;stage["outerMs"]+=dur;stage["resolutionLimitedIntervals"]+=z;stage["resolutionLimitedOuterCalls"]+=dur==0
        if inner is not None:stage["ownerMs"]+=inner;stage["residualMs"]+=resid
        if target!="native":
            evidence=row["evidence"]
            compare_metrics(evidence["outerMs"],dur,"browser-outer")
            compare_metrics(evidence["innerMs"],inner,"browser-inner")
            compare_metrics(evidence["residualMs"],resid,"browser-residual")
            kind="host-only-unprobed" if tags is None else "ordinary-uninstrumented" if target=="ordinary" else "host-only" if not tags else "measured"
            check(evidence["kind"]==kind and evidence["expectedTags"]==list(tags or ()) and
                  evidence["resolutionLimited"] is (dur==0 or z>0),"browser-resolution-fact","timing")
            derived=[] if target=="ordinary" or tags is None else [
                {"tag":int(raw_probe[i]),"startMs":raw_probe[i+1],"endMs":raw_probe[i+2],"durationMs":raw_probe[i+2]-raw_probe[i+1]} for i in range(3,len(raw_probe),3)]
            compare_metrics(evidence["intervals"],derived,"browser-probe-intervals")
    check(outer_total>0 and (target=="ordinary" or owner_total>0),"unresolved-selected-aggregate","timing")
    check(natural(wall_ns) and outer_total*1_000_000<=wall_ns,"selected-exceeds-process","timing")
    metrics={"outerMs":outer_total,"ownerMs":None if target=="ordinary" else owner_total,
        "residualMs":None if target=="ordinary" else resid_total,
        "unprobedHostMs":host_total if any(target=="ordinary" or tags is None or not tags for _,tags in expected) else None,
        "resolutionLimitedIntervals":zero_inner,"resolutionLimitedOuterCalls":zero_outer,"stages":stages}
    return metrics

def browser_identity(raw,row,p,ctx):
    ident=ctx["identity"];art=ctx["artifacts"][row["target"]]
    check(raw["schema"]=="solace.wasm011-boundary-cost-browser-attempt.v1","browser-schema")
    for k in ("sourceRevision","sourceTree"):check(raw[k]==ident[k],"browser-"+k)
    for k,name in (("cargoLockSha256","Cargo.lock"),("bunLockSha256","bun.lock"),("rustToolchainConfigSha256","rust-toolchain.toml")):
        check(raw[k]==ident["locks"][name]["sha256"],"browser-lock")
    for k in ("manifestSha256","buildPairId","approvedRecordSha256","scope"):check(raw[k]==art[k],"browser-artifact-"+k)
    served=[{k:x[k] for k in ("kind","sizeBytes","sha256")} for x in art["artifacts"] if x["kind"] not in ("artifact-manifest","raw-rust-wasm")]
    check(len(served)==6 and raw["artifacts"]==served,"browser-served-roles")
    measured=row["target"]=="browser"
    check(raw["profile"]==("measurement" if measured else "ordinary") and raw["measurementDeclarations"] is measured
          and ("boundary-cost-verification" in raw["cargoFlags"])==measured,"browser-profile")
    check(raw["fixtureManifestSha256"]==ident["fixtureManifest"]["sha256"] and raw["fixtureId"]==p["fixtureId"]
          and raw["fixtureRevision"]==p["fixtureRevision"],"browser-fixture")
    check(raw["inputPins"]=={"portable":exact_pin(p["initialPortable"]),"command":exact_pin(p["command"])},"browser-input-pins")
    check(raw["procedurePins"]==ctx["procedurePins"],"browser-procedure-pins")
    check(raw["browserSha256"]==BROWSER_SHA==ctx["artifacts"]["browserExecutable"]["sha256"] and raw["browserVersion"]=="156.0.8078.159"
          and raw["playwrightVersion"]=="1.62.0","browser-executable")
    check(raw["browserExecuted"] is True and raw["identityUnchanged"] is True and raw["sandboxActualArgsVerified"] is True
          and raw["allRequestsLocal"] is True and raw["pageErrorCount"]==raw["consoleCount"]==0,"browser-runtime-identity")

def browser_semantics(raw,p,s,ctx,target):
    o=raw["observation"];v=o["observations"];rev=1 if s=="edit" else 0
    check(o["status"]=="Pass" and o["scenario"]==s and o["size"]==p["size"] and o["attemptId"]==raw["attemptId"],"actual-observation","semantic")
    check(v["crossOriginIsolated"] is True and v["liveAfterTeardown"]==0 and v["inputs"]==raw["inputPins"],"actual-cleanup-or-input","semantic")
    initial=context(p,0);final=context(p,rev)
    def opening(x):
        check(x["upload"]==p["initialPortable"]["chunks"] and x["context"]==initial and x["liveBeforeAccept"]==0 and x["liveAfterAccept"]==1,"actual-open-admission","semantic")
        preview=x["preview"];expected={**p["preview"],"identity":{"format":"solace.document","formatVersion":1,"encoding":"utf8-json","schemaId":"solace.review-core","schemaVersion":1,"validationProfile":"core-validation-v1","segmentationProfile":"uax29-17.0.0-default-egc","requiredFeatures":0,"optionalFeatures":0}}
        check(preview==expected,"actual-preview","semantic")
    opening(v["open"])
    check(("warmup" in v)==(s=="warm-open"),"warmup-scope","semantic")
    if s=="warm-open":opening(v["warmup"])
    check(o["cache"]=={"freshBrowserProcess":True,"freshSelectedModule":True,"explicitNoStore":True,"warmupDisposableOpening":s=="warm-open","cacheHitClaim":False},"actual-reset-scope","semantic")
    for key,expected in (("snapshot",p["editedSnapshot" if rev else "initialSnapshot"]),("export",p["editedPortable" if rev else "initialPortable"])):
        seen=v[key]
        check(exact_pin(seen)==exact_pin(expected) and seen["chunks"]==expected["chunks"] and seen["context"]==final
              and seen["adoption"]==(final if key=="snapshot" else None),"actual-"+key,"semantic")
    check(v["finalContext"]==final,"actual-final-context","semantic")
    if s=="edit":
        patch=v["patch"];edit=p["edit"];point=edit["selection"]
        check(patch["raw"]==p["response"] and pin(bytes.fromhex(patch["raw"]["hex"]))==exact_pin(p["response"]),"actual-compact-bytes","semantic")
        check(patch["selection"]=={"kind":"mapped-caret","endpoint":{"blockId":edit["blockId"],**point}}
              and patch["records"]==[{"kind":"TextSplice","id":edit["blockId"],"startByte":edit["sourceByteOffset"],
                 "endByte":edit["sourceByteOffset"],"insertedText":"!","markAdjustments":[]}]
              and patch["affectedIds"]==[edit["blockId"]] and patch["rootListChanged"] is False,"actual-edit-facts","semantic")
    else:check("patch" not in v,"unexpected-edit","semantic")
    # Reported request/resource facts, not a cache-hit or latency inference.
    requests=raw["actualRequestCounts"]
    count=2 if s=="warm-open" else 1
    want={"/":1,"/fixture.mjs":1,"/intervals.mjs":1,"/inputs/portable":1,"/inputs/command":1,
          "/dist/solace-bootstrap.mjs":count,"/dist/artifact-manifest.json":count,"/dist/generated/solace_wasm_bg.wasm":count,"/dist/generated/solace_wasm.js":count}
    check(requests==want,"actual-local-request-inventory","semantic")
    resources=v["resources"];counts=Counter(e["path"] for e in resources["entries"])
    check(dict(counts)=={k:v for k,v in want.items() if k!="/"} and resources["counts"]==dict(counts),"actual-resource-inventory","semantic")
    # Exact body-size facts, never equate transferSize with payload or claim
    # a browser/HTTP cache hit. The navigation itself has no resource entry.
    sizes={x["path"]:x["bytes"] for x in ctx["procedurePins"]}
    role_sizes={x["kind"]:x["sizeBytes"] for x in ctx["artifacts"][target]["artifacts"]}
    bodies={"/fixture.mjs":sizes["tests/browser/wasm/boundary-cost-fixture.mjs"],
            "/intervals.mjs":sizes["tests/browser/wasm/boundary-cost-intervals.mjs"],
            "/inputs/portable":p["initialPortable"]["bytes"],"/inputs/command":p["command"]["bytes"],
            "/dist/solace-bootstrap.mjs":role_sizes["js-wrapper"],"/dist/artifact-manifest.json":role_sizes["artifact-manifest"],
            "/dist/generated/solace_wasm_bg.wasm":role_sizes["wasm-module"],"/dist/generated/solace_wasm.js":role_sizes["generated-glue"]}
    for item in resources["entries"]:
        check(item["responseStatus"]==200 and all(natural(item[k]) for k in ("transferSize","encodedBodySize","decodedBodySize"))
              and item["encodedBodySize"]==item["decodedBodySize"]==bodies[item["path"]]
              and finite(item["durationMs"]) and item["durationMs"]>=0,"actual-resource-fact","semantic")

def source_context(root,identity):
    git=lambda *a:subprocess.check_output(["git","-C",str(root),*a],text=True).strip()
    check(git("rev-parse","HEAD^{tree}")==identity["identity"]["sourceTree"]==MEASURED_TREE,"measured-tree")
    check(identity["identity"]["sourceRevision"]==MEASURED_REV and not git("status","--porcelain=v1","--untracked-files=all"),"measured-source-scope")
    ident=identity["identity"]
    for name in ("Cargo.lock","bun.lock","rust-toolchain.toml"):check(filepin(root/name)==ident["locks"][name],"source-lock")
    check(filepin(root/"benchmarks/wasm/fixture-pins-v1.json")==ident["fixtureManifest"] and filepin(root/"benchmarks/wasm/schedule-v1.json")==ident["schedule"],"frozen-pins")
    return {"identity":ident,"artifacts":identity["artifacts"],"procedurePins":[{"path":p,**filepin(root/p)} for p in PROCEDURES],
         "pins":{x["size"]:x for x in strict((root/"benchmarks/wasm/fixture-pins-v1.json").read_bytes())["fixtures"]},
         "plan":strict((root/"benchmarks/wasm/schedule-v1.json").read_bytes())}

def actual_disposition(row,spec,ctx):
    outcome={"attemptId":spec["attemptId"],"target":spec["target"],"ownerRowStatus":row.get("status"),"producerReportedStatus":None,
      "attemptStatus":"Not run","semanticStatus":"Not run","comparisonStatus":"Inconclusive"}
    stage="identity"
    def hold(reason):outcome["reason"]=reason;return outcome
    try:
        check(all(row.get(k)==v for k,v in spec.items()),"attempt-schedule")
        process=row.get("process")
        if process is None:return hold("formal-watchdog" if row.get("reason")=="formal-watchdog" else "unattempted-schedule-slot")
        outcome["attemptStatus"]="Fail"
        if process.get("timedOut") is True:return hold("attempt-watchdog")
        if "rawReceipt" not in row:return hold("absent-actual-receipt")
        text=row["rawReceipt"];check(isinstance(text,str),"receipt-text")
        b=text.encode("utf-8");check(len(b)<=MAX_RAW and row["receipt"]==pin(b),"actual-raw-receipt-pin")
        raw=strict(b);outcome["producerReportedStatus"]=raw.get("actualStatus")
        if raw.get("actualStatus")!="Pass":
            # Preserve finite actual failure reason; unsupported/absent
            # timing/identity means semantic result was not fully observed.
            observed=raw.get("reason") or row.get("reason") or "actual-attempt-not-pass"
            reason=observed if isinstance(observed,str) and re.fullmatch(r"[a-z0-9-]{1,128}",observed) else "actual-attempt-not-pass"
            if row["target"]!="native" and raw.get("browserExecuted") is not True:outcome["attemptStatus"]="Not run"
            if outcome["attemptStatus"]!="Not run" and (raw.get("actualStatus")=="Fail" or reason in {"output-oracle","snapshot-oracle","export-oracle","patch-oracle"}):
                outcome["semanticStatus"]="Fail"
            return hold(reason)
        check(type(process["exitCode"]) is int and process["exitCode"]==0 and process["timedOut"] is False and natural(process["wallNs"]) and 0<process["wallNs"]<=120_000_000_000,"actual-process-not-pass")
        for k in ("attemptId","scenario","size"):check(raw[k]==row[k],"actual-attempt-"+k)
        p=ctx["pins"][row["size"]];t=row["target"];s=row["scenario"]
        if t=="native":
            check(raw["target"]=="native" and raw["schema"]=="solace.wasm011-native-attempt.v1" and process["stdout"]==row["receipt"],"native-actual-identity")
        else:browser_identity(raw,row,p,ctx)
        stage="semantic"
        expected=expected_outputs(p,s)
        if t=="native":
            check(raw["actualLiveAfterTeardown"]==0 and raw["actualOutputFilesVerified"] is True,"native-output-observation","semantic")
            traffic={"inputs":raw["selectedBinaryInputBodies"],"outputs":raw["selectedBinaryOutputBodies"]}
            # The actual native files were inspected and pinned by the owner
            # before confirmed cleanup; review those recorded observations,
            # not pretend the deleted files remain available for rehashing.
            if "actualOutputs" not in row:return hold("native-output-pin-unavailable")
        else:
            check(raw["outputs"]==expected,"actual-browser-output-oracle","semantic")
            browser_semantics(raw,p,s,ctx,t)
            traffic={"inputs":raw["selectedSummary"]["binaryInputBodies"],"outputs":raw["selectedSummary"]["binaryOutputBodies"]}
        check(row["actualOutputs"]==expected,"actual-output-oracle","semantic")
        check(traffic==row["actualSelectedBinaryTraffic"]==expected_traffic(p,s),"actual-selected-traffic","semantic")
        outcome["semanticStatus"]="Pass";outcome["attemptStatus"]="Pass"
        stage="timing"
        resolution=clock(raw,t);metrics=timing(raw,p,s,t,process["wallNs"])
        compare_metrics(metrics,row["metrics"])
        if t!="native":
            selected=raw["selectedSummary"]
            compare_metrics(selected["outerMs"],metrics["outerMs"],"browser-selected-sum")
            compare_metrics(selected["innerOwnerMs"],metrics["ownerMs"],"browser-owner-sum")
            compare_metrics(selected["residualOwnerCallsMs"],metrics["residualMs"],"browser-residual-sum")
            # The ordinary uninstrumented helper has no owner/host-only split.
            compare_metrics(selected["hostOnlyMs"],None if t=="ordinary" else metrics["unprobedHostMs"] or 0,"browser-host-sum")
            check(selected["resolutionLimitedCalls"]==sum(c["evidence"]["resolutionLimited"] for c in raw["selectedCalls"]),"browser-resolution-limited-call-count","timing")
        check(row["status"]=="Pass","owner-row-not-admitted","timing")
        outcome.update(comparisonStatus="Eligible",reason=None,timingResolution=resolution,metrics=metrics,actualOutputPins=row["actualOutputs"],actualTraffic=traffic)
        return outcome
    except Refusal as error:
        if error.category=="semantic":outcome["semanticStatus"]="Fail"
        return hold(error.code)
    except (KeyError,TypeError,ValueError,OverflowError,UnicodeError,IndexError):
        if stage=="semantic":outcome["semanticStatus"]="Not run"
        return hold("incomplete-"+stage+"-evidence")

def audit_rows(rows,mode,ctx):
    specs=schedule_specs(mode,ctx["plan"])
    actual_ids=[r.get("attemptId") for r in rows]
    expected_ids=[s["attemptId"] for s in specs]
    ids=Counter(x for x in actual_ids if isinstance(x,str));expected_set=set(expected_ids)
    duplicate=sorted(x for x,n in ids.items() if n>1)
    extra_count=sum(not isinstance(x,str) or x not in expected_set for x in actual_ids)
    missing=[x for x in expected_ids if ids[x]==0]
    prefix=(len(rows)<=len(specs) and actual_ids==expected_ids[:len(rows)] and all(all(row.get(k)==v for k,v in spec.items()) for row,spec in zip(rows,specs)))
    # Sequential attempt provenance is separately checked from each
    # monotonic selected interval. UTC ordering is not a latency metric.
    previous=None;first=None;sequence_ok=True;attempted_count=0
    for row in rows:
        process=row.get("process")
        if process is None:continue
        attempted_count+=1
        try:
            start=datetime.fromisoformat(process["startedUtc"]);end=datetime.fromisoformat(process["finishedUtc"])
            if start.tzinfo is None or end.tzinfo is None or start>end or (previous is not None and start<previous):sequence_ok=False
            if first is None:first=start
            previous=end
        except (KeyError,TypeError,ValueError):sequence_ok=False
    # A completed campaign with an inconsistent wall-clock record cannot be
    # attributed as the prescribed sequential experiment.
    observed_wall_span=None if first is None or previous is None else (previous-first).total_seconds()
    inventory_ok=not duplicate and extra_count==0 and prefix and sequence_ok and (observed_wall_span is None or observed_wall_span<=10802)
    result={"inventoryStatus":"Pass" if inventory_ok and len(rows)==len(specs) else "Incomplete" if inventory_ok else "Fail",
            "scheduledAttempts":len(specs),"receivedRows":len(rows),"duplicateAttemptIds":duplicate,"unexpectedRowCount":extra_count,
            "missingAttemptIds":missing,"orderedExactPrefix":prefix,"actualSequentialProcessTimesVerified":sequence_ok,
            "observedUtcProcessSpanSeconds":observed_wall_span,"attemptedProcessCount":attempted_count,"attempts":[],"cells":[]}
    if not inventory_ok:
        # No last-write-wins dictionary or reordering corrupt rows.
        result["comparisonStatus"]="Inconclusive";return result
    decisions=[actual_disposition(row,spec,ctx) for row,spec in zip(rows,specs)]
    decisions += [{"attemptId":s["attemptId"],"target":s["target"],"ownerRowStatus":None,"producerReportedStatus":None,
      "attemptStatus":"Not run","semanticStatus":"Not run","comparisonStatus":"Inconclusive","reason":"missing-scheduled-attempt"} for s in specs[len(rows):]]
    result["attempts"]=decisions
    result["eligibleAttempts"]=sum(d["comparisonStatus"]=="Eligible" for d in decisions)
    result["semanticStatuses"]=dict(Counter(d["semanticStatus"] for d in decisions))
    result["producerStatuses"]=dict(Counter(d["producerReportedStatus"] or "Unavailable" for d in decisions))
    if mode=="equivalence":
        result["comparisonStatus"]="Pass" if len(rows)==36 and result["eligibleAttempts"]==36 else "Inconclusive";return result
    # Ordered schedule has already been verified; never replace a missing,
    # invalid or repeated arm, nor count each transfer chunk as its own pair.
    per_cell=defaultdict(list);scheduled_decisions=defaultdict(list)
    for i,pair in enumerate(ctx["plan"]["pairs"]):
        a,b=decisions[2*i:2*i+2]
        for j,d in enumerate((a,b)):
            row=rows[2*i+j] if 2*i+j<len(rows) else None
            scheduled_decisions[pair["size"],pair["scenario"]].append((d,row is not None and row.get("process") is not None))
        if a["comparisonStatus"]==b["comparisonStatus"]=="Eligible":
            check({a["target"],b["target"]}=={"native","browser"},"pair-targets")
            per_cell[(pair["size"],pair["scenario"])].append({a["target"]:a,b["target"]:b})
    complete_campaign=len(rows)==len(specs) and all(r.get("process") is not None and r.get("reason")!="formal-watchdog" for r in rows)
    def stats(v):
        v=sorted(v);return dict(count=len(v),min=v[0],p50=v[math.ceil(.5*len(v))-1],p95=v[math.ceil(.95*len(v))-1],max=v[-1])
    result["cellAdmission"]=[]
    for n in SIZES:
        for s in SCENARIOS:
            valid=per_cell[n,s];entry=dict(size=n,scenario=s,validPairs=len(valid),
                status="Pass" if complete_campaign and len(valid)==30 else "Incomplete")
            audit={"size":n,"scenario":s,"validPairs":len(valid),"scheduledPairs":30,"targets":{}}
            for target in ("native","browser"):
                scheduled=[(d,ran) for d,ran in scheduled_decisions[n,s] if d["target"]==target]
                arms=[x[target] for x in valid]
                observed={"scheduledArms":30,"attemptedArms":sum(ran for _,ran in scheduled),
                    "semanticStatusCounts":dict(Counter(d["semanticStatus"] for d,_ in scheduled)),
                    "comparisonStatusCounts":dict(Counter(d["comparisonStatus"] for d,_ in scheduled)),
                    "ineligibleReasons":dict(Counter(d["reason"] for d,_ in scheduled if d["comparisonStatus"]!="Eligible"))}
                if arms:
                    traffic=arms[0]["actualTraffic"]
                    check(all(x["actualTraffic"]==traffic for x in arms),"matched-pair-traffic")
                    observed["actualLogicalBinaryTrafficPerValidArm"]={**traffic,"inputBodies":len(traffic["inputs"]),
                      "outputBodies":len(traffic["outputs"]),"inputBytes":sum(traffic["inputs"]),"outputBytes":sum(traffic["outputs"])}
                    observed["empiricalPositiveClockStepMs"]=stats([x["timingResolution"]["empiricalPositiveStepMs"] for x in arms])
                    observed["resolutionLimitedOwnerIntervals"]=sum(x["metrics"]["resolutionLimitedIntervals"] for x in arms)
                    observed["resolutionLimitedOuterCalls"]=sum(x["metrics"]["resolutionLimitedOuterCalls"] for x in arms)
                    observed["resolutionLimitedStages"]={
                      stage:{"ownerIntervals":sum(x["metrics"]["stages"][stage]["resolutionLimitedIntervals"] for x in arms),
                             "outerCalls":sum(x["metrics"]["stages"][stage]["resolutionLimitedOuterCalls"] for x in arms)}
                      for stage in arms[0]["metrics"]["stages"] if any(x["metrics"]["stages"][stage]["resolutionLimitedIntervals"] or x["metrics"]["stages"][stage]["resolutionLimitedOuterCalls"] for x in arms)}
                audit["targets"][target]=observed
            result["cellAdmission"].append(audit)
            if entry["status"]=="Pass":
                entry["metrics"]={}
                for target in ("native","browser"):
                    metrics=[x[target]["metrics"] for x in valid];v={}
                    for k in ("outerMs","ownerMs","residualMs","unprobedHostMs"):
                        if metrics[0][k] is not None:v[k]=stats([m[k] for m in metrics])
                    for k in ("resolutionLimitedIntervals","resolutionLimitedOuterCalls"):v[k]=sum(m[k] for m in metrics)
                    stages={}
                    for stage in metrics[0]["stages"]:
                        values=[m["stages"][stage] for m in metrics];out={}
                        for k in ("outerMs","ownerMs","residualMs"):
                            if values[0][k] is not None:out[k]=stats([x[k] for x in values])
                        for k in ("resolutionLimitedIntervals","resolutionLimitedOuterCalls"):out[k]=sum(x[k] for x in values)
                        stages[stage]=out
                    v["stages"]=stages;entry["metrics"][target]=v
            result["cells"].append(entry)
    result["comparisonStatus"]="Pass" if complete_campaign and all(x["status"]=="Pass" for x in result["cells"]) else "Inconclusive"
    return result

def read_rows(path):
    result=[]
    with Path(path).open("rb") as f:
        while line:=f.readline(MAX_LINE+1):
            check(len(line)<=MAX_LINE and line.endswith(b"\n"),"bounded-complete-raw-row")
            result.append(strict(line));check(len(result)<=721,"row-limit")
    return result

def audit_campaign(root,directory,interrupted=False):
    identity=strict((directory/"identity.json").read_bytes())
    terminal=directory/"result.json";raw_path=directory/"attempts.jsonl"
    ctx=source_context(root,identity)
    if not terminal.is_file():
        check(interrupted,"terminal-campaign-receipt-missing")
        before=filepin(raw_path);rows=read_rows(raw_path);check(filepin(raw_path)==before,"interrupted-archive-changed")
        review=audit_rows(rows,identity["mode"],ctx)
        review.update(producerCampaignStatus="Unavailable",identityUnchanged="Unverified",actualRaw=before,
            mode=identity["mode"],comparisonStatus="Inconclusive",terminalState="Interrupted; no terminal producer result")
        for cell in review["cells"]:
            cell["status"]="Inconclusive";cell.pop("metrics",None)
        return review,ctx,rows
    result=strict(terminal.read_bytes())
    check(identity["mode"]==result["mode"] and identity["identity"]==result["identity"]
          and identity["artifacts"]==result["artifacts"] and identity["host"]==result["host"],"campaign-identity")
    check(result["raw"]==filepin(raw_path),"terminal-raw-pin")
    rows=read_rows(raw_path);check(result["raw"]==filepin(raw_path),"terminal-raw-changed")
    review=audit_rows(rows,identity["mode"],ctx)
    check(result["plannedAttempts"]==review["scheduledAttempts"],"terminal-schedule-count")
    check(result["passed"]==sum(r.get("status")=="Pass" for r in rows),"terminal-reported-count")
    # The raw producer's reporting vocabulary is not overwritten by an
    # independent semantic/measurement disposition.
    review["producerCampaignStatus"]=result["status"];review["identityUnchanged"]=result["identityUnchanged"]
    review["actualRaw"]=result["raw"];review["mode"]=identity["mode"];review["terminalState"]="Sealed"
    if result["identityUnchanged"] is not True:
        review["comparisonStatus"]="Inconclusive"
        for cell in review["cells"]:
            cell["status"]="Inconclusive";cell.pop("metrics",None)
    elif identity["mode"]=="formal" and review["inventoryStatus"]=="Pass":
        try:
            compare_metrics(review["cells"],result["cells"],"independent-cell-summary")
            review["producerSummaryConsistency"]="Pass"
        except Refusal as error:
            review["producerSummaryConsistency"]="Fail";review["summaryDiscrepancy"]=error.code
            review["comparisonStatus"]="Inconclusive"
    if review["comparisonStatus"]=="Pass" and result["status"]!="Pass":
        review["comparisonStatus"]="Inconclusive";review["terminalStatusDiscrepancy"]=True
    return review,ctx,rows

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--measured-source",type=Path,required=True);p.add_argument("--campaign",type=Path,required=True);p.add_argument("--interrupted",action="store_true",help="Explicitly review a stopped, no-longer-writing archive without a terminal result; never admits a complete measurement")
    a=p.parse_args()
    try:
        out,_,_=audit_campaign(a.measured_source.resolve(),a.campaign.resolve(),a.interrupted)
        print(json.dumps(out,separators=(",",":"),sort_keys=True,allow_nan=False))
        return 0 if out["comparisonStatus"]=="Pass" else 4
    except Refusal as error:
        print(json.dumps({"comparisonStatus":"Inconclusive","reason":error.code}));return 4
    except (OSError,KeyError,TypeError,ValueError,subprocess.SubprocessError):
        print(json.dumps({"comparisonStatus":"Inconclusive","reason":"independent-evidence-admission-refused"}));return 4
if __name__=="__main__":raise SystemExit(main())
