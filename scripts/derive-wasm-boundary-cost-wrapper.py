"""Exact, bounded derivation of the measurement-only wrapper from ABI5.

The normal product template and declarations remain unchanged. The sole
specialization changes the negotiated profile/approved schema/build flags
and the qualified native initializer with its finite private drain. The
actual makeHandleBinding implementation, all byte ownership/copy, command,
capture, transfer and refusal behavior are byte-identical.
"""
import hashlib
import json
import re

WRAPPER_SHA = "06e003d239cf9de4b606bb21d8d2ce0fc97b69b7068745904ccb3df406d9a9fb"
TYPES_SHA = "2a07a98bda9030e2de943fdaef216a66ad01b5f998ecb67e90e6ec38c9003bf2"
SCOPE = "wasm011-boundary-cost-fixture-v1"
WIRE = "wasm011-boundary-cost-observation-v1"


def once(source, before, after):
    if source.count(before) != 1:
        raise RuntimeError("boundary-wrapper-substitution")
    return source.replace(before, after, 1)


def derive(wrapper: bytes, declarations: bytes, plan: dict, pair: str, source_revision: str) -> tuple[bytes, bytes]:
    if hashlib.sha256(wrapper).hexdigest() != WRAPPER_SHA or hashlib.sha256(declarations).hexdigest() != TYPES_SHA:
        raise RuntimeError("boundary-wrapper-source-identity")
    static = plan["staticManifest"]
    if (static["scope"], static["abiRevision"], static["wireKind"], static["wireRevision"]) != (SCOPE, 1, WIRE, 1):
        raise RuntimeError("boundary-wrapper-scope")
    if len(static["actualFamilies"]) != 20 or static["actualFamilies"][-1] != "measure-boundary-cost-v1" or plan["cargoFlags"][-2:] != ["--features", "boundary-cost-verification"]:
        raise RuntimeError("boundary-wrapper-scope")
    if re.fullmatch(r"[0-9a-f]{64}", pair) is None or re.fullmatch(r"[0-9a-f]{40}", source_revision) is None:
        raise RuntimeError("boundary-wrapper-pair")
    original = wrapper.decode("utf-8")
    text = original
    # The checked immutable source SHA binds these two exact anchors. Only
    # the static profile/header block is replaced; all owner methods remain.
    start = "const FAMILIES=EXCHANGE_PROFILE"
    end = "const PATHS={"
    if text.count(start) != 1 or text.count(end) != 1:
        raise RuntimeError("boundary-wrapper-substitution")
    a, b = text.index(start), text.index(end)
    if a >= b:
        raise RuntimeError("boundary-wrapper-substitution")
    compact = lambda obj: json.dumps(obj, ensure_ascii=False, separators=(",", ":"))
    text = text[:a] + "const FAMILIES=" + compact(static["actualFamilies"]) + ";\nconst STATIC=" + compact(static) + ";\n" + text[b:]
    text = once(text, 'exact(input.cargoFlags,["--locked","--offline","--release","--target","wasm32-unknown-unknown","-p","solace-wasm","--jobs","2"])',
                'exact(input.cargoFlags,' + compact(plan["cargoFlags"]) + ')')
    text = once(text, 'EXCHANGE_PROFILE?"solace.wasm-exchange-approved-build.v1"',
                'EXCHANGE_PROFILE?"solace.wasm-boundary-cost-fixture-approved-build.v1"')
    text = once(text, '''export async function initializeExchange(options){
  if(!EXCHANGE_PROFILE)return refused("unsupported-bootstrap-family");
  return initialize(options);
}''', '''export async function initializeExchange(){
  return refused("unsupported-bootstrap-family");
}''')
    text = once(text, '''    if(EXCHANGE_PROFILE){
      require(typeof glue.solace_exchange_build_metadata==="function"&&typeof glue.solace_exchange_registry==="function","module-metadata-mismatch");
      require(glue.solace_exchange_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_exchange_registry())};
    }''', '''    if(EXCHANGE_PROFILE){
      require(typeof glue.solace_boundary_cost_build_metadata==="function"&&typeof glue.solace_boundary_cost_registry==="function"&&
        typeof glue.solace_boundary_cost_measurements_v1==="function","module-metadata-mismatch");
      require(glue.solace_boundary_cost_build_metadata()===identity,"module-metadata-mismatch");
      return {kind:"ready",binding:makeHandleBinding(glue.solace_boundary_cost_registry()),
        drainMeasurements:()=>glue.solace_boundary_cost_measurements_v1()};
    }''')
    text += '''
/** Verification-only initialization, absent from ordinary emitted wrappers.
 * The actual ABI5 binding above is unchanged; no raw native keys or
 * memory are returned. Drain only finite measurement intervals. */
export async function initializeBoundaryCostFixture(options){
  return initialize(options);
}
'''
    text = once(text, "__SOLACE_HANDLE_PROFILE__", "exchange")
    text = once(text, "__SOLACE_BUILD_PAIR__", pair)
    text = once(text, "__SOLACE_SOURCE_REVISION__", source_revision)
    begin = original.index("function makeHandleBinding(registry){")
    finish = original.index("/** Intentional bootstrap boundary", begin)
    if original[begin:finish] not in text:
        raise RuntimeError("boundary-owner-implementation-changed")
    typed = once(declarations.decode("utf-8"), "export function initializeExchange(options:ExchangeInitializationOptions):Promise<ExchangeInitialization>;",
                 """// Measurement-only artifact, not a normal ABI5 initialization.
export type BoundaryCostInitialization={readonly kind:"ready";readonly binding:ExchangeBinding;readonly drainMeasurements:()=>Float64Array}|DispatchRefused;
export function initializeBoundaryCostFixture(options:ExchangeInitializationOptions):Promise<BoundaryCostInitialization>;""")
    return text.encode("utf-8"), typed.encode("utf-8")
