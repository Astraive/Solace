"""Static schema and invalid artifact calibration only; no browser pass."""
from pathlib import Path
if not __debug__:raise SystemExit("optimized-python-refused")
import copy,hashlib,importlib.util,json,tempfile,os
p=Path(__file__).resolve().parents[3]/"scripts/verify-wasm-bootstrap-artifacts.py"
spec=importlib.util.spec_from_file_location("bootstrap_verifier",p);v=importlib.util.module_from_spec(spec);spec.loader.exec_module(v)
count=0
def refused(fn,code):
    global count
    try:fn()
    except v.Refusal as e:assert e.code==code,(e.code,code)
    else:raise AssertionError("expected classified refusal")
    count+=1
payloads={kind:("static-calibration-"+kind).encode() for kind in v.PATHS}
m=copy.deepcopy(v.STATIC)
m["buildInputs"]={
 "sourceRevision":"a"*40,"sourceTree":"f"*40,"cargoLockSha256":"b"*64,"bunLockSha256":"c"*64,"rustToolchainConfigSha256":"d"*64,
 **{k:v.OBS_TOOL[k] for k in ("rustcExact","cargoExact","bunExact","wasmBindgenCrate","wasmBindgenCLI","targetTriple","profile","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcVersion","hostCcBinarySha256","targetStdTreeSha256")},
 "cargoFlags":v.PLAN["cargoFlags"],
 "generatorMode":"web","generatorFlags":["--target","web","--out-name","solace_wasm"],
 "bootstrapScope":v.STATIC["scope"],"abiRevision":1,"wireKind":v.STATIC["wireKind"],"wireRevision":1,"actualFamilies":v.STATIC["actualFamilies"],
}
m["buildPairId"]=hashlib.sha256(v.canonical(m["buildInputs"])).hexdigest()
m["artifacts"]=[{"kind":kind,"path":path,"sizeBytes":len(payloads[kind]),"sha256":hashlib.sha256(payloads[kind]).hexdigest()} for kind,path in v.PATHS.items()]
v.validate_manifest(v.exact_json(v.canonical(m),v.MAX_METADATA))
print("PASS synthetic metadata shape only; no actual artifact pass")
def mutate(field,value):
    x=copy.deepcopy(m);x[field]=value;return x
def rowmut(key,value):
    x=copy.deepcopy(m);x["artifacts"][0][key]=value;return x
def inp(key,value):
    x=copy.deepcopy(m);x["buildInputs"][key]=value;x["buildPairId"]=hashlib.sha256(v.canonical(x["buildInputs"])).hexdigest();return x
refused(lambda:v.exact_json(b'{"foo":1,"foo":2}\n',v.MAX_METADATA),"duplicate-metadata-key")
refused(lambda:v.exact_json(b'{"foo":1,"f\\u006fo":2}\n',v.MAX_METADATA),"duplicate-metadata-key")
refused(lambda:v.exact_json(b'{ "a":1 }\n',v.MAX_METADATA),"noncanonical-metadata")
refused(lambda:v.exact_json(b'{"a":"\\ud800"}\n',v.MAX_METADATA),"malformed-metadata")
refused(lambda:v.exact_json(b'{"a":'+b'1'*5000+b'}\n',v.MAX_METADATA),"malformed-metadata")
refused(lambda:v.exact_json(b'{"a":NaN}\n',v.MAX_METADATA),"metadata-number")
refused(lambda:v.exact_json(b' '*(v.MAX_METADATA+1),v.MAX_METADATA),"metadata-limit")
refused(lambda:v.validate_manifest(mutate("metadataVersion",True)),"manifest-scope-or-version")
refused(lambda:v.validate_manifest(mutate("actualFamilies",["open","dispatch","explicit-snapshot","close"])),"manifest-scope-or-version")
refused(lambda:v.validate_manifest(mutate("unexpectedField",True)),"manifest-shape")
refused(lambda:v.validate_manifest(mutate("buildPairId","e"*64)),"build-pair-mismatch")
refused(lambda:v.validate_manifest(inp("wasmBindgenCLI","0.2.130")),"toolchain-or-target-mismatch")
refused(lambda:v.validate_manifest(inp("rustcExact","rustc 1.101.0 (4fe83d837 fake)")),"toolchain-or-target-mismatch")
refused(lambda:v.validate_manifest(inp("sourceRevision","fake")),"source-revision")
refused(lambda:v.validate_manifest(inp("cargoFlags",["--release"])),"cargo-flags")
refused(lambda:v.validate_manifest(inp("generatorMode","nodejs")),"generator-flags")
refused(lambda:v.validate_manifest(inp("targetTriple","wasm32-wasip1")),"toolchain-or-target-mismatch")
refused(lambda:v.validate_manifest(rowmut("path","../../private")),"artifact-path-or-kind")
refused(lambda:v.validate_manifest(rowmut("sizeBytes",True)),"artifact-extent-or-digest")
refused(lambda:v.validate_manifest(rowmut("sha256","bad")),"artifact-extent-or-digest")
refused(lambda:v.validate_manifest(mutate("artifacts",m["artifacts"][:-1])),"artifact-inventory")
x=copy.deepcopy(m);x["artifacts"][-1]=copy.deepcopy(x["artifacts"][0])
refused(lambda:v.validate_manifest(x),"duplicate-artifact")
x=copy.deepcopy(m);x["artifacts"][0]["sizeBytes"]=v.MAX_BYTES
refused(lambda:v.validate_manifest(x),"artifact-aggregate-limit")
refused(lambda:v.validate_manifest(mutate("scope","scratch-primitives-only")),"manifest-scope-or-version")
# Actual NON-WASM synthetic file negative checks; no positive artifact receipt.
with tempfile.TemporaryDirectory(prefix="bootstrap-static-negative-",dir=None) as d:
    base=Path(d);dist=base/"dist";dist.mkdir();(dist/"generated").mkdir();expected=base/"expected.json"
    raw=v.canonical(m);approved={"schema":"solace.wasm-bootstrap-approved-build.v1","manifestSha256":hashlib.sha256(raw).hexdigest(),"manifestSizeBytes":len(raw),"manifest":m}
    expected.write_bytes(v.canonical(approved));(dist/"artifact-manifest.json").write_bytes(raw)
    for kind,path in v.PATHS.items():(dist/path).write_bytes(payloads[kind])
    refused(lambda:v.verify(dist,expected),"wasm-magic")
    first=dist/v.PATHS["wasm-module"];first.write_bytes(b"X"*len(payloads["wasm-module"]))
    refused(lambda:v.verify(dist,expected),"artifact-integrity-mismatch")
    first.write_bytes(payloads["wasm-module"]);(dist/"unexpected.js").write_text("not executed")
    refused(lambda:v.verify(dist,expected),"undisclosed-artifact")
    (dist/"unexpected.js").unlink();first.unlink()
    refused(lambda:v.verify(dist,expected),"undisclosed-artifact")
    first.symlink_to(expected)
    refused(lambda:v.verify(dist,expected),"artifact-path")
    first.unlink();first.write_bytes(payloads["wasm-module"])
    inner=dist/"approved.json";inner.write_bytes(expected.read_bytes())
    refused(lambda:v.verify(dist,inner),"expected-record-not-independent")
    inner.unlink();(dist/"artifact-manifest.json").write_bytes(b"X"*len(raw))
    refused(lambda:v.verify(dist,expected),"manifest-integrity-mismatch")
print(f"PASS {count} classified static negatives; actual product build/browser Not run")
