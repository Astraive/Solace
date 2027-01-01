"""WASM003 independent metadata/byte verifier; no product build or runtime acceptance.

Caller supplies independently approved expected record, not self-declared
manifest from the distribution. This local verifier checks exact identities
and bounded files; actual runtime module metadata/open/read remain separate.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import re
from pathlib import Path
from typing import Any
PLAN=json.loads((Path(__file__).resolve().parents[1]/"crates/solace-wasm/browser/bootstrap-contract.json").read_text())
STATIC=PLAN["staticManifest"]
PATHS=PLAN["artifactPaths"]
BUILD_KEYS=set(PLAN["buildInputKeys"])
MANIFEST_KEYS=set(STATIC)|{"buildPairId","buildInputs","artifacts"}
APPROVED_KEYS={"schema","manifestSha256","manifestSizeBytes","manifest"}
MAX_METADATA=STATIC["limits"]["metadataBytes"]
MAX_BYTES=STATIC["limits"]["initializationAggregateBinaryBytes"]
MAX_TOKEN=STATIC["limits"]["identityUtf8Bytes"]
HEX64=re.compile(r"[0-9a-f]{64}\Z")
HEX40=re.compile(r"[0-9a-f]{40}\Z")
OBS_TOOL=PLAN["expectedToolIdentity"]

class Refusal(Exception):
    """Finite classified refusal; never echo untrusted values."""
    def __init__(self,code:str):super().__init__(code);self.code=code


PARITY_FIXTURE_SCOPE = "wasm010-sealed-parity-fixture-v1"
BOUNDARY_COST_FIXTURE_SCOPE = "wasm011-boundary-cost-fixture-v1"

HISTORY_SCOPE = "wasm015-history-replay-v1"
SCOPES=("wasm003-bootstrap-v1","wasm004-handles-v1","wasm005-revisioned-dispatch-v1","wasm006-compact-patches-v1","wasm007-explicit-exchange-v1")
# Keep the existing legacy runner selection unchanged. Only explicit artifact
# tooling and independent scope matrices admit the added ordinary history.
ALL_SCOPES=SCOPES+(HISTORY_SCOPE,)
def plan_for_scope(scope: str) -> dict[str, Any]:
    # Caller selects reviewed explicit scope, never the untrusted manifest.
    if scope==SCOPES[0]:
        return PLAN
    if scope==HISTORY_SCOPE:
        static=json.loads((Path(__file__).resolve().parents[1]/"crates/solace-wasm/browser/history-contract.json").read_text())
        require(static["scope"]==HISTORY_SCOPE,"unsupported-bootstrap-family")
        return {**PLAN,"staticManifest":static,"cargoFlags":PLAN["cargoFlags"]+["--features","ordinary-history-replay"]}
    if scope in SCOPES[1:]:
        name=("handles-contract.json" if scope==SCOPES[1] else "dispatch-contract.json" if scope==SCOPES[2] else "patches-contract.json" if scope==SCOPES[3] else "exchange-contract.json")
        static=json.loads((Path(__file__).resolve().parents[1]/"crates/solace-wasm/browser"/name).read_text())
        return {**PLAN,"staticManifest":static}
    raise Refusal("unsupported-bootstrap-family")

def parity_fixture_plan() -> dict[str, Any]:
    """Explicit non-product static scope; never selectable through SCOPES."""
    static = json.loads((Path(__file__).resolve().parents[1] / "tests/browser/wasm/parity-fixture-contract.json").read_text())
    require(static["scope"] == PARITY_FIXTURE_SCOPE, "unsupported-bootstrap-family")
    return {**PLAN, "staticManifest": static, "cargoFlags": PLAN["cargoFlags"] + ["--features", "parity-verification"]}


def boundary_cost_fixture_plan() -> dict[str, Any]:
    """Explicit measurement-only scope, not selectable through SCOPES."""
    static = json.loads((Path(__file__).resolve().parents[1] / "tests/browser/wasm/boundary-cost-fixture-contract.json").read_text())
    require(static["scope"] == BOUNDARY_COST_FIXTURE_SCOPE, "unsupported-bootstrap-family")
    return {**PLAN, "staticManifest": static, "cargoFlags": PLAN["cargoFlags"] + ["--features", "boundary-cost-verification"]}



def approved_schema(plan: dict[str,Any]) -> str:
    scope=plan["staticManifest"]["scope"]
    if scope==PARITY_FIXTURE_SCOPE:return "solace.wasm-parity-fixture-approved-build.v1"
    if scope==BOUNDARY_COST_FIXTURE_SCOPE:return "solace.wasm-boundary-cost-fixture-approved-build.v1"
    if scope==HISTORY_SCOPE:return "solace.wasm-history-approved-build.v1"
    if scope==SCOPES[4]:return "solace.wasm-exchange-approved-build.v1"
    if scope==SCOPES[3]:return "solace.wasm-patches-approved-build.v1"
    if scope==SCOPES[2]:return "solace.wasm-dispatch-approved-build.v1"
    return ("solace.wasm-handles-approved-build.v1" if scope==SCOPES[1]
            else "solace.wasm-bootstrap-approved-build.v1")

def require(condition:bool,code:str)->None:
    if not condition:raise Refusal(code)

def canonical(value:Any)->bytes:
    try:
        return (json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False)+"\n").encode("utf-8")
    except (TypeError,ValueError,UnicodeEncodeError,RecursionError):
        raise Refusal("malformed-metadata") from None

def exact_json(raw:bytes,limit:int)->Any:
    require(len(raw)<=limit,"metadata-limit")
    def pairs(items:list[tuple[str,Any]])->dict[str,Any]:
        out={}
        for k,v in items:
            require(k not in out,"duplicate-metadata-key")
            out[k]=v
        return out
    def nonfinite(_:str)->Any:raise Refusal("metadata-number")
    try:
        value=json.loads(raw.decode("utf-8",errors="strict"),object_pairs_hook=pairs,parse_constant=nonfinite)
    except (UnicodeDecodeError,ValueError,RecursionError):
        raise Refusal("malformed-metadata") from None
    require(canonical(value)==raw,"noncanonical-metadata")
    return value

def positive_integer(v:Any,maximum:int)->bool:return type(v) is int and 0<v<=maximum
def sha(v:Any)->bool:return type(v) is str and HEX64.fullmatch(v) is not None
def token(v:Any)->bool:
    try:return type(v) is str and 0<len(v.encode("utf-8"))<=MAX_TOKEN
    except UnicodeEncodeError:return False

def validate_inputs(inputs:Any,plan:dict[str,Any]=PLAN)->None:
    static=plan["staticManifest"]
    require(type(inputs) is dict and set(inputs)==BUILD_KEYS,"build-input-shape")
    require(all(type(inputs[k]) is str and HEX40.fullmatch(inputs[k]) is not None for k in ("sourceRevision","sourceTree")),"source-revision")
    for key in ("cargoLockSha256","bunLockSha256","rustToolchainConfigSha256"):
        require(sha(inputs[key]),"lock-identity")
    # Exact freshly observed local tool identities, not just version prefix.
    # Other producer hosts/versions require separately reviewed scope.
    for key in ("rustcExact","cargoExact","bunExact","wasmBindgenCrate","wasmBindgenCLI","targetTriple","profile","rustcBinarySha256","cargoBinarySha256","bunBinarySha256","wasmBindgenBinarySha256","hostCcVersion","hostCcBinarySha256","targetStdTreeSha256"):
        require(canonical(inputs[key])==canonical(OBS_TOOL[key]),"toolchain-or-target-mismatch")
    require(inputs["cargoFlags"]==plan["cargoFlags"],"cargo-flags")
    require(inputs["generatorMode"]=="web" and inputs["generatorFlags"]==["--target","web","--out-name","solace_wasm"],"generator-flags")
    for key,expected in (("bootstrapScope",static["scope"]),("abiRevision",static["abiRevision"]),("wireKind",static["wireKind"]),("wireRevision",static["wireRevision"]),("actualFamilies",static["actualFamilies"])):
        require(canonical(inputs[key])==canonical(expected),"unsupported-bootstrap-family")

def validate_manifest(m:Any,plan:dict[str,Any]=PLAN)->None:
    static=plan["staticManifest"]
    require(type(m) is dict and set(m)==set(static)|{"buildPairId","buildInputs","artifacts"},"manifest-shape")
    for key,value in static.items():
        require(canonical(m[key])==canonical(value),"manifest-scope-or-version")
    validate_inputs(m["buildInputs"],plan)
    pair=hashlib.sha256(canonical(m["buildInputs"])).hexdigest()
    require(sha(m["buildPairId"]) and m["buildPairId"]==pair,"build-pair-mismatch")
    rows=m["artifacts"]
    require(type(rows) is list and len(rows)==len(PATHS),"artifact-inventory")
    keys=set();paths=set();total=0
    for row in rows:
        require(type(row) is dict and set(row)=={"kind","path","sizeBytes","sha256"},"artifact-shape")
        kind,path=row["kind"],row["path"]
        require(token(kind) and token(path),"artifact-token")
        require(kind in PATHS and path==PATHS[kind],"artifact-path-or-kind")
        require(kind not in keys and path not in paths,"duplicate-artifact")
        require(positive_integer(row["sizeBytes"],MAX_BYTES) and sha(row["sha256"]),"artifact-extent-or-digest")
        keys.add(kind);paths.add(path);total+=row["sizeBytes"]
        require(total<=MAX_BYTES,"artifact-aggregate-limit")
    require(keys==set(PATHS),"artifact-inventory")

def bounded_file(path:Path,maximum:int)->bytes:
    try:
        require(path.is_file() and not path.is_symlink(),"artifact-missing")
        require(path.stat().st_size<=maximum,"artifact-extent")
        with path.open("rb") as f: data=f.read(maximum+1)
        require(len(data)<=maximum,"artifact-extent")
        return data
    except OSError:raise Refusal("artifact-missing") from None

def safe_file(root:Path,relative:str)->Path:
    require(relative in set(PATHS.values())|{"artifact-manifest.json"},"artifact-path-or-kind")
    p=root
    for segment in relative.split("/"):
        p=p/segment;require(not p.is_symlink(),"artifact-path")
    return p

def verify(root:Path,approved_path:Path,plan:dict[str,Any]=PLAN)->dict[str,Any]:
    require(root.is_dir() and not root.is_symlink(),"artifact-root")
    require(root.resolve() not in approved_path.resolve().parents,"expected-record-not-independent")
    approved=exact_json(bounded_file(approved_path,MAX_METADATA*2),MAX_METADATA*2)
    require(type(approved) is dict and set(approved)==APPROVED_KEYS and approved["schema"]==approved_schema(plan),"expected-record-shape")
    validate_manifest(approved["manifest"],plan)
    expected=canonical(approved["manifest"])
    require(positive_integer(approved["manifestSizeBytes"],MAX_METADATA) and approved["manifestSizeBytes"]==len(expected) and
            sha(approved["manifestSha256"]) and approved["manifestSha256"]==hashlib.sha256(expected).hexdigest(),"expected-record-mismatch")
    actual=bounded_file(safe_file(root,"artifact-manifest.json"),len(expected))
    require(actual==expected,"manifest-integrity-mismatch")
    manifest=exact_json(actual,MAX_METADATA);validate_manifest(manifest,plan)
    disk={p.relative_to(root).as_posix() for p in root.rglob("*") if p.is_file() or p.is_symlink()}
    require(disk==set(PATHS.values())|{"artifact-manifest.json"},"undisclosed-artifact")
    observed=[]
    for row in manifest["artifacts"]:
        p=safe_file(root,row["path"])
        try:
            require(p.is_file(),"artifact-missing")
            require(p.stat().st_size==row["sizeBytes"],"artifact-extent")
            digest=hashlib.sha256();count=0;first=b""
            with p.open("rb") as f:
                while chunk:=f.read(1024*1024):
                    if count==0:first=chunk[:8]
                    count+=len(chunk);require(count<=row["sizeBytes"],"artifact-extent")
                    digest.update(chunk)
        except OSError:raise Refusal("artifact-missing") from None
        require(count==row["sizeBytes"] and digest.hexdigest()==row["sha256"],"artifact-integrity-mismatch")
        if row["kind"]=="wasm-module":require(first==b"\x00asm\x01\x00\x00\x00","wasm-magic")
        observed.append({"kind":row["kind"],"sizeBytes":count,"sha256":digest.hexdigest()})
    return {"scope":"static byte/metadata integrity only; no product build or runtime acceptance",
            "status":"Pass","sourceRevision":manifest["buildInputs"]["sourceRevision"],"manifestSha256":approved["manifestSha256"],
            "buildPairId":manifest["buildPairId"],"artifacts":observed,"browserRuntimeStatus":"Not run"}

def main()->int:
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--artifact-root",required=True,type=Path);p.add_argument("--approved-record",required=True,type=Path);p.add_argument("--scope",choices=ALL_SCOPES,default=SCOPES[0])
    a=p.parse_args()
    try:result=verify(a.artifact_root,a.approved_record,plan_for_scope(a.scope))
    except Refusal as e:
        print(json.dumps({"status":"Refused","class":e.code,"browserRuntimeStatus":"Not run"}));return 2
    print(json.dumps(result,sort_keys=True));return 0
if __name__=="__main__":raise SystemExit(main())
