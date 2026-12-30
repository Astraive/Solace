"""Archive exact terminal chronological matched evidence without rewriting rows.

This is post-run packaging and readback only, never another measured
attempt. Partitions use whole consecutive rows (formal whole pairs).
"""
import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path
import shutil

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
MEASURED="78a4fc94aa42f95435681f839745e092b0b2efc7"
TREE="86686305fcea113e210a00365961b4127121fe53"
RAW_FORMAL="117f1191fedebc3c7fcdafd92a33a916462c8103ad69d7e385ec65c5321dc812"
RAW_EQUIVALENCE="0bc1e150419a01a0b14b4b7999dfedab4d2721036a85e6cb9a2d45095cc9e7c5"


def require(cond,label):
    if not cond:raise ValueError(label)


def pin(b):
    return {"bytes":len(b),"sha256":hashlib.sha256(b).hexdigest()}


def copy_exact(src,out,name):
    data=src.read_bytes()
    require(b"/workspace/" not in data and b"/home/agent/" not in data,"private-path")
    (out/name).write_bytes(data)
    return {"path":name,**pin(data)}


def read_json(path):
    return json.loads(path.read_bytes())


def safe_producer(root,out,name):
    raw=(root/"browser-build-receipt.json").read_bytes();r=json.loads(raw)
    require(r["sourceRevision"]==MEASURED and r["sourceTree"]==TREE and
            r["status"]=="Pass" and r["browserRuntimeStatus"]=="Not run","producer")
    # Do not publish invocation-local absolute filesystem paths. Retain
    # exact original receipt digest and the bounded actual public fields.
    retained={k:v for k,v in r.items() if k!="steps"}
    retained["steps"]=[{k:v for k,v in row.items() if k!="command"} for row in r["steps"]]
    retained["originalReceipt"]=pin(raw)
    retained["scopeOfSanitization"]="Only invocation-local command/path strings omitted; original actual receipt retained separately by its exact SHA."
    data=(json.dumps(retained,sort_keys=True,separators=(",",":"),allow_nan=False)+"\n").encode()
    require(b"/workspace/" not in data and b"/home/agent/" not in data,"private-path")
    (out/name).write_bytes(data)
    return {"path":name,**pin(data),"originalReceipt":pin(raw),
            "approvedRecord":copy_exact(root/"approved-build-candidate.json",out,name.replace("-producer.json","-approved.json"))}


def partitions(raw,out,prefix,lines_per_part,expected_count):
    lines=raw.splitlines(keepends=True)
    require(len(lines)==expected_count and all(x.endswith(b"\n") for x in lines),"raw-line-inventory")
    parts=[]
    for i in range(0,len(lines),lines_per_part):
        group=lines[i:i+lines_per_part];body=b"".join(group);first=json.loads(group[0]);last=json.loads(group[-1])
        require(all(row["receipt"]==pin(row["rawReceipt"].encode("utf-8")) for row in map(json.loads,group) if "rawReceipt" in row),"raw-receipt-pin")
        buf=io.BytesIO()
        with gzip.GzipFile(filename="",mode="wb",fileobj=buf,mtime=0,compresslevel=9) as f:f.write(body)
        packed=buf.getvalue();require(gzip.decompress(packed)==body,"lossless")
        name=f"{prefix}-{len(parts)+1:02d}.jsonl.gz"
        (out/name).write_bytes(packed)
        parts.append({"path":name,"firstRow":i+1,"lastRow":i+len(group),"rows":len(group),
                      "firstAttempt":first["attemptId"],"lastAttempt":last["attemptId"],"packed":pin(packed),"raw":pin(body)})
    return {"compression":"gzip level9, mtime0, empty original filename","raw":pin(raw),"rows":len(lines),"parts":parts}


def reassemble(out,spec,raw_path=None):
    previous=0;joined=hashlib.sha256();total=0
    source=raw_path.open("rb") if raw_path else None
    try:
        for row in spec["parts"]:
            path=out/row["path"]
            require(path.is_file() and not path.is_symlink(),"archive-path")
            b=path.read_bytes();require(pin(b)==row["packed"] and b[:4]==bytes((31,139,8,0)) and b[4:8]==bytes(4),"packed-pin")
            raw=gzip.decompress(b);require(pin(raw)==row["raw"],"uncompressed-pin")
            lines=raw.splitlines(keepends=True)
            require(row["firstRow"]==previous+1 and row["lastRow"]==previous+len(lines) and row["rows"]==len(lines)
                    and all(x.endswith(b"\n") for x in lines),"archive-order")
            require(json.loads(lines[0])["attemptId"]==row["firstAttempt"] and json.loads(lines[-1])["attemptId"]==row["lastAttempt"],"attempt-boundary")
            if source:require(source.read(len(raw))==raw,"terminal-raw-roundtrip")
            joined.update(raw);total+=len(raw);previous+=len(lines)
        if source:require(source.read(1)==b"","terminal-end")
    finally:
        if source:source.close()
    require(previous==spec["rows"] and {"bytes":total,"sha256":joined.hexdigest()}==spec["raw"],"complete-reconstruction")
    return previous,total


def build(a):
    out=a.output
    require(not out.exists(),"fresh-evidence-folder");out.mkdir(parents=False)
    f=a.formal;e=a.browser_evidence/"equivalence"
    full=(f/"attempts.jsonl").read_bytes();eq=(e/"attempts.jsonl").read_bytes()
    require(pin(full)["sha256"]==RAW_FORMAL and pin(eq)["sha256"]==RAW_EQUIVALENCE,"exact-actual-measured-raw")
    result=read_json(f/"result.json");equivalence=read_json(e/"result.json")
    require(result["status"]=="Pass" and result["identityUnchanged"] and result["passed"]==720
            and result["plannedAttempts"]==720 and result["raw"]==pin(full)
            and len(result["cells"])==12 and all(c["validPairs"]==30 and c["status"]=="Pass" for c in result["cells"]),"formal-terminal")
    require(equivalence["status"]=="Pass" and equivalence["passed"]==36 and equivalence["raw"]==pin(eq),"equivalence-terminal")
    require(result["identity"]["sourceRevision"]==MEASURED and result["identity"]["sourceTree"]==TREE
            and result["identity"]==equivalence["identity"] and result["artifacts"]==equivalence["artifacts"],"source-attribution")
    schedule=read_json(HERE/"schedule-v1.json")
    ids=[a for p in schedule["pairs"] for a in p["attemptIds"]]
    rows=[json.loads(x) for x in full.splitlines()]
    require(ids==[r["attemptId"] for r in rows] and all(r["status"]=="Pass" for r in rows),"formal-order")
    for i,p in enumerate(schedule["pairs"]):
        require([r["target"] for r in rows[2*i:2*i+2]]==p["order"],"paired-order")
    require(len(ids)==720,"formal-count")
    spec=partitions(full,out,"formal",20,720)
    cal=partitions(eq,out,"equivalence",12,36)
    reassemble(out,spec,f/"attempts.jsonl");reassemble(out,cal,e/"attempts.jsonl")
    references=[]
    for path in ("benchmarks/wasm/fixture-pins-v1.json","benchmarks/wasm/reference-fixtures.py",
                 "benchmarks/wasm/schedule-v1.json","benchmarks/wasm/schedule-v1.py",
                 "benchmarks/wasm/measurement-protocol-v1.md","benchmarks/wasm/receipt-contract-v1.md",
                 "benchmarks/wasm/run-boundary-cost.py","crates/solace-wasm/examples/boundary_cost_native.rs"):
        references.append({"path":path,**pin((ROOT/path).read_bytes())})
    manifest={"schema":"solace.wasm011-lossless-matched-boundary-archive.v1","scope":"Actual original rich known-only matched native and isolated measurement browser owner calls; separate uninstrumented equivalence/negative controls, no released or general performance guarantee.",
              "measuredSource":{"revision":MEASURED,"tree":TREE,"acceptedBase":"94617214076777e227b282d3a77c9b1db8cd4314",
                                "attribution":"Formal and actual equivalence measured on this exact frozen tree. Later evidence packaging, independent review and disjoint accepted QA137 paths are not newly measured source."},
              "formal":{**spec,"result":copy_exact(f/"result.json",out,"result.json"),"identity":copy_exact(f/"identity.json",out,"identity.json"),
                        "status":"Pass","actualAttempts":720,"completePairs":360,"cells":12,"pairsPerCell":30},
              "equivalence":{**cal,"result":copy_exact(e/"result.json",out,"equivalence-result.json"),
                             "identity":copy_exact(e/"identity.json",out,"equivalence-identity.json"),"status":"Pass","actualAttempts":36,"formalStatisticAdmission":False},
              "actualBuilds":{"native":copy_exact(a.native_build/"native-build-receipt.json",out,"native-build-receipt.json"),
                             "measurement":safe_producer(a.browser_evidence/"measurement-build",out,"measurement-producer.json"),
                             "ordinary":safe_producer(a.browser_evidence/"ordinary-build",out,"ordinary-producer.json")},
              "negativeControls":[copy_exact(a.browser_evidence/"negative-profile/attempt-receipt.json",out,"negative-profile.json"),
                                  copy_exact(a.browser_evidence/"negative-corpus/attempt-receipt.json",out,"negative-corpus.json")],
              "referencePins":references,"host":result["host"],
              "retention":"All actual chronological raw receipts and timings losslessly archived; complete contiguous original paired rows, no excluded/replaced observations. Metadata and reports separately identified."}
    (out/"manifest-v1.json").write_text(json.dumps(manifest,sort_keys=True,indent=2,allow_nan=False)+"\n")
    return manifest


def verify(out):
    m=read_json(out/"manifest-v1.json");require(m["measuredSource"]["revision"]==MEASURED and
        m["formal"]["raw"]["sha256"]==RAW_FORMAL and m["equivalence"]["raw"]["sha256"]==RAW_EQUIVALENCE,"measured-raw")
    for k in ("formal","equivalence"):
        reassemble(out,m[k])
        for r in (m[k]["result"],m[k]["identity"]):
            require(pin((out/r["path"]).read_bytes())=={x:r[x] for x in ("bytes","sha256")},"result-pin")
    for r in m["negativeControls"]+[m["actualBuilds"]["native"],m["actualBuilds"]["measurement"],
                                   m["actualBuilds"]["ordinary"],m["actualBuilds"]["measurement"]["approvedRecord"],m["actualBuilds"]["ordinary"]["approvedRecord"]]:
        require(pin((out/r["path"]).read_bytes())=={x:r[x] for x in ("bytes","sha256")},"evidence-pin")
    for r in m["referencePins"]:
        require(pin((ROOT/r["path"]).read_bytes())=={x:r[x] for x in ("bytes","sha256")},"reference-pin")
    return m


def main():
    require(__debug__,"optimized-python-refused")
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("--output",type=Path,required=True);p.add_argument("--verify",action="store_true")
    p.add_argument("--formal",type=Path);p.add_argument("--browser-evidence",type=Path);p.add_argument("--native-build",type=Path)
    a=p.parse_args()
    if not a.verify:
        require(a.formal and a.browser_evidence and a.native_build,"actual-source-dirs")
        build(a)
    m=verify(a.output)
    print("PASS exact lossless archive",m["formal"]["rows"],m["formal"]["raw"],m["equivalence"]["rows"],m["equivalence"]["raw"])
    print("No new product run or measured sample.")


if __name__=="__main__":main()
