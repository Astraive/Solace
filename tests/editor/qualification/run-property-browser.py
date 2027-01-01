"""QA-025 ordinary ABI5 common subset: original synthetic source fixture only.

The actual historical producer is not relabelled as current. A distinct
consumer verifies public equivalent ancestry, complete relevant Git modes
and blobs, original physical roles and native reference pins before launch.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import threading
import tomllib

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[3]
HERE = ROOT / "tests/editor/qualification"
STAGE_A = "3f5d81c6db56dbc2a062372cc0bf819fe3543827"
STAGE_A_TREE = "403118f5132e24b1f3cfa8f3fed1be90efe1e3cc"
HISTORICAL = "2341e191872c5caa9c3ec2299f62d9ef886ec090"
HISTORICAL_TREE = "3451d8dd13de8a03476ce1a7d5fc5cca120709d2"
PUBLIC_EQUIVALENT = "f8c2d4431ebe3891135a222dec43a07ccd6f3dc4"
PUBLIC_MERGE = "2582f659b07e613611c82dc50c8eb3bdd21c17a2"
FULL_TREE_SHA = "8bbead633724b03a5fd8bb9f6fa214745729d11b77d009a47659850b5d1675fb"
BANK_SHA = "c6aad7bc8d057649d000c3a7932504daea421b80dbd25d579953879e363083bf"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
SCOPE = "wasm007-explicit-exchange-v1"
OWNED = {"tests/editor/qualification/" + name for name in (
    "property-browser-frames.py", "test_property_browser_frames.py", "property-browser-oracle-v1.json",
    "property-browser-fixture.mjs", "run-property-browser.py")}
MODES = ("original", "alternate", "unsupported-version", "unknown-shape")
HTML = b'<!doctype html><meta charset="utf-8"><title>QA-025 ordinary ABI5</title><script type="module" src="/fixture.mjs"></script>'


class Refusal(Exception):
    """Finite test-only admission/observation failure."""


def require(condition, label):
    if not condition:
        raise Refusal(label)


def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def canonical(value):
    return (json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"), allow_nan=False) + "\n").encode()


def regular(path, maximum=2 * 1024 * 1024):
    require(path.is_file() and not path.is_symlink() and path.resolve() == path, "regular-path")
    n = path.stat().st_size
    require(n <= maximum, "bounded-extent")
    with path.open("rb") as stream:
        data = stream.read(maximum + 1)
    require(len(data) == n, "file-changed")
    return data


def exact(path, expected, maximum=2 * 1024 * 1024):
    data = regular(path, maximum)
    require(pin(data) == expected, "fixed-input-digest")
    return data


def load_module(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], timeout=45)


def anc(ancestor, descendant):
    return subprocess.run(["git", "-C", str(ROOT), "merge-base", "--is-ancestor", ancestor, descendant],
                          capture_output=True, timeout=30).returncode == 0


def source_identity(head, current, bank):
    require(git("rev-parse", "HEAD").decode().strip() == head and git("status", "--porcelain") == b"", "dirty-or-wrong-consumer")
    require(git("rev-parse", "refs/remotes/docstatus/current-browser-review").decode().strip() == current,
            "unverified-current-public-ref")
    require(set(git("diff", "--name-only", STAGE_A, head).decode().splitlines()) == OWNED and anc(STAGE_A, head),
            "consumer-scope-drift")
    require(git("show", "-s", "--format=%T", STAGE_A).decode().strip() == STAGE_A_TREE, "wrong-native-source")
    require(git("show", "-s", "--format=%T", HISTORICAL).decode().strip() == HISTORICAL_TREE
            and git("show", "-s", "--format=%T", PUBLIC_EQUIVALENT).decode().strip() == HISTORICAL_TREE
            and PUBLIC_EQUIVALENT in git("show", "-s", "--format=%P", PUBLIC_MERGE).decode().split()
            and all(anc(PUBLIC_EQUIVALENT,t) for t in (STAGE_A,head,current)) and anc(PUBLIC_MERGE,current),
            "historical-producer-public-ancestry")
    full = git("ls-tree", "-r", "-z", HISTORICAL)
    require(full == git("ls-tree", "-r", "-z", PUBLIC_EQUIVALENT) and
            len(full.rstrip(b"\0").split(b"\0")) == 1803 and pin(full)["sha256"] == FULL_TREE_SHA,
            "historical-full-mode-blob-drift")
    def message(revision):
        return git("cat-file","commit",revision).split(b"\n\n",1)[1].rstrip(b"\n")
    require(message(HISTORICAL) == message(PUBLIC_EQUIVALENT), "historical-reviewed-message")
    selector = bank["productEquivalence"]["selector"]
    modes = git("ls-tree","-r",HISTORICAL,"--",*selector)
    require(len(modes.splitlines()) == bank["productEquivalence"]["count"] == 169
            and pin(modes)["sha256"] == bank["productEquivalence"]["rawGitLsTreeLfSha256"]
            and all(git("ls-tree","-r",t,"--",*selector)==modes for t in (STAGE_A,head,current)),
            "producer-relevant-current-mode-blob-drift")
    # QA original current basis is an actual ancestor; no stale pin substitution.
    require(anc(bank["basis"]["revision"],current),"wrong-current-review-basis")
    for name,want in bank["basis"]["pins"].items():
        require(pin(git("show",bank["basis"]["revision"]+":"+name)) == want and
                all(pin(git("show",t+":"+name)) == want for t in (HISTORICAL,STAGE_A,head,current)) and
                pin(regular(ROOT/name)) == want, "independent-wire-source-drift")
    # All original Stage A tracked files remain exactly pinned.
    stage_a_base="1bdc44b8ee23d401962b9cb2790ea96627b984c9"
    old_paths=git("diff","--name-only",stage_a_base,STAGE_A).decode().splitlines()
    require(len(old_paths)==7,"native-original-scope")
    source_pins={}
    for name in [*old_paths,*sorted(OWNED)]:
        raw=regular(ROOT/name)
        require(raw==git("show",head+":"+name),"consumer-working-git-drift")
        if name in old_paths:require(raw==git("show",STAGE_A+":"+name),"original-native-procedure-modified")
        source_pins[name]=pin(raw)
    return {"consumerRevision":head,"consumerTree":git("rev-parse","HEAD^{tree}").decode().strip(),
            "actualAcceptedCurrent":current,"actualAcceptedTree":git("rev-parse",current+"^{tree}").decode().strip(),
            "nativeSource":STAGE_A,"nativeTree":STAGE_A_TREE,"historicalProducer":HISTORICAL,
            "historicalTree":HISTORICAL_TREE,"acceptedEquivalent":PUBLIC_EQUIVALENT,"acceptedNormalMerge":PUBLIC_MERGE,
            "fullHistoricalModeBlobCount":1803,"fullHistoricalModeBlobSha256":pin(full)["sha256"],
            "relevantModeBlobCount":169,"relevantModeBlobSha256":pin(modes)["sha256"],"relevantSelector":selector,
            "sourcePins":source_pins,"independentWirePins":bank["basis"]["pins"],"clean":True}


def artifact_identity(root, approved_path, producer_path, bank):
    expected=bank["historicalProducer"]
    approved_raw=exact(approved_path,expected["approved"],32768)
    producer_raw=exact(producer_path,expected["receipt"],32768)
    approved=json.loads(approved_raw);producer=json.loads(producer_raw);m=approved["manifest"]
    require(m["abiRevision"]==5 and m["scope"]==SCOPE and m["buildPairId"]==expected["pair"]
            and m["buildInputs"]["sourceRevision"]==HISTORICAL and m["buildInputs"]["sourceTree"]==HISTORICAL_TREE
            and producer["status"]=="Pass" and producer["sourceRevision"]==HISTORICAL and producer["sourceTree"]==HISTORICAL_TREE
            and producer["buildPairId"]==expected["pair"] and producer["expectedRecordSha256"]==expected["approved"]["sha256"]
            and producer["manifestSha256"]==expected["manifest"]["sha256"],"historical-produced-identity")
    V=load_module("qa025_approved_static_verifier",ROOT/"scripts/verify-wasm-bootstrap-artifacts.py")
    verification=V.verify(root,approved_path,V.plan_for_scope(SCOPE))
    require(verification["status"]=="Pass" and verification["sourceRevision"]==HISTORICAL,"historical-static-artifact")
    manifest=exact(root/"artifact-manifest.json",expected["manifest"],65536)
    require(json.loads(manifest)==m and len(m["artifacts"])==6,"manifest-role-inventory")
    served_roles={"artifact-manifest.json":pin(manifest)}
    served={"/dist/artifact-manifest.json":(manifest,"application/json")}
    for row in m["artifacts"]:
        raw=exact(root/row["path"],{"bytes":row["sizeBytes"],"sha256":row["sha256"]},128*1024*1024)
        served_roles[row["path"]]=pin(raw)
        media=("application/wasm" if row["kind"]=="wasm-module" else
               "text/javascript" if row["kind"] in ("generated-glue","js-wrapper") else "text/plain")
        served["/dist/"+row["path"]]=(raw,media)
    # Six distribution roles plus the manifest are served; the historical
    # producer's eighth artifact is the separate raw Rust WASM, never a
    # browser route. The independently approved JSON is not a producer role.
    require(root==producer_path.parent/"dist" and approved_path==producer_path.parent/"approved-build-candidate.json",
            "historical-producer-physical-root")
    expected_roles={
        **{"dist/"+row["path"]:(row["kind"],row["sizeBytes"],row["sha256"]) for row in m["artifacts"]},
        "dist/artifact-manifest.json":("artifact-manifest",len(manifest),pin(manifest)["sha256"]),
    }
    roles={}
    for row in producer["artifacts"]:
        path=row["path"]
        require(path not in roles and (path in expected_roles or path=="producer/raw-solace-wasm.wasm"),
                "historical-producer-role-path")
        if path in expected_roles:
            require((row["kind"],row["sizeBytes"],row["sha256"])==expected_roles[path],"producer-distribution-role")
        else:
            require(row["kind"]=="raw-rust-wasm","producer-raw-kind")
        raw=exact(producer_path.parent/path,{"bytes":row["sizeBytes"],"sha256":row["sha256"]},128*1024*1024)
        if path=="producer/raw-solace-wasm.wasm":require(raw[:8]==b"\x00asm\x01\x00\x00\x00","producer-raw-magic")
        roles[path]={"kind":row["kind"],**pin(raw)}
    require(set(roles)==set(expected_roles)|{"producer/raw-solace-wasm.wasm"} and len(roles)==expected["actualArtifactRoles"]==8
            and len(served_roles)==7,"physical-producer-role-count")
    build_logs={}
    require([step["log"] for step in producer["steps"]]==["cargo-build.log","wasm-bindgen.log"],"producer-log-roles")
    for step in producer["steps"]:
        raw=regular(producer_path.parent/step["log"],1024*1024)
        require(step["exitCode"]==0 and pin(raw)["sha256"]==step["logSha256"],"producer-build-log-pin")
        build_logs[step["log"]]=pin(raw)
    # Historical actual archive identities are not rebuilt or redistributed.
    locked=tomllib.loads(git("show",HISTORICAL+":Cargo.lock").decode())["package"]
    records={(r["name"],r["version"]):r["checksum"] for r in locked if "checksum" in r}
    actual_archives=producer["lockedArchives"]
    require(len(actual_archives)==expected["actualLockedArchives"]==20,"historical-archive-count")
    actual_cache=producer_path.parent/"cargo-home/registry/cache"
    for row in actual_archives:
        require(records.get((row["name"],row["version"]))==row["sha256"],"historical-lock-archive")
        files=list(actual_cache.glob("*/"+row["name"]+"-"+row["version"]+".crate"))
        require(len(files)==1,"historical-physical-archive")
        exact(files[0],{"bytes":row["sizeBytes"],"sha256":row["sha256"]},64*1024*1024)
    identity={"historicalSource":HISTORICAL,"historicalTree":HISTORICAL_TREE,"pair":expected["pair"],
              "producerReceipt":pin(producer_raw),"approved":pin(approved_raw),"manifest":pin(manifest),
              "producerRoles":roles,"servedRoles":served_roles,"actualProducerBuildLogs":build_logs,
              "historicalLockedArchives":actual_archives,"independentStatic":verification}
    return approved,served,identity


def native_identity(native_root,bank):
    expected=bank["basis"]["actualStageAReference"]
    proc_raw=exact(native_root/"procedure-receipt.json",expected["procedure"],262144)
    proc=json.loads(proc_raw)
    nroot=native_root/"native-cases"
    native_raw=exact(nroot/"receipt.json",expected["native"],262144)
    n=json.loads(native_raw)
    require(proc["status"]==n["status"]=="Pass" and proc["sourceBefore"]==proc["sourceAfter"]
            and proc["sourceBefore"]["revision"]==STAGE_A and proc["sourceBefore"]["tree"]==STAGE_A_TREE
            and proc["actualNativeReceipt"]==expected["native"],"native-actual-reference")
    for path,want in proc["sourceBefore"]["pins"].items():
        require(pin(git("show",STAGE_A+":"+path))==want,"native-measured-source-pin")
    refs={};raw_pins={}
    def observe(record):
        name=record["id"]
        require(re.fullmatch(r"[0-9]+-[0-9]+",name) is not None,"native-log-role")
        stdout=exact(nroot/(name+".stdout.json"),record["stdout"])
        exact(nroot/(name+".stderr"),record["stderr"])
        for mode in MODES:
            exact(nroot/("case-"+str(record["seed"]))/(mode+".json"),record["inputPins"][mode],8192)
        raw_pins[name]={"stdout":record["stdout"],"stderr":record["stderr"],"inputs":record["inputPins"]}
        return json.loads(stdout)
    for case in n["cases"]:
        require(case["comparison"]["status"]=="Pass","native-baseline-case")
        refs[str(case["seed"])]=observe(case["actual"])
    s=n["shrink"];require(s["syntheticCopyOnly"] and s["result"]["minimalGroups"]==["append"],"native-minimized-reference")
    observe(s["originalActual"])
    for attempt in s["replayLogs"]:
        if "actual" in attempt:observe(attempt["actual"])
    refs["reduced-1"]=observe(s["finalActual"])
    require(len(raw_pins)==13 and len(refs)==9,"native-reference-inventory")
    return refs,{"procedure":pin(proc_raw),"nativeReceipt":pin(native_raw),"rawInvocationPins":raw_pins},n


def command_inputs(native_root,native_receipt,bank,out):
    F=load_module("qa025_browser_frames",HERE/"property-browser-frames.py")
    served={};plans=[];record={}
    generated=out/"generated-frames";generated.mkdir()
    for row in [*bank["cases"],bank["reducedSeed1"]]:
        seed=row["seed"]; reduced="frame" in row; name=("reduced-" if reduced else "")+str(seed)
        native_record=(native_receipt["shrink"]["finalActual"] if reduced else next(x["actual"] for x in native_receipt["cases"] if x["seed"]==seed))
        inputs={}
        for mode in MODES:
            raw=exact(native_root/"native-cases"/("case-"+str(seed))/(mode+".json"),native_record["inputPins"][mode],8192)
            path="/input/"+name+"/"+mode+".json"
            served[path]=(raw,"application/json");inputs[mode]={"path":path,**pin(raw)}
        expected={"append-mark":row["frame"]} if reduced else row["frames"]
        frames=F.frames_for(seed,reduced=reduced);require(list(frames)==list(expected),"frame-stage-order")
        frame_pins=[];case_dir=generated/name;case_dir.mkdir()
        for stage,raw in frames.items():
            require({**pin(raw),"hex":raw.hex()}==expected[stage],"independent-exact-frame")
            (case_dir/(stage+".bin")).write_bytes(raw)
            path="/frame/"+name+"/"+stage+".bin";served[path]=(raw,"application/octet-stream")
            frame_pins.append({"stage":stage,"path":path,**pin(raw)})
            record[name+"/"+stage]=pin(raw)
        plans.append({"seed":seed,"reduced":reduced,"inputs":inputs,"frames":frame_pins})
    require(len(plans)==9 and len(record)==49,"finite-browser-inputs")
    return plans,served,record


def actual_bytes(value):
    raw_hex=value["hex"]
    require(type(raw_hex) is str and len(raw_hex)<=16384 and len(raw_hex)%2==0 and re.fullmatch(r"[0-9a-f]*",raw_hex) is not None,"actual-raw-hex")
    raw=bytes.fromhex(raw_hex)
    require(pin(raw)=={"bytes":value["bytes"],"sha256":value["sha256"]},"actual-raw-digest")
    return raw


def model_expected(original,case,stage,reduced):
    key={"initial":"base","insert-group-and-paragraph":"inserted","move-group":"moved",
         "append-mark":"edited","reject-late-invalid-scalar":"edited","reject-late-duplicate-id":"edited",
         "reject-stale-original-context":"edited","fresh-import-canonical":"edited"}[stage]
    template=original["checkpoints"]["models"]["base" if reduced else key]
    model=json.loads(json.dumps(template))
    substitution={"case.p1Text":case["p1Text"],"case.editedP1Text":case["editedP1Text"],"case.p3":case["p3"]}
    model["text"]={k:substitution.get(v,v) for k,v in model["text"].items()}
    if reduced and stage!="initial":
        model["text"]["P1"]=case["editedP1Text"];model["marks"]["P1"]=[{"startByte":0,"endByte":1,"marks":["bold"]}]
    rows=[];todo=list(reversed(case["rootChildIds"]))
    while todo:
        id=todo.pop();require(len(rows)<12,"finite-independent-tree")
        children=model["children"].get(id,[]);level=model["headingLevels"].get(id)
        row={"blockId":id,"childIds":children,"properties":{"level":level} if level is not None else {},
             "type":"group" if id in model["children"] else "heading" if level is not None else "paragraph"}
        if row["type"]!="group":row.update(text=model["text"][id],markRuns=model["marks"][id])
        rows.append(row);todo.extend(reversed(children))
    require(sorted(x["blockId"] for x in rows)==sorted(model["ids"]),"independent-model-membership")
    return {"documentId":f"qa025-native-{case['seed']}","rootChildIds":case["rootChildIds"],"blocks":rows}


def compare_capture(actual,native,expected,revision,fresh,label):
    raw=actual_bytes(actual["canonical"])
    require(raw.hex()==native["canonicalHex"] and json.loads(raw)==native["document"],label+"-native-canonical")
    require(actual["tree"]==expected and all(json.loads(raw)[k]==v for k,v in expected.items()),label+"-independent-tree")
    ctx=actual["context"]
    require(ctx["documentId"]==expected["documentId"] and ctx["revision"]==ctx["baseRevision"]==str(revision)
            and ctx["schemaId"]=="solace.review-core" and ctx["schemaVersion"]==1 and
            ctx["validationProfile"]=="core-validation-v1" and ctx["segmentationProfile"]=="uax29-17.0.0-default-egc"
            and actual["sameLineage"] is (not fresh),label+"-current-context")
    return raw


def known_preview(summary):
    return summary["outcome"]=="validated-compatible" and summary["coverage"]=="complete" and summary["hostAdmission"]=="known-pending" and summary["diagnostic"] is None


def compare_patch(result,case,stage,base,revision,label):
    p=result["decoded"];raw=actual_bytes(result["actualPatch"])
    require(raw[:4]==b"SCP1" and len(raw)>=12 and int.from_bytes(raw[8:12],"little")==len(raw),label+"-raw-compact")
    require(result["kind"]=="accepted" and result["projection"]=="compact" and p["kind"]=="changed" and
            p["context"]==result["context"] and p["context"]["baseRevision"]==str(base) and p["context"]["revision"]==str(revision)
            and not p["rootListChanged"],label+"-accepted-compact-context")
    records=p["records"]
    if stage=="insert-group-and-paragraph":
        require(p["affectedIds"]==["G3","G1","P3"] and len(records)==2 and
          [(r["kind"],r["id"],r["parent"],r["index"],r["block"]["type"],r["block"]["text"],r["block"]["markRuns"]) for r in records]==
          [("Insert","G3","G1",1,"group","",[]),("Insert","P3","G3",0,"paragraph",case["p3"],[])]
          and all(r["block"]["headingLevel"]==0 for r in records) and p["selection"]=={"kind":"unrequested"},label+"-ordered-inserts")
    elif stage=="move-group":
        require(p["affectedIds"]==["G3","G1","G2"] and records==[{"kind":"Move","id":"G3","oldParent":"G1","oldIndex":1,"newParent":"G2","newIndex":1}]
                and p["selection"]=={"kind":"unrequested"},label+"-actual-move")
    else:
        end=case["p1Length"][0]
        require(p["affectedIds"]==["P1"] and len(records)==2 and records[0]=={"kind":"TextSplice","id":"P1","startByte":end,"endByte":end,"insertedText":case["suffix"],"markAdjustments":[]}
                and records[1]=={"kind":"MarkRuns","id":"P1","adjustment":{"startByte":0,"endByte":1,"runs":[{"startByte":0,"endByte":1,"marks":["bold"]}]}},label+"-ordered-text-mark")
        selection=p["selection"];e=selection["endpoint"]
        require(selection["kind"]=="mapped-caret" and e["blockId"]=="P1" and e["affinity"]=="after" and not e["adjusted"]
                and [e["utf8Byte"],e["utf16CodeUnit"],e["graphemeOrdinal"]]==case["selection"]["mapped"]
                and e["lastMechanicalByte"]==case["selection"]["mapped"][0],label+"-actual-mapped-caret")
    return pin(raw)


def compare_observations(actual,refs,plans,original):
    require(actual["schema"]=="qa025-ordinary-abi5-browser-observation-v1" and len(actual["cases"])==len(plans)==9,
            "actual-case-inventory")
    expected_stages=original["checkpoints"]["stages"]
    results=[];compare_count=0;patch_pins={}
    for row,plan in zip(actual["cases"],plans):
        seed=plan["seed"];reduced=plan["reduced"];name=("reduced-" if reduced else "")+str(seed);label="case-"+name
        require(row["seed"]==seed and row["reduced"] is reduced,label+"-identity")
        case=next(c for c in original["cases"] if c["seed"]==seed)
        native=refs[name];native_rows={r["stage"]:r for r in native["rows"]}
        stages=["initial",*[p["stage"] for p in plan["frames"]],"fresh-import-canonical"]
        require([x["stage"] for x in row["rows"]]==stages,label+"-stage-order")
        for mode in MODES:
            d=actual_bytes(row["inputs"][mode]);require(pin(d)=={k:plan["inputs"][mode][k] for k in ("bytes","sha256")},label+"-input-pin")
            require(row["sourcePreserved"][mode] is True,label+"-input-preserved")
        initial_admission=row["initialAdmission"]
        require(known_preview(initial_admission["preview"]) and initial_admission["pendingBeforeAccept"] and
                (initial_admission["liveBefore"],initial_admission["liveAfter"])==(0,1),label+"-initial-admission")
        alt=row["alternate"]
        require(known_preview(alt["preview"]) and alt["pendingBeforeAccept"] and (alt["liveBefore"],alt["liveAfter"])==(1,2)
                and alt["actual"]["sameLineage"] is False and alt["actual"]["context"]["revision"]=="0"
                and actual_bytes(alt["actual"]["canonical"]).hex()==native_rows["initial"]["after"]["canonicalHex"],label+"-alternate")
        for control,reason in [("unsupportedVersion","unsupported-format-version"),("unknownShape","unsupported-format-field")]:
            n=row[control];p=n["preview"];d=p["diagnostic"]
            require(p["outcome"]=="rejected-unsupported" and p["hostAdmission"]=="not-admitted" and not n["pending"]
                    and (n["liveBefore"],n["liveAfter"])==(1,1) and d["code"]=="portable-rejected"
                    and d["class"]=="schema-mismatch" and d["reason"]==reason and d["profile"]=="portable-format-v1",label+"-"+control)
        previous=None
        for current in row["rows"]:
            stage=current["stage"];where=label+"-"+stage
            is_fresh=stage=="fresh-import-canonical";nr=native_rows[stage]
            rev=nr["after"]["revision"]
            if previous is not None:require(current["before"]==previous["after"],where+"-before-continuity")
            expected=model_expected(original,case,stage,reduced)
            data=compare_capture(current["after"],nr["after"],expected,rev,is_fresh,where)
            compare_count+=1
            if stage=="initial":
                require(current["after"]["context"]["stamp"]=="1",where+"-origin-stamp")
            elif is_fresh:
                result=current["result"]
                require(result["kind"]=="fresh-import" and known_preview(result["preview"]) and result["pendingBeforeAccept"]
                        and result["originalPreserved"] and (result["liveBefore"],result["liveAfter"])==(1,2)
                        and current["after"]["context"]["stamp"]!="1" and current["before"]["canonical"]==current["after"]["canonical"],
                        where+"-fresh-reimport")
            else:
                frame=next(r for r in plan["frames"] if r["stage"]==stage)
                require(pin(actual_bytes(current["frame"]))=={k:frame[k] for k in ("bytes","sha256")},where+"-frame-pin")
                require(actual_bytes(current["before"]["canonical"]).hex()==nr["before"]["canonicalHex"],where+"-native-before")
                if stage.startswith("reject-"):
                    refusal=next(s["refusal"] for s in expected_stages if s["id"]==stage)
                    d=current["result"]["diagnostic"]
                    want={"code":"dispatch-rejected","phase":"core","class":refusal["class"],"reason":refusal["reason"],"profile":"core-validation-v1"}
                    if refusal["operationIndex"] is not None:want["operationIndex"]=refusal["operationIndex"]
                    require(current["result"]["kind"]=="refused" and d==want and current["before"]==current["after"],where+"-atomic-refusal")
                else:
                    patch_pins[name+"/"+stage]=compare_patch(current["result"],case,stage,rev-1,rev,where)
            previous=current
        expected_live=[0,1,1]+[1]*len(plan["frames"])+[2,1,0,0]
        require(row["live"]==expected_live and row["teardown"]=={"kind":"closed","live":0},label+"-teardown")
        results.append({"seed":seed,"reduced":reduced,"rows":len(row["rows"]),"actualCanonical":pin(data),"status":"Pass"})
    require(compare_count==8*8+3 and len(patch_pins)==8*3+1,"matched-common-count")
    return {"cases":results,"matchedRows":compare_count,"actualCompactPatches":patch_pins,
            "history":"Not run in ordinary ABI5; native Stage A history is distinct."}


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    for flag in ("artifact-root","approved-record","producer-receipt","native-stage-a","browser-executable","receipt-dir"):
        parser.add_argument("--"+flag,required=True,type=Path)
    parser.add_argument("--expected-source",required=True);parser.add_argument("--current-main",required=True)
    args=parser.parse_args();out=args.receipt_dir.absolute()
    require(out==out.resolve() and not out.is_relative_to(ROOT),"fresh-external-output")
    for value in (args.artifact_root,args.native_stage_a,args.browser_executable,args.approved_record,args.producer_receipt):
        p=value.resolve();require(not out.is_relative_to(p) and not p.is_relative_to(out),"output-input-overlap")
    out.mkdir()
    receipt={"schema":"qa025-ordinary-abi5-property-receipt-v1","actualStatus":"Not run","browserExecuted":False,
             "scope":"Separately actual original synthetic ordinary ABI5 common edit/codec and reduced replay; no history API or producer relabel."}
    status,exit_code="Not run",4
    try:
        require(__debug__,"optimized-python-refused")
        bank_raw=regular(HERE/"property-browser-oracle-v1.json",65536)
        require(pin(bank_raw)=={"bytes":36918,"sha256":BANK_SHA},"independent-browser-bank")
        bank=json.loads(bank_raw)
        require(bank["status"]=="Not run" and len(bank["cases"])==8 and
                sum(len(row["frames"]) for row in bank["cases"])+1==49 and
                bank["frameEncoding"]["frames49"]=="8 seeds ×6 and one minimal independent append-mark base0.","independent-frame-plan")
        original=json.loads(exact(HERE/"property-corpus.json",bank["basis"]["originalBank"],65536))
        before=source_identity(args.expected_source,args.current_main,bank)
        root=args.artifact_root.resolve();approved_path=args.approved_record.resolve();producer_path=args.producer_receipt.resolve()
        approved,served,artifacts=artifact_identity(root,approved_path,producer_path,bank)
        native_root=args.native_stage_a.resolve();refs,native,native_receipt=native_identity(native_root,bank)
        plans,input_routes,frames=command_inputs(native_root,native_receipt,bank,out)
        served.update(input_routes);served["/"]=(HTML,"text/html; charset=utf-8")
        served["/fixture.mjs"]=(regular(HERE/"property-browser-fixture.mjs",65536),"text/javascript")
        browser=args.browser_executable.resolve()
        require(pin(regular(browser,512*1024*1024))["sha256"]==BROWSER_SHA and
                importlib.metadata.version("playwright")=="1.62.0","verified-browser-prerequisite")
        receipt.update(sourceBefore=before,artifact=artifacts,nativeReference=native,originalBank=bank["basis"]["originalBank"],
                       browserBank=pin(bank_raw),frames=frames,caseInputPins=plans,browserSha256=BROWSER_SHA,playwrightVersion="1.62.0")
        requested=[]
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path not in served:self.send_error(404);return
                data,mime=served[self.path];requested.append(self.path)
                self.send_response(200);self.send_header("Content-Type",mime);self.send_header("Content-Length",str(len(data)))
                self.send_header("Cache-Control","no-store");self.send_header("Cross-Origin-Opener-Policy","same-origin")
                self.send_header("Cross-Origin-Embedder-Policy","require-corp");self.end_headers();self.wfile.write(data)
        home,cache=out/"home",out/"xdg-cache";home.mkdir();cache.mkdir()
        os.environ.update(HOME=str(home),XDG_CACHE_HOME=str(cache))
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{server.server_address[1]}"
        console,errors,requests=[],[],[]
        try:
            from playwright.sync_api import sync_playwright
            with sync_playwright() as pw:
                loaded=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
                try:
                    command=loaded.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(loaded.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in command),"actual-sandbox-version")
                    receipt.update(browserExecuted=True,browserVersion=loaded.version,sandboxActualArgsVerified=True)
                    status,exit_code="Fail",1
                    context=loaded.new_context()
                    def local(url):
                        return (url.startswith(origin+"/") and url[len(origin):] in served) or url.startswith("blob:"+origin+"/")
                    try:
                        context.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=context.new_page()
                        page.on("pageerror",lambda error:errors.append(type(error).__name__))
                        page.on("console",lambda message:console.append(message.type))
                        page.on("request",lambda request:requests.append(request.url))
                        page.goto(origin+"/",wait_until="load",timeout=60000)
                        page.wait_for_function("typeof window.runPropertyBrowser === 'function'",timeout=30000)
                        try:actual=page.evaluate("arg=>window.runPropertyBrowser(arg)",{"approved":approved,"cases":plans})
                        except Exception:
                            partial=page.evaluate("()=>window.propertyTracePartial??null")
                            if partial is not None:
                                data=canonical(partial);require(len(data)<=2*1024*1024,"partial-observation-extent")
                                (out/"actual-partial.json").write_bytes(data);receipt["actualPartial"]=pin(data)
                            raise
                        actual_raw=canonical(actual);require(0<len(actual_raw)<=2*1024*1024,"actual-observation-extent")
                        (out/"actual-browser.json").write_bytes(actual_raw);receipt["actualBrowser"]=pin(actual_raw)
                        receipt.update(allRequestsLocal=all(local(x) for x in requests),actualLocalRoutes=sorted(set(requested)),
                                       actualRequestCount=len(requests),pageErrorCount=len(errors),consoleCount=len(console))
                        require(requests and receipt["allRequestsLocal"] and not errors and not console,"browser-local-runtime-errors")
                        receipt["comparison"]=compare_observations(actual,refs,plans,original)
                    finally:context.close()
                finally:loaded.close()
        finally:server.shutdown();server.server_close();thread.join(timeout=5)
        after=source_identity(args.expected_source,args.current_main,bank)
        require(before==after and artifact_identity(root,approved_path,producer_path,bank)[2]==artifacts and
                native_identity(native_root,bank)[1]==native,"source-artifact-native-reference-changed")
        for name,want in frames.items():require(pin(regular(out/"generated-frames"/(name+".bin"),2048))==want,"generated-frame-changed")
        receipt["sourceAfter"]=after;receipt["allSourceArtifactInputsUnchanged"]=True
        status,exit_code="Pass",0
    except Exception as error:
        receipt["failureCode"]=str(error) if isinstance(error,Refusal) else "browser-observation-failed" if status=="Fail" else "browser-prerequisite-unavailable"
        receipt["observedFailureType"]=type(error).__name__
        (out/"private-diagnostic.txt").write_text(str(error)[:16384],encoding="utf-8")
    receipt["actualStatus"]=status
    (out/"browser-receipt.json").write_bytes(canonical(receipt))
    print(status,receipt.get("failureCode","ordinary-common-profile"))
    return exit_code


if __name__=="__main__":raise SystemExit(main())
