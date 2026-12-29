"""Static scope selection contrasts, not actual artifact/runtime evidence."""
import importlib.util,hashlib
from pathlib import Path

if not __debug__:
    raise SystemExit("optimized-python-refused")

root=Path(__file__).resolve().parents[3]
spec=importlib.util.spec_from_file_location("v",root/"scripts/verify-wasm-bootstrap-artifacts.py")
v=importlib.util.module_from_spec(spec);spec.loader.exec_module(v)
def manifest(plan):
    static=plan["staticManifest"]
    inputs={**plan["expectedToolIdentity"],"sourceRevision":"a"*40,"sourceTree":"b"*40,
        "cargoLockSha256":"c"*64,"bunLockSha256":"d"*64,"rustToolchainConfigSha256":"e"*64,
        "cargoFlags":plan["cargoFlags"],"generatorMode":"web","generatorFlags":plan["generatorFlags"],
        "bootstrapScope":static["scope"],"abiRevision":static["abiRevision"],"wireKind":static["wireKind"],
        "wireRevision":static["wireRevision"],"actualFamilies":static["actualFamilies"]}
    return {**static,"buildInputs":inputs,"buildPairId":hashlib.sha256(v.canonical(inputs)).hexdigest(),
        "artifacts":[{"kind":k,"path":p,"sizeBytes":1,"sha256":"f"*64} for k,p in plan["artifactPaths"].items()]}
def refused(case,reason):
    try:case()
    except v.Refusal as e:
        assert e.code==reason,e.code;return
    raise AssertionError("wrong scope accepted")
old,new=[v.plan_for_scope(scope) for scope in v.SCOPES]
m0,m1=manifest(old),manifest(new)
assert v.approved_schema(old)!=v.approved_schema(new)
assert m0["limits"]["bootstrapLiveSessions"]==1 and m1["limits"]["bridgeLiveHandles"]==16
v.validate_manifest(m0);v.validate_manifest(m1,new)
refused(lambda:v.validate_manifest(m1),"manifest-scope-or-version")
refused(lambda:v.validate_manifest(m0,new),"manifest-scope-or-version")
refused(lambda:v.plan_for_scope("full-abi"),"unsupported-bootstrap-family")
print("PASS explicit native verifier profile shapes and three classified scope negatives; actual artifact/browser Not run")
