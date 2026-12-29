#!/usr/bin/env python3
"""CORE028 paired process-reset native benchmark, never product/host parity."""
import argparse
import csv
import hashlib
import json
import math
import os
from pathlib import Path
import random
import subprocess
import time

SIZES=(1000,10000,50000)
SCENARIOS=("local-text","deep-subtree-move","bulk-32-text")
MODES=("cold","warm")
ARMS=("compact","full-copy")
SEED=20261228
FIELDS=("size","scenario","arm","cache_state","tx_ns","copy_ns","snapshot_ns","rss_before_kib","rss_after_kib","hwm_kib","records","affected","changed_blocks","supplied_bytes","adjustment_runs","handoff_logical_bytes","history_logical_bytes","extra_blocks","extra_text_bytes","extra_roots","verdict")
META=("pair","order","sample","start_unix_ns","wall_ns","exit_code","failure_kind","load1")
# Actual semantic correctness is necessary but not sufficient evidence of
# completed measurement. Missing required memory or other numeric observation
# must invalidate both samples in that pair, not yield a blanket cell pass.
MEASUREMENT_FIELDS=FIELDS[4:-1]

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def read(path):
    try:return Path(path).read_text().strip()
    except OSError:return "unavailable"

def git(*args):
    return subprocess.check_output(["git",*args],text=True).strip()

def run_identity(binary,smoke):
    cpu=next((s.split(":",1)[1].strip() for s in read("/proc/cpuinfo").splitlines() if s.startswith("model name") and ":" in s),"unavailable")
    mem=next((s.split(":",1)[1].strip() for s in read("/proc/meminfo").splitlines() if s.startswith("MemTotal:")),"unavailable")
    paths=["Cargo.toml","Cargo.lock","rust-toolchain.toml","crates/solace-core/Cargo.toml","crates/solace-core/benches/engine_cost.rs","crates/solace-core/benches/engine_cost/fixture.rs","crates/solace-core/src/change_sets/fixture_trace.rs","benchmarks/engine/run-engine-cost.py","scripts/generate-s0-benchmark-inputs.py"]
    return {"schemaVersion":1,"scope":"native-core-only","fixture":"s0-benchmark-rich-* semantic recipe v1; CORE028 commands v1","sourceRevision":git("rev-parse","HEAD"),"sourceTree":git("rev-parse","HEAD^{tree}"),"sourceClean":not bool(git("status","--short")),"sourcePins":{p:sha(Path(p)) for p in paths},"artifact":{"sha256":sha(binary),"sizeBytes":binary.stat().st_size},"toolchain":{"rustc":subprocess.check_output(["rustc","-Vv"],text=True).strip(),"cargo":subprocess.check_output(["cargo","-V"],text=True).strip()},"target":{"osKernel":os.uname().release,"architecture":os.uname().machine,"cpuModel":cpu,"logicalCpuCount":os.cpu_count(),"cpuAffinityCount":len(os.sched_getaffinity(0)),"memoryTotal":mem,"cgroupCpuMax":read("/sys/fs/cgroup/cpu.max"),"cgroupMemoryMax":read("/sys/fs/cgroup/memory.max"),"scope":"shared Linux cloud process; power/thermal/frequency/background contention uncontrolled; no platform qualification"},"samplePlan":{"seed":SEED,"pairsPerCell":1 if smoke else 30,"totalCells":18,"orderPolicy":"balanced AB/BA shuffled within each cell; shuffled cell pairs with seeded PRNG; single sequential fresh process per arm","cold":"first transaction of fresh process after untimed native fixture admission; OS cache not flushed","warm":"one identical untimed transaction with fresh disposable session, then reset same fixture; process/OS caches reused, no previous model/session","timeoutSeconds":45,"metric":"native actual driver apply_with_history ns, intentional copy ns separately, explicit snapshot-read ns separately; no codec/render/startup work in transaction timer","rss":"Linux process VmRSS before/after transaction and optional retained control, VmHWM coarse process high-water; includes allocator and fixture/reference data, not isolated model allocation","analysis":"nearest rank ceil(p*n) p50/p95, complete passing pairs only; retain all failed/invalid attempts, no replacement/outlier trimming; <30 valid pairs unavailable for full result","timingMode":"smoke" if smoke else "full"}}

def schedule(smoke):
    rng=random.Random(SEED)
    cells=[(n,s,m) for n in SIZES for s in SCENARIOS for m in MODES]
    pairs=[]
    for cell in cells:
        orders=[ARMS] if smoke else [ARMS]*15+[ARMS[::-1]]*15
        rng.shuffle(orders)
        for number,order in enumerate(orders,1):
            pairs.append((cell,number,order))
    rng.shuffle(pairs)
    return pairs

def sample(binary,n,scenario,arm,mode,pair,order,index):
    start=time.time_ns()
    started=time.monotonic_ns()
    load=read("/proc/loadavg").split()[0]
    failure=""
    code=0
    try:
        r=subprocess.run([str(binary),str(n),scenario,arm,mode],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=45)
        code=r.returncode
        lines=r.stdout.strip().splitlines()
        row=lines[0].split("\t") if len(lines)==1 else []
        if code!=0:failure="process-refused"
        elif len(row)!=len(FIELDS) or row[:4]!=[str(n),scenario,arm,mode] or row[-1]!="Pass":failure="invalid-observation"
        elif any(not v.isdigit() for i,v in enumerate(row[4:-1],4) if i not in (7,8,9)):failure="invalid-counter"
    except subprocess.TimeoutExpired:
        code=124;failure="timeout";row=[]
    except OSError:
        code=125;failure="unavailable-executable";row=[]
    wall=time.monotonic_ns()-started
    if failure:
        row=[str(n),scenario,arm,mode]+["NA"]*(len(FIELDS)-5)+["Fail"]
    return dict(zip(META+FIELDS,[pair,order,index,start,wall,code,failure or "-",load]+row,strict=True))

def percentile(values,p):
    if not values:return None
    a=sorted(values)
    return a[math.ceil(p*len(a))-1]

def summarize(rows,smoke):
    by={}
    for row in rows:by.setdefault((int(row["size"]),row["scenario"],row["cache_state"],row["pair"]),[]).append(row)
    groups={}
    for (n,s,m,_),pair in by.items():
        valid=len(pair)==2 and {x["arm"] for x in pair}==set(ARMS) and all(
            x["verdict"]=="Pass" and all(str(x.get(field,"NA")).isdigit() for field in MEASUREMENT_FIELDS)
            for x in pair
        )
        g=groups.setdefault((n,s,m),{"scheduled":0,"valid":0,"samples":[]})
        g["scheduled"]+=1
        if valid:g["valid"]+=1;g["samples"].extend(pair)
    out=[]
    for (n,s,m),g in sorted(groups.items()):
        result={"size":n,"scenario":s,"cacheState":m,"scheduledPairs":g["scheduled"],"validPairs":g["valid"],"status":"Smoke" if smoke and g["valid"]==1 else "Pass" if not smoke and g["valid"]==30 else "Incomplete","arms":{}}
        for arm in ARMS:
            selected=[r for r in g["samples"] if r["arm"]==arm]
            metrics={}
            for metric in ("tx_ns","copy_ns","snapshot_ns","rss_before_kib","rss_after_kib","hwm_kib","records","affected","changed_blocks","supplied_bytes","adjustment_runs","handoff_logical_bytes","history_logical_bytes","extra_blocks","extra_text_bytes","extra_roots"):
                values=[int(r[metric]) for r in selected if str(r[metric]).isdigit()]
                metrics[metric]={"count":len(values),"p50":percentile(values,.50),"p95":percentile(values,.95),"min":min(values,default=None),"max":max(values,default=None)}
            result["arms"][arm]=metrics
        out.append(result)
    return out

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--binary",type=Path,required=True,help="actual locked bench compiler-artifact executable")
    p.add_argument("--output",type=Path,required=True,help="fresh output directory outside the checkout")
    p.add_argument("--smoke",action="store_true",help="one pair per cell, never full measurement")
    args=p.parse_args()
    binary=args.binary.resolve(strict=True)
    root=Path.cwd().resolve()
    out=args.output.resolve()
    if out.is_relative_to(root) or out.exists():p.error("fresh output directory outside source required")
    out.mkdir(parents=True)
    identity=run_identity(binary,args.smoke)
    if not identity["sourceClean"]:p.error("benchmark source must be clean")
    (out/"identity.json").write_text(json.dumps(identity,indent=2)+"\n")
    rows=[]
    with (out/"observations.tsv").open("x",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=META+FIELDS,delimiter="\t",lineterminator="\n")
        writer.writeheader()
        for cell,number,arms in schedule(args.smoke):
            n,s,m=cell
            pair=f"{n}-{s}-{m}-{number:02}"
            for i,arm in enumerate(arms,1):
                row=sample(binary,n,s,arm,m,pair,i,len(rows)+1)
                rows.append(row);writer.writerow(row);f.flush()
            if len(rows)%36==0:print(f"{len(rows)} attempts; {sum(r['verdict']=='Pass' for r in rows)} correct",flush=True)
    summary=summarize(rows,args.smoke)
    (out/"summary.json").write_text(json.dumps(summary,indent=2)+"\n")
    assert sha(binary)==identity["artifact"]["sha256"],"artifact changed"
    assert git("rev-parse","HEAD")==identity["sourceRevision"] and not git("status","--short"),"source changed"
    if any(c["status"] not in ("Pass","Smoke") for c in summary):raise SystemExit("Incomplete: retain all attempts, no performance result claim")
if __name__=="__main__":main()
