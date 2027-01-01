"""SDK-011 exact current accepted-source installed SDK + ordinary ABI6 history qualification.
Standalone local verification, not a registry publication or TONY integration.
"""
from __future__ import annotations
import argparse, base64, hashlib, importlib.metadata, json, os, subprocess, threading, runpy, re, tarfile, tomllib
from collections import Counter
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[1]
P=runpy.run_path(str(ROOT/"tests/browser/wasm/packaged-consumer-support.py"))
pin=P["pin"]; require=P["require"]; Refusal=P["Refusal"]
HISTORICAL_BASE="6f2a13e401f1b8efc937ec43ea9058e49f51d167"
HISTORICAL_TREE="17f7efc89e884b431f0abcd3da2a84496013b953"
ACCEPTED_SOURCE="f05cff26d74585ec1bc57f9607399b33cc2e315a"
ACCEPTED_TREE="8a3f29f07c5cb65f07fc50f9df07dd31d86dd1b9"
SCOPE="wasm015-history-replay-v1"
BANK_SHA="ad59c3c9a8ade070341056d337c218242b00bb59cafe04ac38f96360bd01b9ba"
ADMISSION_PIN={"bytes":14164,"sha256":"5c1b2d30b10d01837fd4afc24dfe941479c3fbfc5bcdf681711dd9a907c00176"}
V=P["V"]
BUN_SHA="323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA="fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
ROLES=["package.json","dist/index.js","dist/index.d.ts","dist/session.d.ts","dist/commands.d.ts","dist/changes.d.ts",
       "dist/extensions.d.ts","dist/selection.d.ts","dist/effects.d.ts","dist/document-io.d.ts","dist/history.d.ts"]
NAMES=("solace-sdk","solace-wasm-local-fixture")
PROCEDURE=("independent-expectation-v1.json","consumer.ts","history-type-negative.ts","resolve.mjs","tsconfig.json",
           "build-consumer.mjs","run-packed-headless.py","README.md","current-admission-v2.json")
PRODUCER_PROCEDURE=("tests/browser/wasm/packaged-consumer-support.py","scripts/run-scoped-preflight.py","scripts/verify-wasm-bootstrap-artifacts.py",
        "scripts/build-wasm-bootstrap.py","scripts/derive-wasm-history-wrapper.py","crates/solace-wasm/browser/bootstrap.mjs",
        "crates/solace-wasm/browser/exchange.d.mts","crates/solace-wasm/browser/history-contract.json")
ROOT_PINS=("Cargo.lock","bun.lock","rust-toolchain.toml","Cargo.toml","package.json")
GIT_ENV={"PATH":"/usr/bin:/bin","HOME":"/nonexistent","GIT_CONFIG_NOSYSTEM":"1","GIT_CONFIG_GLOBAL":"/dev/null","GIT_OPTIONAL_LOCKS":"0"}
def git(root,*args):return subprocess.check_output(["git",*args],cwd=root,env=GIT_ENV,timeout=30).decode().strip()
def dump(path,value):path.write_bytes((json.dumps(value,sort_keys=True,indent=2,ensure_ascii=False)+"\n").encode())
def read(path,maximum=16*1024*1024):return P["read_exact"](path,maximum)
def exact(raw,want):return pin(raw)=={k:want[k] for k in ("bytes","sha256")}
def finite(error):
    value=str(error)
    if value and len(value)<=100 and all(c.isascii() and (c.isalnum() or c in "-_") for c in value):return value
    match=re.search(r"Error: ([a-z][a-z0-9-]{0,100})(?:\n|$)",value)
    return match.group(1) if match else type(error).__name__

def admit_history_artifact(build,source):
    # The old ABI5 helper stays byte-exact. Explicitly select only the new
    # ordinary history plan and independently reproduce its derived wrapper.
    plan=V.plan_for_scope(SCOPE);dist=build/"dist";approved_path=build/"approved-build-candidate.json"
    proof=V.verify(dist,approved_path,plan)
    approved_raw=read(approved_path,V.MAX_METADATA*2);approved=V.exact_json(approved_raw,V.MAX_METADATA*2)
    manifest=approved["manifest"]
    require(proof["status"]=="Pass" and manifest["scope"]==SCOPE and manifest["abiRevision"]==6
        and len(manifest["actualFamilies"])==22 and all(manifest["buildInputs"][k]==v for k,v in source.items()),"history-artifact-source")
    artifacts={r["path"]:V.bounded_file(V.safe_file(dist,r["path"]),r["sizeBytes"]) for r in manifest["artifacts"]}
    artifacts["artifact-manifest.json"]=V.bounded_file(V.safe_file(dist,"artifact-manifest.json"),approved["manifestSizeBytes"])
    require(set(artifacts)==P["ARTIFACTS"],"history-artifact-inventory")
    derive=runpy.run_path(str(ROOT/"scripts/derive-wasm-history-wrapper.py"))["derive"]
    wrapper,types=derive(read(ROOT/"crates/solace-wasm/browser/bootstrap.mjs",262144),
        read(ROOT/"crates/solace-wasm/browser/exchange.d.mts",131072),plan,proof["buildPairId"],source["sourceRevision"])
    require(artifacts["solace-bootstrap.mjs"]==wrapper and artifacts["solace-bootstrap.d.mts"]==types,"history-derived-wrapper")
    for rel in ("generated/solace_wasm.js","generated/solace_wasm.d.ts"):
        raw=artifacts[rel]
        require(all(name in raw for name in (b"solace_history_build_metadata",b"solace_history_registry",b"history_control"))
            and not any(name in raw for name in (b"run_sealed_parity_fixture_v1",b"solace_boundary_cost_measurements_v1",
             b"solace_parity_fixture_build_metadata",b"solace_boundary_cost_build_metadata")),"history-generated-scope")
    producer_raw=read(build/"browser-build-receipt.json",131072);producer=json.loads(producer_raw)
    require(producer["status"]=="Pass" and producer["mode"]=="browser-artifact-build" and producer["browserRuntimeStatus"]=="Not run"
        and producer["scope"]=="actual clean emitted WASM015 ordinary explicit local history replay artifacts; browser runtime Not run"
        and all(producer[k]==v for k,v in source.items()) and producer["buildPairId"]==proof["buildPairId"]
        and producer["manifestSha256"]==proof["manifestSha256"] and producer["expectedRecordSha256"]==pin(approved_raw)["sha256"]
        and producer["independentByteCheck"]==proof,"history-producer-artifact")
    rows=producer["artifacts"];expected_rows={r["kind"]:"dist/"+r["path"] for r in manifest["artifacts"]}
    expected_rows.update({"artifact-manifest":"dist/artifact-manifest.json","raw-rust-wasm":"producer/raw-solace-wasm.wasm"})
    require(len(rows)==8 and {r["kind"]:r["path"] for r in rows}==expected_rows,"history-producer-roles")
    for row in rows:
        path=build/row["path"];require(path.resolve().is_relative_to(build.resolve()) and not path.is_symlink(),"history-producer-path")
        raw=read(path,row["sizeBytes"])
        require(pin(raw)=={"bytes":row["sizeBytes"],"sha256":row["sha256"]},"history-producer-role-pin")
        if row["path"].startswith("dist/"):require(artifacts[row["path"][5:]]==raw,"history-producer-role-content")
    require(len(producer["steps"])==2 and {row["log"] for row in producer["steps"]}=={"cargo-build.log","wasm-bindgen.log"},"history-producer-steps")
    for step in producer["steps"]:
        require(step["exitCode"]==0 and pin(read(build/step["log"],4*1024*1024))["sha256"]==step["logSha256"],"history-producer-log-pin")
    locked={(row["name"],row["version"]):row["checksum"] for row in tomllib.loads(read(ROOT/"Cargo.lock").decode())["package"] if row.get("source","").startswith("registry+")}
    archives=producer["lockedArchives"]
    require(len(archives)==len(locked)==20 and {(row["name"],row["version"]):row["sha256"] for row in archives}==locked,"history-locked-archive-records")
    for row in archives:
        matches=list((build/"cargo-home/registry/cache").glob("*/"+row["name"]+"-"+row["version"]+".crate"))
        require(len(matches)==1 and not matches[0].is_symlink() and pin(read(matches[0],row["sizeBytes"]))=={"bytes":row["sizeBytes"],"sha256":row["sha256"]},"history-locked-archive-bytes")
    result={**source,"scope":SCOPE,"buildPairId":proof["buildPairId"],"manifestSha256":proof["manifestSha256"],
        "approvedRecordSha256":pin(approved_raw)["sha256"],"producerReceipt":pin(producer_raw),"producerArtifactRows":rows,
        "lockedArchives":archives}
    return approved,result,artifacts

def admit_source(build):
    raw=read(HERE/"independent-expectation-v1.json");bank=json.loads(raw)
    basis=bank["basis"]["sdkStage2"]
    require(pin(raw)=={"bytes":48822,"sha256":BANK_SHA} and basis["revision"]==HISTORICAL_BASE and basis["tree"]==HISTORICAL_TREE
        and bank["status"]=="Not run" and len(bank["trace"])==31,"original-combined-bank")
    admission_raw=read(HERE/"current-admission-v2.json",V.MAX_METADATA*2)
    require(pin(admission_raw)==ADMISSION_PIN,"current-admission-pin")
    admission=V.exact_json(admission_raw,V.MAX_METADATA*2)
    require(set(admission)=={"schema","status","scope","acceptedSource","acceptedInputPins","historicalIndependentBank",
        "allowedConsumerAddedPaths","sdk","producer"} and admission["schema"]=="solace.sdk011-current-accepted-artifact-admission.v2"
        and admission["status"]=="Not run at consumer admission","current-admission-shape")
    require(admission["historicalIndependentBank"]=={"bytes":48822,"sha256":BANK_SHA,"priorStage2Revision":HISTORICAL_BASE,
        "priorStage2Tree":HISTORICAL_TREE,"basisPinsStillExact":16} and len(basis["pins"])==16,"historical-bank-distinct")
    source=P["source_state"](ROOT); actual_producer_source=admission["acceptedSource"]
    require(actual_producer_source=={**source,"sourceRevision":ACCEPTED_SOURCE,"sourceTree":ACCEPTED_TREE}
        and source["sourceRevision"]!=ACCEPTED_SOURCE and git(ROOT,"rev-parse",ACCEPTED_SOURCE+"^{tree}")==ACCEPTED_TREE
        and git(ROOT,"merge-base",ACCEPTED_SOURCE,"HEAD")==ACCEPTED_SOURCE,"current-accepted-source-identity")
    expected_changes=sorted("examples/headless-editor/"+name for name in PROCEDURE)
    require(admission["allowedConsumerAddedPaths"]==expected_changes and len(expected_changes)==9
        and git(ROOT,"diff","--name-status",ACCEPTED_SOURCE,"HEAD").splitlines()==["A\t"+path for path in expected_changes],
        "only-current-consumer-paths-added")
    pins=admission["acceptedInputPins"]
    required=set(PRODUCER_PROCEDURE)|set(ROOT_PINS)|set(basis["pins"])|{row["path"] for row in bank["fixture"]["inputs"].values()}
    require(len(pins)==85 and required<=set(pins),"current-accepted-input-inventory")
    for path,row in pins.items():
        candidate=Path(path);require(not candidate.is_absolute() and ".." not in candidate.parts and candidate.as_posix()==path,
            "current-input-relative-path")
        live=read(ROOT/path);accepted=subprocess.check_output(["git","show",ACCEPTED_SOURCE+":"+path],cwd=ROOT,env=GIT_ENV)
        require(pin(live)==row and accepted==live and not git(ROOT,"diff","--raw",ACCEPTED_SOURCE,"HEAD","--",path),
            "current-accepted-input-pin")
    # The independent historical bank is immutable. In this admitted current
    # revision all original source/input pins and SDK tar bytes still match.
    for path,row in basis["pins"].items():
        require(pins[path]==row,"historical-basis-bytes-preserved")
    proc={name:pin(read(HERE/name)) for name in PROCEDURE}
    for path in PRODUCER_PROCEDURE:
        proc[path]=pins[path]
    approved,producer,artifacts=admit_history_artifact(build,actual_producer_source)
    proof=admission["producer"]
    require(set(proof)=={"receipt","approvedRecord","manifest","pair","abiRevision","families","physicalRoles","lockedArchives"}
        and proof["abiRevision"]==6 and proof["families"]==22 and proof["physicalRoles"]==8 and proof["lockedArchives"]==20
        and producer["buildPairId"]==proof["pair"] and producer["producerReceipt"]==proof["receipt"]
        and pin(read(build/"approved-build-candidate.json",V.MAX_METADATA*2))==proof["approvedRecord"]
        and pin(artifacts["artifact-manifest.json"])==proof["manifest"]
        and producer["approvedRecordSha256"]==proof["approvedRecord"]["sha256"]
        and producer["manifestSha256"]==proof["manifest"]["sha256"],"exact-fresh-accepted-history-producer")
    inputs={key:read(ROOT/row["path"]) for key,row in bank["fixture"]["inputs"].items()}
    require(all(exact(inputs[k],row) for k,row in bank["fixture"]["inputs"].items()),"original-combined-fixture-input")
    inputs["bank"]=raw
    for row in bank["fixture"]["historyRows"]:
        for role in ("request","response"):
            require(exact(bytes.fromhex(row[role]["hex"]),row[role]),"independent-history-wire-pin")
    for row in bank["fixture"]["snapshots"].values():
        require(exact(bytes.fromhex(row["SPS1"]["hex"]),row["SPS1"]),"independent-snapshot-pin")
    return bank,inputs,approved,producer,artifacts,source,proc,admission

def admit_current_sdk_pack(original,headless,bank,admission):
    raw=read(original/"receipt.json");hraw=read(headless/"receipt.json");sdk=admission["sdk"]
    require(set(sdk)=={"packReceipt","headlessReceipt","archive","sha512Integrity","procedureCount","headlessProcedureCount",
        "steps","headlessSteps","physicalRoles"} and sdk["procedureCount"]==64 and sdk["headlessProcedureCount"]==8
        and sdk["steps"]==35 and sdk["headlessSteps"]==10 and sdk["physicalRoles"]==11
        and pin(raw)==sdk["packReceipt"] and pin(hraw)==sdk["headlessReceipt"],"exact-fresh-accepted-sdk-receipts")
    packed=json.loads(raw);head=json.loads(hraw)
    require(packed["status"]==head["status"]=="Pass" and packed["sourceUnchanged"] is True and head["sourceUnchanged"] is True
        and packed["installedArtifactsMatch"] is True and packed["frozenConsumerLockUnchanged"] is True
        and head["packReceipt"]=={"sizeBytes":len(raw),"sha256":sdk["packReceipt"]["sha256"]}
        and head["packProcedure"]==packed["procedure"] and head["packSource"]==packed["source"]==head["source"],"current-sdk-actual-status")
    require(packed["source"]["sourceRevision"]==head["source"]["sourceRevision"]==ACCEPTED_SOURCE
        and packed["source"]["sourceTree"]==head["source"]["sourceTree"]==ACCEPTED_TREE
        and all(packed["source"][key]==value for key,value in admission["acceptedSource"].items()),"current-sdk-actual-source")
    require(all(packed[x]=="Not run" for x in ("browserRuntime","realEngineBindingInPackedConsumer","registryPublication"))
        and all(head[x]=="Not run" for x in ("browserRuntime","realEngineBinding","registryPublication")),"recording-scope-distinct")
    require(len(packed["procedure"])==64 and len(head["procedure"])==8,"current-sdk-procedure-extents")
    for receipt,directory,count in ((packed,original,35),(head,headless,10)):
        require(len(receipt["steps"])==count,"current-sdk-step-count")
        for name,want in receipt["procedure"].items():
            observed=pin(read(ROOT/name))
            matches=observed["sha256"]==want if isinstance(want,str) else {"sizeBytes":observed["bytes"],"sha256":observed["sha256"]}==want
            require(matches and observed==admission["acceptedInputPins"].get(name)
                and not git(ROOT,"diff","--raw",ACCEPTED_SOURCE,"HEAD","--",name),"current-sdk-live-source-drift")
        for row in receipt["steps"]:
            require(row["exitCode"]==row["expectedExitCode"] and pin(read(directory/row["log"],32*1024*1024))==
               {"bytes":row["logBytes"],"sha256":row["logSha256"]},"current-sdk-actual-step-pin")
    for path,key in (("Cargo.lock","cargoLockSha256"),("bun.lock","bunLockSha256"),("rust-toolchain.toml","rustToolchainConfigSha256"),
        ("Cargo.toml","cargoManifestSha256"),("package.json","bunManifestSha256")):
        require(pin(read(ROOT/path))["sha256"]==packed["source"][key],"current-sdk-root-config-drift")
    tar=original/"pack/solace-sdk-0.0.0.tgz";tar_raw=read(tar)
    require(exact(tar_raw,bank["basis"]["sdkStage2"]["packageArchive"]) and pin(tar_raw)==sdk["archive"]==
        {"bytes":packed["archive"]["sizeBytes"],"sha256":packed["archive"]["sha256"]}
        and packed["archive"]==head["archive"] and read(headless/"pack/solace-sdk-0.0.0.tgz")==tar_raw,"current-sdk-archive")
    sri="sha512-"+base64.b64encode(hashlib.sha512(tar_raw).digest()).decode()
    require(sri==sdk["sha512Integrity"]==packed["archive"]["sha512Integrity"]==head["archive"]["sha512Integrity"],"current-sdk-integrity")
    by_role={row["path"]:{"bytes":row["sizeBytes"],"sha256":row["sha256"]} for row in packed["artifacts"]};files={}
    require(set(by_role)==set(ROLES) and len(packed["artifacts"])==len(ROLES)==11,"current-sdk-role-inventory")
    with tarfile.open(tar,"r:gz") as archive:
        for member in archive:
            require(member.isreg() and member.name.startswith("package/") and member.name[8:] in by_role
                and member.name[8:] not in files,"current-sdk-tar-role")
            stream=archive.extractfile(member);require(stream is not None,"current-sdk-tar-read")
            data=stream.read(member.size+1);role=member.name[8:]
            require(pin(data)==by_role[role],"current-sdk-tar-role-pin");files[role]=data
    require(set(files)==set(ROLES),"current-sdk-tar-complete")
    expected=P["expected_installed"](files,tar_raw)
    for mode in ("seed","frozen"):P["verify_tree"](original/("consumer-"+mode)/"node_modules/solace-sdk",expected)
    P["verify_tree"](headless/"consumer/node_modules/solace-sdk",expected)
    require(head["copiedInstallBefore"]==head["copiedInstallAfter"] and head["originalInstallBefore"]==head["originalInstallAfter"]
        and head["missingDeclaration"]["checkerExit"]==1 and head["missingDeclaration"]["strictTypeExit"]==1
        and head["missingDeclaration"]["rebuildAttempted"] is False and head["missingDeclaration"]["stillAbsent"] is True,
        "current-sdk-headless-physical-and-negative")
    return tar_raw,files,{"sourceRevision":ACCEPTED_SOURCE,"sourceTree":ACCEPTED_TREE,"packReceipt":pin(raw),"headlessReceipt":pin(hraw),
        "archive":pin(tar_raw),"integrity":sri,"unchangedProcedure":packed["procedure"],"headlessProcedure":head["procedure"],
        "freshAcceptedSourcePack":True,"consumerUsesAlreadyQualifiedTar":True}

def local_env(out,bun,node):
    out.mkdir();home=out/"home";cache=out/"cache";home.mkdir();cache.mkdir()
    return {"HOME":str(home),"XDG_CONFIG_HOME":str(home),"XDG_CACHE_HOME":str(cache),"BUN_INSTALL_CACHE_DIR":str(cache),
            "PATH":f"{bun.parent}:{node.parent}:/usr/bin:/bin","CI":"1","NO_COLOR":"1","LANG":"C.UTF-8",
            "GIT_CONFIG_NOSYSTEM":"1","GIT_CONFIG_GLOBAL":"/dev/null","GIT_OPTIONAL_LOCKS":"0"}
def mime(name):
    return "application/wasm" if name.endswith(".wasm") else "text/javascript" if name.endswith((".js",".mjs")) else "application/json" if name.endswith(".json") else "application/octet-stream"

def main():
    ap=argparse.ArgumentParser();ap.add_argument("--bun",required=True,type=Path);ap.add_argument("--node",required=True,type=Path)
    ap.add_argument("--abi6-build",required=True,type=Path);ap.add_argument("--sdk-pack-dir",required=True,type=Path);ap.add_argument("--sdk-headless-dir",required=True,type=Path)
    ap.add_argument("--browser-executable",required=True,type=Path);ap.add_argument("--receipt-dir",required=True,type=Path)
    args=ap.parse_args();out=args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT),"fresh-external-receipt")
    out.mkdir();steps=[];status="Not run";stage="preflight";browser_executed=False;result=4
    receipt={"schema":"solace.sdk011-current-packed-headless-history.v2","actualStatus":"Not run","fullTicket":"Hold pending independent/root acceptance",
       "undoRedo":{"status":"Not run"},"browserExecuted":False,"steps":steps}
    def command(label,argv,cwd,env,expected=0):
        run=subprocess.run([str(x) for x in argv],cwd=cwd,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=180)
        data=run.stdout;require(len(data)<=2**20,"local-log-extent")
        (out/(label+".log")).write_bytes(data)
        steps.append({"id":label,"command":[Path(str(argv[0])).name,*[str(x).replace(str(out),"<receipt-dir>").replace(str(ROOT),"<source>") for x in argv[1:]]],
            "exitCode":run.returncode,"expectedExitCode":expected,"log":label+".log",**pin(data)})
        require(run.returncode==expected,label+"-exit");return data
    try:
        require(__debug__,"optimized-python-refused");stage="source-artifact-preflight"
        bank,inputs,approved,producer,artifact_files,source,proc,admission=admit_source(args.abi6_build.resolve())
        sdk_tar,sdk_files,sdk_reuse=admit_current_sdk_pack(args.sdk_pack_dir.resolve(),args.sdk_headless_dir.resolve(),bank,admission)
        receipt.update(source=source,currentAcceptedSource=admission["acceptedSource"],currentAdmission=ADMISSION_PIN,
            historicalPrivateStage2SDK={"revision":HISTORICAL_BASE,"tree":HISTORICAL_TREE},procedurePins=proc,
            inputPins={k:pin(v) for k,v in inputs.items()},actualSealedHistoryProducer=producer,sdkAcceptedSourceProof=sdk_reuse,
            producerScope="Fresh actual explicit history producer at accepted source; only nine example consumer paths added, no artifact source reattribution")
        actual_producer_source=admission["acceptedSource"]
        bun=args.bun.resolve(strict=True);node=args.node.resolve(strict=True);browser=args.browser_executable.resolve(strict=True)
        require(pin(read(bun,200*1024*1024))["sha256"]==BUN_SHA,"bun-pin")
        require(pin(read(browser,400*1024*1024))["sha256"]==BROWSER_SHA and importlib.metadata.version("playwright")=="1.62.0","verified-browser")
        env=local_env(out/"root-environment",bun,node); stage="tool-identity"
        require(command("bun-revision",[bun,"--revision"],ROOT,env).strip()==b"1.5.0+9749a871a","bun-revision")
        require(command("node-version",[node,"--version"],ROOT,env).strip()==b"v24.24.0","node-version")
        receipt["tools"]={"bun":pin(read(bun,200*1024*1024)),"node":pin(read(node,200*1024*1024)),
             "browser":pin(read(browser,400*1024*1024)),"playwright":"1.62.0"}
        # Reverify the fresh accepted-source SDK and installed local proof;
        # the consumer copies its exact approved tar and packs the fresh history module.
        stage="two-local-packs";pack=out/"pack";pack.mkdir()
        (pack/"solace-sdk-0.0.0.tgz").write_bytes(sdk_tar)
        wasm_files=P["expected_package"](artifact_files);staging=out/"wasm-staging"
        P["stage_package"](staging,wasm_files)
        command("wasm-local-pack",[bun,"pm","pack","--ignore-scripts","--destination",pack],staging,local_env(out/"wasm-pack-environment",bun,node))
        sdk_meta=json.loads(sdk_files["package.json"])
        require(sdk_meta["name"]==NAMES[0] and sdk_meta["private"] is True and
           set(sdk_meta["files"])==set(ROLES)-{"package.json"} and set(sdk_meta["exports"])=={"."} and
           not any(k in sdk_meta for k in ("dependencies","devDependencies","peerDependencies","optionalDependencies")),"sdk-package-scope")
        wasm_files=P["expected_package"](artifact_files)
        files={NAMES[0]:sdk_files,NAMES[1]:wasm_files}
        archives={n:pack/(n+"-0.0.0.tgz") for n in NAMES}
        require({p.name for p in pack.iterdir()}=={x.name for x in archives.values()},"pack-output-inventory")
        expected={};receipt["packages"]={}
        for n in NAMES:
            raw=read(archives[n]); members=P["verify_tarball"](archives[n],files[n])
            expected[n]=P["expected_installed"](files[n],raw)
            receipt["packages"][n]={"archive":pin(raw),"integrity":"sha512-"+base64.b64encode(hashlib.sha512(raw).digest()).decode(),
                                   "members":members,"private":True}
        # Both packages seed a local-only lock, then another clean frozen install.
        stage="external-offline-installs";manifest=(json.dumps({"name":"solace-local-packed-headless-consumer","private":True,"type":"module",
             "dependencies":{n:"file:../pack/"+archives[n].name for n in NAMES}},indent=2)+"\n").encode()
        lock=None;receipt["consumerInstalls"]={}
        for mode in ("seed","frozen"):
            child=out/("consumer-"+mode);child.mkdir();(child/"package.json").write_bytes(manifest)
            if lock is not None:(child/"bun.lock").write_bytes(lock)
            cenv=local_env(out/(mode+"-environment"),bun,node)
            install=[bun,"install","--offline","--ignore-scripts","--save-text-lockfile"]+([] if lock is None else ["--frozen-lockfile"])
            command(mode+"-local-install",install,child,cenv)
            actual=read(child/"bun.lock",8192)
            require((child/"package.json").read_bytes()==manifest and not any(x in actual for x in (b"workspace:",b"https://",b"http://")) and
                all(receipt["packages"][n]["integrity"].encode() in actual and ("file:../pack/"+archives[n].name).encode() in actual for n in NAMES),
                "external-local-lock-scope")
            if lock is not None:require(actual==lock,"frozen-local-lock-drift")
            else:lock=actual
            modules=child/"node_modules";require(not modules.is_symlink() and {p.name for p in modules.iterdir()}==set(NAMES),"external-node-modules-inventory")
            receipt["consumerInstalls"][mode]={"lock":pin(actual),"manifest":pin(manifest),"installed":{n:P["verify_tree"](modules/n,expected[n]) for n in NAMES}}
        frozen=out/"consumer-frozen";modules=frozen/"node_modules"; cenv=local_env(out/"consumer-check-environment",bun,node)
        stage="external-entry-types-graph"
        for file in ("consumer.ts","resolve.mjs","tsconfig.json","history-type-negative.ts","build-consumer.mjs"):
            (frozen/file).write_bytes(read(HERE/file))
        resolved={"sdk":{"path":"node_modules/solace-sdk/dist/index.js","publicImport":True,"privateRefused":True},
                  "wasm":{"path":"node_modules/solace-wasm-local-fixture/dist/solace-bootstrap.mjs","publicImport":True,"privateRefused":True}}
        for name,exe,flags in (("bun",bun,["--no-install"]),("node",node,[])):
            require(json.loads(command(name+"-bare-entry",[exe,*flags,"resolve.mjs"],frozen,cenv))==resolved,"installed-public-resolution")
        receipt["entryResolution"]=resolved
        command("actual-installed-types",[bun,"check","--no-script","-p","tsconfig.json"],frozen,cenv)
        neg=command("actual-history-type-refusal",[bun,"--no-install","--check","history-type-negative.ts"],frozen,cenv,1)
        lines=neg.decode().splitlines()
        require(sum("error TS2322:" in x for x in lines)==3 and sum("error TS" in x for x in lines)==3
            and all(sum("error TS2322:" in x and term in x for x in lines)==1 for term in ('"undo"','sdk-local-history-v2','inverse')),
            "genuine-history-type-refusals")
        command("actual-external-build",[bun,"build","consumer.ts","--target=browser","--format=esm","--external","solace-sdk",
               "--external","solace-wasm-local-fixture","--outfile=consumer.mjs","--metafile=bundle-graph.json"],frozen,cenv)
        graph=json.loads(command("actual-compiler-graph",[bun,"--no-install","build-consumer.mjs"],frozen,cenv))
        receipt.update(graph=graph,compilerGraph=pin(read(frozen/"bundle-graph.json")),bundle=pin(read(frozen/"consumer.mjs")))
        # Exact installed public modules; nothing served from workspace.
        ready=read(frozen/"consumer.mjs")
        html=b'''<!doctype html><meta charset="utf-8"><script type="importmap">{"imports":{"solace-sdk":"/sdk/dist/index.js","solace-wasm-local-fixture":"/wasm/dist/solace-bootstrap.mjs"}}</script><script type="module">import {runPackedHeadless,readRunDiagnostic} from "/consumer.mjs";window.runPackedHeadless=runPackedHeadless;window.readRunDiagnostic=readRunDiagnostic;</script>'''
        served={"/":(html,"text/html"),"/consumer.mjs":(ready,"text/javascript")}
        for k,v in inputs.items():served["/input/"+k]=(v,"application/octet-stream")
        for n,prefix in zip(NAMES,("sdk","wasm"),strict=True):
            for path,raw in files[n].items():
                if path.startswith("dist/"):
                    actual=read(modules/n/path)
                    require(actual==raw,"served-installed-byte-identity")
                    served["/"+prefix+"/"+path]=(actual,mime(path))
        counts=Counter()
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_):pass
            def do_GET(self):
                if self.path not in served:self.send_error(404);return
                counts[self.path]+=1;raw,kind=served[self.path]
                self.send_response(200);self.send_header("Content-Type",kind);self.send_header("Content-Length",str(len(raw)))
                self.send_header("Cache-Control","no-store");self.end_headers();self.wfile.write(raw)
        stage="actual-local-browser"; from playwright.sync_api import sync_playwright
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler);threading.Thread(target=server.serve_forever,daemon=True).start()
        origin=f"http://127.0.0.1:{server.server_address[1]}";requests=[];errors=[];console=[]
        def local(url):return (url.startswith(origin+"/") and url[len(origin):] in served) or url.startswith("blob:"+origin+"/")
        try:
            with sync_playwright() as pw:
                launched=pw.chromium.launch(executable_path=str(browser),headless=True,chromium_sandbox=True,timeout=60000,args=["--enable-automation"])
                try:
                    browser_args=launched.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(launched.version=="156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in browser_args),"sandbox-version")
                    browser_executed=True;status="Fail";result=1;receipt.update(browserExecuted=True,sandboxActualArgsVerified=True,browserVersion=launched.version)
                    ctx=launched.new_context()
                    try:
                        ctx.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        page=ctx.new_page();page.on("request",lambda req:requests.append(req.url));page.on("pageerror",lambda e:errors.append(type(e).__name__))
                        page.on("console",lambda msg:console.append(msg.type))
                        page.goto(origin+"/",wait_until="load",timeout=60000)
                        page.wait_for_function("typeof window.runPackedHeadless === 'function'",timeout=30000)
                        try:
                            observation=page.evaluate("""async arg=>{let timer;try{return await Promise.race([window.runPackedHeadless(arg),new Promise((_,r)=>{timer=setTimeout(()=>r(Error("fixture-timeout")),30000)})]);}finally{clearTimeout(timer);}}""",
                            {"approvedRecord":approved,"inputs":{k:pin(v) for k,v in inputs.items()}})
                        except Exception as browser_error:
                            raw=str(browser_error).encode("utf-8")
                            require(len(raw)<=32768,"browser-error-extent")
                            (out/"browser-error.log").write_bytes(raw)
                            receipt["actualException"]=pin(raw)
                            try: diagnostic=page.evaluate("()=>window.readRunDiagnostic?.()??null")
                            except Exception: diagnostic=None
                            if diagnostic is not None:
                                dump(out/"actual-failure-diagnostic.json",diagnostic)
                                receipt["failureDiagnostic"]=pin(read(out/"actual-failure-diagnostic.json"))
                                receipt["failureObservation"]=diagnostic
                            raise
                        dump(out/"actual-observation.json",observation)
                        receipt.update(observation=pin(read(out/"actual-observation.json")),actualCalls=observation["finalLedger"],
                            allRequestsLocal=all(map(local,requests)),consoleCount=len(console),pageErrorCount=len(errors),servedRoutes=dict(counts))
                        require(requests and receipt["allRequestsLocal"] and not console and not errors and
                            counts["/sdk/dist/index.js"]==1 and counts["/wasm/dist/solace-bootstrap.mjs"]==1 and
                            counts["/wasm/dist/generated/solace_wasm_bg.wasm"]>0,"actual-installed-browser-routes")
                        for field,k in (("commandHex","command"),("negativeHex","lateDuplicate"),("compactHex","compact"),
                                        ("exportedHex","expected"),("freshExportHex","expected")):require(bytes.fromhex(observation[field])==inputs[k],"actual-independent-output")
                        require(len(observation["trace"])==len(bank["trace"])==31,"actual-trace-count")
                        def without_input_metadata(value):
                            if isinstance(value,list):return [without_input_metadata(x) for x in value]
                            if isinstance(value,dict):
                                if isinstance(value.get("bytes"),int) and isinstance(value.get("sha256"),str):
                                    return {"bytes":value["bytes"],"sha256":value["sha256"]}
                                return {k:without_input_metadata(x) for k,x in value.items()}
                            return value
                        for actual_stage,expected_stage in zip(observation["trace"],bank["trace"],strict=True):
                            require(all(actual_stage[k]==expected_stage[k] for k in ("id","authority","held","heldModel","streamState","ledger","eventCounts"))
                                and without_input_metadata(actual_stage["result"])==without_input_metadata(expected_stage["expected"])
                                and actual_stage.get("historyWireRow")==expected_stage.get("historyWireRow"),"actual-independent-trace-stage")
                        require(observation["acceptedRawKind"]=="opened" and observation["distinctFreshLineage"] is True,"literal-sdk-opened-new-lineage")
                        require(observation["finalLedger"]==bank["expectedFinal"]["ledger"] and observation["originalEvents"]==bank["expectedFinal"]["originalEvents"]
                            and observation["freshEvents"]==bank["expectedFinal"]["freshEvents"],"actual-combined-ledger")
                        require(len(observation["snapshots"])==5,"actual-snapshot-count")
                        data={key:bytes.fromhex(observation[field]) for field,key in (("commandHex","positive.sdp1"),("negativeHex","negative.sdp1"),
                              ("compactHex","actual.scp1"),("exportedHex","exported.json"),("freshExportHex","reexported.json"))}
                        for row,key in zip(observation["snapshots"],("A0","B1","A2","B3","B0Fresh"),strict=True):
                            expected_snapshot=bank["fixture"]["snapshots"][key];actual=bytes.fromhex(row["bytesHex"])
                            require(row["key"]==key and row["context"]["stamp"]==expected_snapshot["stamp"] and row["context"]["revision"]==expected_snapshot["revision"]
                                and exact(actual,expected_snapshot["SPS1"]) and actual==bytes.fromhex(expected_snapshot["SPS1"]["hex"]),"actual-independent-snapshot")
                            data[key+".sps1"]=actual
                        require(len(observation["historyRows"])==len(bank["fixture"]["historyRows"])==12,"actual-history-row-count")
                        for row,expected_history in zip(observation["historyRows"],bank["fixture"]["historyRows"],strict=True):
                            actual=bytes.fromhex(row["actualResponseHex"]);witness=bytes.fromhex(row["expectedRequestWitnessHex"])
                            require(row["id"]==expected_history["id"] and {"read":0,"undo":1,"redo":2,"end-typing-run":3}[row["action"]]==expected_history["action"]
                                and row["actualOwnerContext"]["revision"]==str(expected_history["baseRevision"])
                                and row["responseContext"]["baseRevision"]==str(expected_history["baseRevision"])
                                and row["responseContext"]["revision"]==str(expected_history["currentRevision"])
                                and exact(actual,expected_history["response"]) and actual==bytes.fromhex(expected_history["response"]["hex"])
                                and exact(witness,expected_history["request"]) and witness==bytes.fromhex(expected_history["request"]["hex"]),"actual-history-wire-evidence")
                            data["history-"+row["id"]+".shr1"]=actual
                        # Request bytes here are independent expected witnesses
                        # derived from actual owner context/action, not a capture
                        # of the wrapper's native import argument.
                        receipt["historyRequestWitnesses"]=[{"id":row["id"],"expectedRequest":pin(bytes.fromhex(row["expectedRequestWitnessHex"])),
                            "actualOwnerContext":row["actualOwnerContext"]} for row in observation["historyRows"]]
                        require(observation["undoRedo"]=={"status":"Pass","undoRevision":"2","redoRevision":"3","priorHeldViewsRetained":True,
                            "explicitSnapshotRequired":True,"actualTeardownClosed":True} and observation["liveAfterClose"]==0,"actual-undo-redo-cleanup")
                        receipt["undoRedo"]=observation["undoRedo"]
                        outputs=out/"outputs";outputs.mkdir()
                        for n,raw in data.items():(outputs/n).write_bytes(raw)
                        receipt["actualOutputPins"]={n:pin(raw) for n,raw in data.items()}
                    finally:
                        receipt.update(allRequestsLocal=all(map(local,requests)),consoleCount=len(console),pageErrorCount=len(errors),servedRoutes=dict(counts))
                        try:ctx.close();receipt["browserContextClosed"]=True
                        except Exception:receipt["browserContextClosed"]=False
                finally:
                    try:launched.close();receipt["browserClosed"]=True
                    except Exception:receipt["browserClosed"]=False
        finally:server.shutdown();server.server_close()
        require(receipt.get("browserContextClosed") is True and receipt.get("browserClosed") is True,"actual-browser-cleanup")
        require(P["source_state"](ROOT)==source,"source-preservation")
        require(admit_history_artifact(args.abi6_build.resolve(),actual_producer_source)[1]==producer,"artifact-preservation")
        require(admit_current_sdk_pack(args.sdk_pack_dir.resolve(),args.sdk_headless_dir.resolve(),bank,admission)[2]==sdk_reuse,"current-sdk-pack-preservation")
        require(all(P["verify_tree"](modules/n,expected[n])==receipt["consumerInstalls"]["frozen"]["installed"][n] for n in NAMES),"installed-preservation")
        require(read(frozen/"bun.lock")==lock and all(pin(read(archives[n]))==receipt["packages"][n]["archive"] for n in NAMES),"lock-archive-preservation")
        receipt.update(sourceAndInstalledPreserved=True,producerPreserved=True,currentSdkPackagePreserved=True,
                       actualScope="standalone external installed SDK + fresh same accepted-source ordinary ABI6 browser nested edit/reject/undo/redo/explicit snapshot/adopt/export/import",
                       nodeBunScope="bare installed public module and private resolution refusal (not actual WASM runtime)",
                       requestWitnessScope="Independent expected SHQ1 bytes from actual admitted owner context/action; not intercepted native input. Actual SHR1 responses retained byte-for-byte.")
        status="Pass";result=0
    except Exception as error:
        # Before execution, actual failed package/type steps are Fail, not a
        # browser execution. Artifact/unsupported prerequisite remains Not run.
        if stage not in ("preflight","source-artifact-preflight","tool-identity","actual-local-browser") and not browser_executed:status="Fail";result=1
        receipt.update(failedStage=stage,failure=finite(error),browserFailureDetail=type(error).__name__)
        if "source" in receipt:
            try:receipt["failureSourcePreserved"]=P["source_state"](ROOT)==source
            except Exception:receipt["failureSourcePreserved"]=False
            try:receipt["failureProducerPreserved"]=admit_history_artifact(args.abi6_build.resolve(),actual_producer_source)[1]==producer
            except Exception:receipt["failureProducerPreserved"]=False
        print(stage,finite(error),flush=True)
    finally:
        receipt.update(actualStatus=status,browserExecuted=browser_executed,browserRuntimeStatus=status if browser_executed else "Not run")
        dump(out/"receipt.json",receipt)
        print("SDK-011 current accepted-source standalone qualification:",status,"full issue Hold pending independent/root acceptance",flush=True)
    return result
if __name__=="__main__":raise SystemExit(main())
