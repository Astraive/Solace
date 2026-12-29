// Pure local normalization against the exact tracked intentional wrapper.
// No browser invocation, generated export, external target or public injection.
import { expect, test } from "bun:test";
// Import the real intentional wrapper in a private local test module only.
// No generated product export or browser injection is added.
const wrapper = await Bun.file(new URL("../../../crates/solace-wasm/browser/bootstrap.mjs", import.meta.url)).text();
const fixtureModule = `${wrapper}\nexport { normalizeCaptureFailure, normalizeLoaderCode, normalizeNativeFailure };\n`;
type Normalized = {kind:string;diagnostic:object};
const {normalizeCaptureFailure,normalizeLoaderCode,normalizeNativeFailure} = await import(
  `data:text/javascript;base64,${Buffer.from(fixtureModule).toString("base64")}`
) as {
  normalizeCaptureFailure:(code:unknown)=>Normalized;
  normalizeLoaderCode:(code:unknown)=>Normalized;
  normalizeNativeFailure:(value:unknown,context:string)=>Normalized;
};

const EXPECTED_CORE = "core-validation-v1";
const EXPECTED_BRIDGE = "wasm-bridge-v1";
const EXACT_INTERNAL = {kind:"not-committed",diagnostic:{code:"internal-dispatch"}};
const EXACT_UNCERTAIN = {kind:"outcome-uncertain",diagnostic:{code:"dispatch-outcome-uncertain"}};
const EXACT_LOCAL_INTERNAL = {kind:"refused",diagnostic:{code:"internal-bootstrap"}};

test("actual qualified native reference frames keep distinct core and wire codes",()=>{
  // Independent literal frames verified in the native #134 private test.
  // The pure calibration does not submit or rerun a transaction.
  const rows = [
    ["dispatch-rejected|core|invalid-range|not-scalar-boundary|core-validation-v1|1||",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"core",class:"invalid-range",reason:"not-scalar-boundary",profile:EXPECTED_CORE,operationIndex:1}}],
    ["dispatch-rejected|core|stale-revision|base-revision-mismatch|core-validation-v1|||",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"core",class:"stale-revision",reason:"base-revision-mismatch",profile:EXPECTED_CORE}}],
    ["dispatch-rejected|wire|quota-rejected|limit-exceeded|core-validation-v1||batch-operations|1024",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"wire",class:"quota-rejected",reason:"limit-exceeded",profile:EXPECTED_CORE,limit:{id:"batch-operations",maximum:1024}}}],
    ["dispatch-rejected|wire|malformed-data|invalid-field-shape|wasm-bridge-v1|||",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"wire",class:"malformed-data",reason:"invalid-field-shape",profile:EXPECTED_BRIDGE}}],
    ["dispatch-rejected|projection|quota-rejected|limit-exceeded|wasm-bridge-v1||bridge-bulk-bytes|134217728",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"projection",class:"quota-rejected",reason:"limit-exceeded",profile:EXPECTED_BRIDGE,limit:{id:"bridge-bulk-bytes",maximum:134217728}}}],
    ["dispatch-rejected|projection|schema-mismatch|unsupported-bridge-projection|wasm-bridge-v1|||",
      {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"projection",class:"schema-mismatch",reason:"unsupported-bridge-projection",profile:EXPECTED_BRIDGE}}],
  ] as const;
  for(const [frame, want] of rows){
    const actual=normalizeNativeFailure(frame,"dispatch");
    expect(actual).toEqual(want);
    expect(new TextEncoder().encode(frame).byteLength).toBeLessThanOrEqual(1024);
    expect(new TextEncoder().encode(JSON.stringify(actual.diagnostic)).byteLength).toBeLessThanOrEqual(1024);
  }
});

test("codec and disposed results stay separately typed, with no operation index invented",()=>{
  const rows = [
    ["portable-rejected|schema-mismatch|unsupported-format-version|portable-format-v1",
      {kind:"refused",diagnostic:{code:"portable-rejected",class:"schema-mismatch",reason:"unsupported-format-version",profile:"portable-format-v1"}}],
    ["portable-rejected|quota-rejected|limit-exceeded|portable-format-v1|portable-identity-bytes|256",
      {kind:"refused",diagnostic:{code:"portable-rejected",class:"quota-rejected",reason:"limit-exceeded",profile:"portable-format-v1",limit:{id:"portable-identity-bytes",maximum:256}}}],
    ["portable-rejected|invalid-target|missing-block|core-validation-v1",
      {kind:"refused",diagnostic:{code:"portable-rejected",class:"invalid-target",reason:"missing-block",profile:EXPECTED_CORE}}],
    ["inspection-only",{kind:"refused",diagnostic:{code:"inspection-only"}}],
  ] as const;
  for(const [frame,want] of rows)expect(normalizeNativeFailure(frame,"open-or-read")).toEqual(want);
  const disposed={kind:"refused",diagnostic:{code:"invalid-handle",class:"invalid-target",reason:"invalid-handle",profile:EXPECTED_BRIDGE}};
  expect(normalizeNativeFailure("invalid-handle","open-or-read")).toEqual(disposed);
  expect(normalizeNativeFailure("invalid-handle","dispatch")).toEqual(disposed);
  expect(normalizeNativeFailure("live-handle-limit","open-or-read")).toEqual({
    kind:"refused",diagnostic:{code:"live-handle-limit",class:"quota-rejected",reason:"limit-exceeded",profile:EXPECTED_BRIDGE,limit:{id:"bridge-live-handles",maximum:16}},
  });
});

test("known noncommit and possible committed handoff never become success",()=>{
  expect(normalizeNativeFailure("dispatch-not-committed|","dispatch")).toEqual(EXACT_INTERNAL);
  expect(normalizeNativeFailure("dispatch-not-committed|1","dispatch")).toEqual({
    kind:"not-committed",diagnostic:{code:"internal-dispatch",operationIndex:1},
  });
  expect(normalizeNativeFailure("dispatch-outcome-uncertain","dispatch")).toEqual(EXACT_UNCERTAIN);
  // A codec/open-only outcome is not proof of failure after a dispatch
  // may have committed, even though it has a known public code.
  expect(normalizeNativeFailure("inspection-only","dispatch")).toEqual(EXACT_UNCERTAIN);
});

test("finite loader and capture classifications separate ordinary invalid input from local availability",()=>{
  expect(normalizeLoaderCode("expected-record-shape")).toEqual({kind:"refused",diagnostic:{code:"expected-record-shape"}});
  expect(normalizeLoaderCode("manifest-scope-or-version")).toEqual({kind:"refused",diagnostic:{code:"manifest-scope-or-version"}});
  expect(normalizeLoaderCode("unsupported-bootstrap-family")).toEqual({kind:"refused",diagnostic:{code:"unsupported-bootstrap-family"}});
  expect(normalizeCaptureFailure("transfer-limit")).toEqual({kind:"refused",diagnostic:{
    code:"dispatch-rejected",phase:"wire",class:"quota-rejected",reason:"limit-exceeded",profile:EXPECTED_BRIDGE,limit:{id:"bridge-command-bytes",maximum:67108864},
  }});
  expect(normalizeCaptureFailure("invalid-transfer")).toEqual({kind:"refused",diagnostic:{
    code:"dispatch-rejected",phase:"wire",class:"malformed-data",reason:"invalid-field-shape",profile:EXPECTED_BRIDGE,
  }});
  expect(normalizeCaptureFailure("internal-bootstrap")).toEqual(EXACT_INTERNAL);
});

test("inert local sentinel and structurally inconsistent local calibration do not disclose arbitrary values",()=>{
  // Pure local synthetic values only, never injected into a product call.
  const sentinel=Object.freeze({label:"fixture-internal-sentinel"});
  expect(normalizeNativeFailure(sentinel,"open-or-read")).toEqual(EXACT_LOCAL_INTERNAL);
  expect(normalizeNativeFailure(sentinel,"dispatch")).toEqual(EXACT_UNCERTAIN);
  expect(normalizeLoaderCode(sentinel)).toEqual({kind:"refused",diagnostic:{code:"initialization-failed"}});
  expect(normalizeCaptureFailure(sentinel)).toEqual(EXACT_INTERNAL);
  // Intentionally inconsistent *local calibration* records: no external
  // command or fault injection. Their actual public codes are not valid pairs.
  const controls=[
    "dispatch-rejected|core|invalid-range|fixture-internal-sentinel|core-validation-v1|1||",
    "dispatch-rejected|core|invalid-range|base-revision-mismatch|core-validation-v1|||",
    "dispatch-rejected|wire|quota-rejected|limit-exceeded|core-validation-v1||batch-operations|1025",
    "dispatch-rejected|wire|quota-rejected|limit-exceeded|core-validation-v1|1|batch-operations|1024",
    "dispatch-rejected|core|invalid-range|not-scalar-boundary|core-validation-v1|1024||",
    "dispatch-rejected|core|invalid-range|not-scalar-boundary|core-validation-v1|1\n||",
    "q".repeat(1025),
  ];
  for(const local of controls)expect(normalizeNativeFailure(local,"dispatch")).toEqual(EXACT_UNCERTAIN);
  expect(normalizeNativeFailure("portable-rejected|schema-mismatch|fixture-internal-sentinel|portable-format-v1","open-or-read")).toEqual(EXACT_LOCAL_INTERNAL);
});

test("pure finite owner vocabulary calibration preserves declared core pairs and exact limits",()=>{
  // Desk transcription from accepted PublicReason and PublicLimit owners.
  // These are representation controls, not every reason claimed reachable
  // in the current known review schema or executed in the browser.
  const reasons = [
    ["stale-revision",["base-revision-mismatch"]],
    ["malformed-data",["invalid-scalar-encoding","invalid-field-shape","duplicate-property-key"]],
    ["schema-mismatch",["unsupported-schema","unsupported-validation-profile","unknown-block-type","invalid-property","unknown-mark","incompatible-block-type","incompatible-block-properties"]],
    ["invalid-target",["wrong-document","missing-block","deleted-block","duplicate-block-id","root-misuse","invalid-parent","cycle","non-text-target","same-block","invalid-survivor","different-parent","nonadjacent-blocks"]],
    ["invalid-range",["invalid-index","invalid-offset-unit","offset-outside-text","offset-not-integer","offset-overflow","not-scalar-boundary","not-grapheme-boundary","invalid-interval","conflicting-affinity"]],
  ] as const;
  let total=0;
  for(const [category,codes] of reasons)for(const reason of codes){
    total++;
    expect(normalizeNativeFailure(
      ["dispatch-rejected","core",category,reason,EXPECTED_CORE,"","",""].join("|"),"dispatch"
    )).toEqual({kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"core",class:category,reason,profile:EXPECTED_CORE}});
  }
  expect(total).toBe(32);
  const coreLimits = [
    ["tree-depth",128],["block-count",100000],["block-text-bytes",1048576],
    ["document-text-bytes",67108864],["block-property-bytes",65536],
    ["document-property-bytes",16777216],["property-depth",32],
    ["batch-operations",1024],["batch-payload-bytes",8388608],
  ] as const;
  for(const [id, maximum] of coreLimits)expect(normalizeNativeFailure(
    ["dispatch-rejected","core","quota-rejected","limit-exceeded",EXPECTED_CORE,"",id,String(maximum)].join("|"),"dispatch"
  )).toEqual({kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"core",class:"quota-rejected",reason:"limit-exceeded",profile:EXPECTED_CORE,limit:{id,maximum}}});
  const portableLimits = [
    ["portable-envelope-bytes",134217728],["portable-identity-bytes",256],
    ["portable-features",256],["portable-mark-runs",262144],
    ["portable-json-depth",48],["portable-extension-bag-bytes",65536],
    ["portable-extension-total-bytes",8388608],
  ] as const;
  for(const [id,maximum] of portableLimits)expect(normalizeNativeFailure(
    ["portable-rejected","quota-rejected","limit-exceeded","portable-format-v1",id,String(maximum)].join("|"),"open-or-read"
  )).toEqual({kind:"refused",diagnostic:{code:"portable-rejected",class:"quota-rejected",reason:"limit-exceeded",profile:"portable-format-v1",limit:{id,maximum}}});
});

test("pure caller stage prevents an unexpected dispatched-only status from relabeling read or open",()=>{
  // No host call here. A genuine read/open has no possible transaction
  // commit and its qualified result does not carry a dispatch operation
  // position or a changed-handoff status.
  expect(normalizeNativeFailure("dispatch-outcome-uncertain","open-or-read")).toEqual(EXACT_LOCAL_INTERNAL);
  expect(normalizeNativeFailure("dispatch-not-committed|1","open-or-read")).toEqual(EXACT_LOCAL_INTERNAL);
  expect(normalizeNativeFailure("dispatch-not-committed|","open-or-read")).toEqual(EXACT_INTERNAL);
  expect(normalizeLoaderCode("q".repeat(1025))).toEqual({kind:"refused",diagnostic:{code:"initialization-failed"}});
});

test("pure finite index applicability follows actual envelope and operation owner sites",()=>{
  // Local representation calibration, not an external input/command.
  const envelopeOnly = [
    ["core","invalid-target","wrong-document",EXPECTED_CORE],
    ["core","schema-mismatch","unsupported-schema",EXPECTED_CORE],
    ["core","schema-mismatch","unsupported-validation-profile",EXPECTED_CORE],
    ["core","invalid-range","conflicting-affinity",EXPECTED_CORE],
    ["wire","invalid-target","wrong-document",EXPECTED_BRIDGE],
    ["wire","schema-mismatch","unsupported-bridge-contract",EXPECTED_BRIDGE],
    ["wire","invalid-range","invalid-offset-unit",EXPECTED_CORE],
  ] as const;
  for(const [phase,category,reason,profile] of envelopeOnly){
    expect(normalizeNativeFailure(
      ["dispatch-rejected",phase,category,reason,profile,"1","",""].join("|"),"dispatch"
    )).toEqual(EXACT_UNCERTAIN);
    expect(normalizeNativeFailure(
      ["dispatch-rejected",phase,category,reason,profile,"","",""].join("|"),"dispatch"
    )).toEqual({kind:"refused",diagnostic:{code:"dispatch-rejected",phase,class:category,reason,profile}});
  }
  const command=["dispatch-rejected","wire","schema-mismatch","unsupported-bridge-command",EXPECTED_BRIDGE];
  expect(normalizeNativeFailure([...command,"","",""].join("|"),"dispatch")).toEqual(EXACT_UNCERTAIN);
  expect(normalizeNativeFailure([...command,"0","",""].join("|"),"dispatch")).toEqual(
    {kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"wire",class:"schema-mismatch",reason:"unsupported-bridge-command",profile:EXPECTED_BRIDGE,operationIndex:0}}
  );
  // The actual wire shape reason can be either envelope or indexed body.
  for(const index of ["","1"])expect(normalizeNativeFailure(
    ["dispatch-rejected","wire","malformed-data","invalid-field-shape",EXPECTED_BRIDGE,index,"",""].join("|"),"dispatch"
  )).toEqual({kind:"refused",diagnostic:{code:"dispatch-rejected",phase:"wire",class:"malformed-data",reason:"invalid-field-shape",profile:EXPECTED_BRIDGE,...(index?{operationIndex:1}:{})}});
});
