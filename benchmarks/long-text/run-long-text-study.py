#!/usr/bin/env python3
"""Paired native reset-process unmarked leaf research; no production adoption."""
import argparse,csv,hashlib,json,math,os,random,statistics,subprocess,time
from pathlib import Path

SIZES=(65520,524280,1048560)
PROFILES=("ascii","mixed")
ARMS=("simple","segmented")
SEED=20261229
REPS=30
BOOTSTRAPS=5000
FIELDS=("size","profile","arm","valid_edits","refusals","edit_ns","insert_ns","replace_ns","combining_ns","delete_ns","index_ns","export_ns","rss_before_kib","rss_after_kib","hwm_kib","final_bytes","segments","shared_segments","shared_payload_bytes","verdict")
METRICS=FIELDS[5:-1]
META=("pair","order","sample","start_unix_ns","wall_ns","exit_code","failure_kind","load1")
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):
    try:return Path(p).read_text().strip()
    except OSError:return "unavailable"
def git(*args):return subprocess.check_output(["git",*args],text=True).strip()
def identity(binary,smoke):
    cpu=next((s.split(":",1)[1].strip() for s in read("/proc/cpuinfo").splitlines() if s.startswith("model name") and ":" in s),"unavailable")
    mem=next((s.split(":",1)[1].strip() for s in read("/proc/meminfo").splitlines() if s.startswith("MemTotal:")),"unavailable")
    paths=("Cargo.toml","Cargo.lock","rust-toolchain.toml","crates/solace-core/Cargo.toml","crates/solace-core/benches/long_text_storage.rs","crates/solace-core/tests/text_storage_study.rs","crates/solace-core/tests/text_storage_study_fixtures/mod.rs","crates/solace-core/tests/text_storage_study_fixtures/candidate.rs","benchmarks/long-text/reference-inputs-v1.json","benchmarks/long-text/run-long-text-study.py","benchmarks/long-text/README.md")
    return {"schemaVersion":1,"scope":"native unmarked leaf research only","sourceRevision":git("rev-parse","HEAD"),"sourceTree":git("rev-parse","HEAD^{tree}"),"sourceClean":not bool(git("status","--short")),"sourcePins":{x:sha(Path(x)) for x in paths},"artifact":{"sha256":sha(binary),"sizeBytes":binary.stat().st_size},"toolchain":{"rustc":subprocess.check_output(["rustc","-Vv"],text=True).strip(),"cargo":subprocess.check_output(["cargo","-V"],text=True).strip()},"target":{"osKernel":os.uname().release,"architecture":os.uname().machine,"cpuModel":cpu,"logicalCpuCount":os.cpu_count(),"cpuAffinityCount":len(os.sched_getaffinity(0)),"memoryTotal":mem,"cgroupCpuMax":read("/sys/fs/cgroup/cpu.max"),"cgroupMemoryMax":read("/sys/fs/cgroup/memory.max"),"scope":"shared Linux cloud; thermal/power/frequency and other host contention uncontrolled; no product target qualification"},"plan":{"fixture":"original long-text-storage-v1 literal unmarked traces","seed":SEED,"pairsPerCell":1 if smoke else REPS,"cells":6,"mode":"first declared trace after untimed source admission and independent initial correctness; no previous edit/warmup, OS caches not flushed; per-edit correctness outside timers","timeoutSeconds":45,"primary":"sum actual four valid immutable edit times; per-edit separately; actual rejected negative untimed","secondary":"actual full-table index construction+queries and owned raw UTF8 materialization (not portable codec); VmRSS/HWM whole process, real segment Arc shared payload counts not allocator bytes","analysis":"nearest-rank p50/p95; pairs both correct and all required numeric; retain invalid/failed rows, no replacements/outlier exclusions; median paired segmented/simple ratio; 5000 deterministic paired resamples percentile 95% CI on median edit ratio; descriptive shared-host study","decision":"candidate further limited research only if edit ratio median <=0.85 and upper95 <=0.95, index/export candidate p95 <=1.20 simple, RSS-after median <=1.10 simple, actual shared payload; otherwise keep simple; marked unsupported blocks production adoption even with scoped advantage","runMode":"smoke" if smoke else "full"}}
def schedule(smoke):
    rng=random.Random(SEED);pairs=[]
    for size in SIZES:
        for profile in PROFILES:
            orders=[ARMS] if smoke else [ARMS]*15+[ARMS[::-1]]*15
            rng.shuffle(orders)
            for i,order in enumerate(orders,1):pairs.append((size,profile,i,order))
    rng.shuffle(pairs);return pairs
def sample(binary,n,profile,arm,pair,order,sample_no):
    start=time.time_ns();t=time.monotonic_ns();code=0;reason=""
    load=read("/proc/loadavg").split()[0]
    try:
        r=subprocess.run([str(binary),str(n),profile,arm],text=True,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=45)
        code=r.returncode
        lines=r.stdout.strip().splitlines();row=lines[0].split("\t") if len(lines)==1 else []
        if code:reason="process-refused"
        elif len(row)!=len(FIELDS) or row[:3]!=[str(n),profile,arm] or row[3:5]!=["4","1"] or row[-1]!="Pass":reason="invalid-observation"
        elif not all(v.isdigit() for i,v in enumerate(row[5:-1],5) if i not in (12,13,14)):reason="invalid-counter"
    except subprocess.TimeoutExpired:code=124;row=[];reason="timeout"
    except OSError:code=125;row=[];reason="unavailable-executable"
    duration=time.monotonic_ns()-t
    if reason:row=[str(n),profile,arm]+["NA"]*(len(FIELDS)-4)+["Fail"]
    return dict(zip(META+FIELDS,[pair,order,sample_no,start,duration,code,reason or "-",load]+row,strict=True))
def rank(v,p):
    return sorted(v)[math.ceil(p*len(v))-1] if v else None
def stats(v):
    return {"count":len(v),"min":min(v,default=None),"p50":rank(v,.5),"p95":rank(v,.95),"max":max(v,default=None)}
def summarize(rows,smoke):
    pairs={}
    for r in rows:pairs.setdefault((int(r["size"]),r["profile"],r["pair"]),[]).append(r)
    groups={}
    for (n,p,_),pair in pairs.items():
        group=groups.setdefault((n,p),{"scheduled":0,"pairs":[]})
        group["scheduled"]+=1
        if len(pair)==2 and {r["arm"] for r in pair}==set(ARMS) and all(
            r["verdict"]=="Pass" and all(str(r.get(k,"NA")).isdigit() for k in METRICS)
            and int(r["edit_ns"])>0 and int(r["index_ns"])>0 and int(r["export_ns"])>0
            and int(r["final_bytes"])==n-2 for r in pair
        ):
            by={r["arm"]:r for r in pair};group["pairs"].append((by["simple"],by["segmented"]))
    result=[]
    for (n,p),g in sorted(groups.items()):
        valid=g["pairs"];count=len(valid)
        out={"size":n,"profile":p,"scheduledPairs":g["scheduled"],"validPairs":count,"status":"Smoke" if smoke and count==1 else "Pass" if not smoke and count==REPS else "Incomplete","arms":{}}
        for i,arm in enumerate(ARMS):
            out["arms"][arm]={k:stats([int(pair[i][k]) for pair in valid]) for k in METRICS}
        if out["status"]=="Pass":
            ratios=[int(b["edit_ns"])/int(a["edit_ns"]) for a,b in valid]
            observed=statistics.median(ratios)
            rng=random.Random(SEED+n*10+int(p=="mixed"))
            medians=[statistics.median(rng.choices(ratios,k=count)) for _ in range(BOOTSTRAPS)]
            lo,hi=rank(medians,.025),rank(medians,.975)
            a=out["arms"]["simple"];b=out["arms"]["segmented"]
            query_ratio=b["index_ns"]["p95"]/a["index_ns"]["p95"]
            export_ratio=b["export_ns"]["p95"]/a["export_ns"]["p95"]
            rss_ratio=b["rss_after_kib"]["p50"]/a["rss_after_kib"]["p50"] if a["rss_after_kib"]["p50"] else None
            share=b["shared_payload_bytes"]["min"]>0
            favorable=observed<=.85 and hi<=.95 and query_ratio<=1.20 and export_ratio<=1.20 and rss_ratio is not None and rss_ratio<=1.10 and share
            out["editMedianPairedRatio"]=observed
            out["editMedianBootstrap95"]=[lo,hi]
            out["indexP95Ratio"]=query_ratio
            out["exportP95Ratio"]=export_ratio
            out["processRssAfterP50Ratio"]=rss_ratio
            out["decision"]="further scoped segmented research only" if favorable else "keep simple; no complete scoped adoption advantage"
        else:out["decision"]="inconclusive; keep simple"
        result.append(out)
    return result
def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--binary",type=Path,required=True);p.add_argument("--output",type=Path,required=True);p.add_argument("--smoke",action="store_true");args=p.parse_args()
    binary=args.binary.resolve(strict=True);out=args.output.resolve()
    if out.is_relative_to(Path.cwd().resolve()) or out.exists():p.error("fresh output outside source required")
    out.mkdir(parents=True);ident=identity(binary,args.smoke)
    if not ident["sourceClean"]:p.error("benchmark source must be clean")
    (out/"identity.json").write_text(json.dumps(ident,indent=2)+"\n")
    rows=[]
    with (out/"observations.tsv").open("x",newline="") as f:
        writer=csv.DictWriter(f,fieldnames=META+FIELDS,delimiter="\t",lineterminator="\n");writer.writeheader()
        for n,p,num,order in schedule(args.smoke):
            pair=f"{n}-{p}-{num:02}"
            for i,arm in enumerate(order,1):
                r=sample(binary,n,p,arm,pair,i,len(rows)+1);rows.append(r);writer.writerow(r);f.flush()
            if len(rows)%12==0:print(f"{len(rows)} attempts; {sum(r['verdict']=='Pass' for r in rows)} correct",flush=True)
    summary=summarize(rows,args.smoke)
    (out/"summary.json").write_text(json.dumps(summary,indent=2)+"\n")
    assert sha(binary)==ident["artifact"]["sha256"]
    assert git("rev-parse","HEAD")==ident["sourceRevision"] and not git("status","--short")
    if any(c["status"] not in ("Smoke","Pass") for c in summary):raise SystemExit("Incomplete measurement; keep simple; retain all attempts")
if __name__=="__main__":main()
