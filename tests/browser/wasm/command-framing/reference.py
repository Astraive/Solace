"""Exact earlier original synthetic accepted fixtures; no product encoder or timing."""
import hashlib
import json
from pathlib import Path
import runpy

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[3]
BASE="dbc37c71cefee81914a833a71863893e2d9a078a"
SEED=20261231
DISPATCH="tests/fixtures/wasm/dispatch-v1/"
COMPACT="tests/fixtures/wasm/compact-v1/provenance.json"
RICH="benchmarks/wasm/fixture-pins-v1.json"

def pin(data):return {"bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()}
def req(ok,code):
    if not ok:raise ValueError(code)
def read(name):return (ROOT/name).read_bytes()
def exact(raw,record):
    req(pin(raw)=={"bytes":record["bytes"],"sha256":record["sha256"]},"accepted-fixture-pin")
    return raw

def generate():
    compact=json.loads(read(COMPACT)); dispatch=json.loads(read(DISPATCH+"provenance.json")); rich=json.loads(read(RICH));
    # Dispatch fixture manifest contains accepted original synthetic raw file
    # identities, and the compact manifest contains separately authored SCP1.
    dispatch_pins={}
    def collect(value):
        if isinstance(value,dict):
            if {"bytes","sha256"}.issubset(value):
                for field in ("name","path","file"):
                    if isinstance(value.get(field),str):dispatch_pins[Path(value[field]).name]=value
            for row in value.values():collect(row)
        elif isinstance(value,list):
            for row in value:collect(row)
    collect(dispatch)
    a=exact(read(DISPATCH+"a.json"),dispatch_pins["a.json"])
    after=exact(read(DISPATCH+"after.json"),dispatch_pins["after.json"])
    mixed=exact(read(DISPATCH+"mixed-command.bin"),dispatch_pins["mixed-command.bin"])
    invalid=exact(read(DISPATCH+"late-invalid-command.bin"),dispatch_pins["late-invalid-command.bin"])
    m,= [x for x in compact["expectedResponses"] if x["name"]=="mixed.scp1"]
    mixed_delta=exact(bytes.fromhex(m["hex"]),m)
    sels={x["name"]:x for x in compact["selectionFiles"]}
    no=exact(read(sels["sel-nochange-backward.bin"]["path"]),sels["sel-nochange-backward.bin"])
    no_delta=exact(read(sels["sel-nochange-backward.scp1"]["path"]),sels["sel-nochange-backward.scp1"])
    gen=runpy.run_path(str(ROOT/"scripts/generate-s0-benchmark-inputs.py")); recipe=runpy.run_path(str(ROOT/"benchmarks/wasm/reference-fixtures.py")); row,rfiles=recipe["derive"](1000,gen["make"](1000,"rich"),gen); accepted,=[r for r in rich["fixtures"] if r["size"]==1000]; req(row==accepted,"accepted-rich-recipe")
    cases=[("mixed",a,mixed,mixed_delta,after,"changed","1"),("backward-nochange",a,no,no_delta,a,"no-change","0"),("rich-1k",rfiles["portable-rich-1000.json"],rfiles["edit-rich-1000.bin"],rfiles["response-rich-1000.bin"],rfiles["portable-edited-rich-1000.json"],"changed","1")]
    fixtures={}; case_rows=[]
    for case,initial,command,delta,final,kind,revision in cases:
        key={"id":case,"expectedKind":kind,"stamp":"1","baseRevision":"0","finalRevision":revision,"documentId":json.loads(initial)["documentId"]}
        for name,raw in zip(("initial","command","delta","final"),(initial,command,delta,final),strict=True):
            file=f"{case}-{name}";fixtures[file]=raw;key[name]={"file":file,**pin(raw)}
        for name,model,rev in (("initialSnapshot",initial,0),("finalSnapshot",final,int(revision))):
            snapshot=recipe["projection"](json.loads(model),rev)
            file=f"{case}-{name}";fixtures[file]=snapshot;key[name]={"file":file,**pin(snapshot)}
        # Raw stamp and exact wire shape of command and delta, never rewritten.
        req(command[:4]==b"SDP1" and delta[:4]==b"SCP1" and int.from_bytes(command[12:20],"little")==1 and int.from_bytes(delta[13:21],"little")==1,"accepted-stamp-one")
        case_rows.append(key)
    fixtures["ordinary-invalid-command"]=invalid
    def score(domain,pair):return hashlib.sha256(f"solace-wasm014-v1|{SEED}|{domain}|{pair}".encode()).hexdigest()
    pairs=[]
    for case,*_ in cases:
        ids=[f"{case}-{i:02}" for i in range(1,31)]
        first=set(sorted(ids,key=lambda i:score("order",i))[:15])
        for i,ident in enumerate(ids,1):
            pairs.append({"id":ident,"case":case,"pairIndex":i,"order":["baseline","candidate"] if ident in first else ["candidate","baseline"]})
    pairs.sort(key=lambda r:score("sequence",r["id"]))
    for index,r in enumerate(pairs,1):r["sequence"]=index;r["attemptIds"]=[r["id"]+"-"+x for x in r["order"]]
    source=[DISPATCH+x for x in ("provenance.json","a.json","after.json","mixed-command.bin","late-invalid-command.bin")]+[COMPACT,sels["sel-nochange-backward.bin"]["path"],sels["sel-nochange-backward.scp1"]["path"],RICH,"benchmarks/wasm/reference-fixtures.py","scripts/generate-s0-benchmark-inputs.py","benchmarks/codec/fixture-pins-v1.json","benchmarks/fixtures/s0-workload-reference-v1.json","benchmarks/fixtures/workload-seeds.json"]
    manifest={"schemaVersion":1,"scope":"Accepted original synthetic fixture reuse, predeclared expected-only, never runtime or measurement", "acceptedSourceRevision":BASE,"sourcePins":{p:pin(read(p)) for p in source},"candidate":{"schema":"SCF1","version":1,"rawMaxBytes":4096,"compressedMaxBytes":8192,"headerBytes":16,"codec":"deflate-raw"},"cases":case_rows,"ordinaryInvalid":{"file":"ordinary-invalid-command",**pin(invalid),"expectedDiagnostic":{"code":"dispatch-rejected","phase":"core","class":"invalid-range","reason":"not-scalar-boundary","operationIndex":1}},"schedule":{"seed":SEED,"pairsPerCase":30,"pairs":pairs}}
    return manifest,fixtures
