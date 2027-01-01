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
plans=[v.plan_for_scope(scope) for scope in v.ALL_SCOPES]
assert len(plans)==6
manifests=[manifest(plan) for plan in plans]
assert len({v.approved_schema(plan) for plan in plans})==len(plans)
assert manifests[0]["limits"]["bootstrapLiveSessions"]==1
assert all(m["limits"]["bridgeLiveHandles"]==16 for m in manifests[1:])
assert manifests[3]["limits"]["bridgeDeltaBytes"]==16_777_216
assert manifests[4]["limits"]["bridgeBulkTransferBytes"]==134_217_728
assert manifests[4]["limits"]["bridgeChunkBytes"]==1_048_576
assert manifests[4]["limits"]["activeBulkTransfers"]==1
assert {"begin-snapshot-v1","adopt-completed-snapshot-v1","preview-import-v1","accept-known-import-v1"} <= set(manifests[4]["actualFamilies"])
assert manifests[5]["abiRevision"]==6
assert manifests[5]["limits"]["historyControlBytes"]==4096
assert manifests[5]["actualFamilies"]==manifests[4]["actualFamilies"]+["read-history-state-v1","replay-local-history-v1","end-typing-run-v1"]
assert plans[5]["cargoFlags"]==plans[4]["cargoFlags"]+["--features","ordinary-history-replay"]
assert all("--features" not in p["cargoFlags"] for p in plans[:5])
count=0
for i,plan in enumerate(plans):
    v.validate_manifest(manifests[i],plan)
    for j,other in enumerate(manifests):
        if j!=i:
            refused(lambda:v.validate_manifest(other,plan),"manifest-scope-or-version")
            count+=1
refused(lambda:v.plan_for_scope("full-abi"),"unsupported-bootstrap-family")
print(f"PASS six explicit native verifier profile shapes and {count+1} classified scope negatives; actual artifact/browser Not run")
