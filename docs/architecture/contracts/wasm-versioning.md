# WASM-002: Bridge ABI evolution and artifact pairing

**Status: proposed design, not implementation.** Review in
[WASM-002](https://github.com/Astraive/Solace/issues/63) against the
[accepted browser bridge contract](wasm-boundary.md) (WASM-001).
This decision defines compatibility and initialization policy for a
candidate browser binding, not the public package name, a shipped ABI,
supported browser/bundler range, or measured transport preference.
Follow [project versioning](../../../VERSIONING.md) and
[REL-001](https://github.com/Astraive/Solace/issues/52) for separate
release-scope and publication decisions.

## Distinguish semantic, ABI, wire and build identity

One independently built binding distribution comprises its intentional
JavaScript/TypeScript wrapper, generated glue/types and exact WASM
module and required resources. Treat the generated parts as a paired
build, not interchangeable files with matching package version labels.
The initial loader admits only exact reviewed compatibility tuples:
host's expected contract/ABI/wire, wrapper + module build pair and
artifact identities, selected initialization mode and target.
No supported tuple is asserted by this design.

Use a versioned, data-only loader manifest. The following are semantic
field names and **initial candidate revision values**, not fixed public
JS APIs or an emitted manifest. The manifest must be available before
instantiating an editable session, not discovered by attempting an edit.

| Field / identity | Meaning and proposed initial value |
| --- | --- |
| `metadataVersion` | Manifest grammar revision, positive exact integer **1**. Missing/unknown version or required field is refused, never inferred. |
| `bridgeContract`, `bridgeProfile` | Accepted semantic contract and bounded profile, both initially `wasm-bridge-v1`; distinguish engine semantics from representation compatibility. |
| `abiRevision` | Exact wrapper↔module calling/lifetime ABI revision, initial **1**. Includes approved function/argument/result and handle/buffer ownership behavior. |
| `wireKind`, `wireRevision` | Explicit selected payload representation and its exact revision, initial **1** for the selected representation. WASM-001 compares small typed operations and versioned binary framing; do not silently try another wire kind or accept both without reviewed evidence. |
| `requiredFamilies` | Bounded exact semantic set including open, dispatch, explicit snapshot and close, with their required result/diagnostic behavior. Test compatibility before a handle is created. Optional capability negotiation beyond the required baseline is [WASM-015](https://github.com/Astraive/Solace/issues/318). |
| `validationProfile`, `segmentationProfile`, `portableFormats` | Exact accepted core profile, Unicode segmentation identity and separately declared portable reader/writer formats. The binding must not infer these from ABI or package version, nor silently substitute a different profile. |
| `buildPairId`, `sourceRevision` | Exact opaque build-pair identity embedded in wrapper and module metadata, tied to the recorded source/build inputs. Rebuilding is a new candidate to qualify, not automatically the previous approved artifact. Identical labels alone are not evidence of identical bytes. |
| `toolchain` | Exact resolved Rust/Cargo compiler identities, Cargo lock and toolchain-config digests; exact wasm-bindgen crate and matching CLI revision, target, generator mode/flags, optimization, wrapper tooling and lock identities when applicable. |
| `artifacts` | Identified generated JS/glue, intentional wrapper/types and exact WASM binary/resource file sizes and SHA-256 digests; approved logical resource IDs/locations. Include generated declarations in pack verification even though types are not executable runtime code. Do not let manifest data choose an arbitrary origin or filesystem path. |
| `initializationModes` | Explicit reviewed loading mode identifiers for the paired artifact, separate from the target rows and their support evidence. |

A package or release version is distinct from all of the above. Initial
compatibility is exact-match, not "any future version from the same
major" or "anything with the same package version". Before relaxing
that rule, record a reviewed compatibility matrix and exact artifact
receipts for every additional combination. A host's installed Rust or
Bun version is irrelevant to loading verified prebuilt browser bytes;
producer toolchains belong to artifact provenance, not an end-user
installer requirement.

### Bounded metadata and identity checks

Use a strict UTF-8 JSON manifest grammar for metadata revision 1:
a proposed maximum 16,384 encoded bytes, 32 artifact entries, and
256 UTF-8 bytes for each identity/capability/resource token. Reject
malformed scalar encodings, duplicate decoded object keys, and unsafe or
nonintegral identity/version/count numbers before conversion. Validate
exact shapes, unique resource identities and known required fields
before interpretation. Unknown v1 fields/mandatory
families, unsupported metadata version, missing ABI or wire identity,
or invalid/truncated metadata fail explicitly. No recursive discovery
of private exports or unbounded allocation from a manifest declaration.
The manifest grammar is separate from portable document format and
WASM-001 per-edit diagnostic/transfer framing.

The artifact manifest is produced after building, so its file checksums
do not require a self-referential hash in the module or wrapper. Embed
the build-pair/contract/ABI/wire identity in both components and retain
the actual file digests in a separate manifest/approved artifact
record. A trusted, approved release or build record identifies the
expected tuple and manifest digest; a checksum merely declared beside
untrusted bytes is not independent provenance or authorization.
Pack/build evidence verifies the actual distributed wrapper, generated
files and module. A bundled wrapper must retain its intended identity
and record the consumer build; do not assume transformed bundle bytes
are identical to the distributed source file.

## Candidate initialization policy

Use one reviewed wrapper-owned pre-session initialization boundary.
No document handle, accepted command or partial session exists until
all required metadata/pairing/capability checks have succeeded:

1. The host chooses an explicitly approved, compatible binding
   distribution and an initialization mode within its declared scope.
   Load the bounded manifest and compare accepted metadata, contract,
   ABI, wire, profiles, required families and exact build-input identity
   to the expected tuple. Reject missing, unknown or incompatible
   identity before treating any payload as a document or command.
2. Verify the wrapper/module pair, required resource identity and exact
   size/digest against the independent expected artifact record. The
   initial module-byte loader uses a proposed **128 MiB aggregate
   maximum** for module/binary resource bytes per initialization, and an
   exact approved expected size for each resource; check measured cumulative
   length before extending buffers, not caller-declared size.
   This loader budget is distinct from editable document/command limits.
3. Compile and instantiate only the verified module using the paired
   generated glue/intentional wrapper, then confirm module-originated
   build-pair/ABI/wire metadata matches the expected manifest and
   wrapper, and that the initialization boundary supports the required
   families. Do not probe generated helper names to infer optional
   methods. A startup hook must not open a document or publish a live
   handle; only explicit admitted open may do so. If a step fails,
   dispose the unadmitted instance safely;
   do not allocate an editable handle or try a guessed second ABI.
4. Bind the selected ABI/wire/profile to that initialized instance.
   Dispatch only explicit commands for the accepted representation
   and revision; reject mismatched or unknown command/version before
   staging. Do not renegotiate by inspecting arbitrary command bytes.
   Only the existing WASM-001 open path can create a live document handle.

| Initialization path | Decision for initial candidate |
| --- | --- |
| Explicit approved resource URL, e.g. resolved by a browser bundler/host | Candidate: obtain bounded exact bytes and verify size/digest, then compile/instantiate via paired wrapper. Do not execute a resource chosen from unchecked remote metadata; missing resource or integrity mismatch fails. |
| Explicit host-provided owned module bytes matching the same artifact record | Candidate: capture stable bounded bytes, verify exact size/digest, then use the same wrapper initialization boundary. No shared mutable borrowed buffer or guessed module identity. |
| Direct generated glue/imports, direct raw export invocation, unchecked streaming instantiation, or a bare precompiled module with no verified original byte provenance | Outside initial contract. A future path requires the same integrity, identity-before-handle and compatibility evidence; do not silently fall back to it. |
| Worker, WebView, SSR, Node, synchronous startup or alternative bundler behavior | Not automatically included by a browser-path decision. Qualify each named environment/path separately before claiming support. |

These are **candidate paths**, not a statement that any browser load,
URL resolution or package install works today. Actual target/loader
conditions, CSP/resource delivery and runtime build are separately
recorded in the consumer receipt.

## Build and toolchain checklist

Record the producer's source revision, clean-tree/build procedure,
toolchain config and lock digests; exact `rustc -Vv`, `cargo -Vv`,
resolved wasm-bindgen crate and `wasm-bindgen --version` (matching
generator schema revision), target (candidate
`wasm32-unknown-unknown`), features, profile, binding target/mode and
all generating/optimizing flags. Pin optional generator wrappers and
optimizers if introduced; record Bun/TypeScript/bundler versions
for wrapper/package build where applicable. See
[FND-002](https://github.com/Astraive/Solace/issues/45).
Record generated JS/types/WASM/resource hashes, actual package/tarball
identity, expected ABI/wire manifest and actual host/browser/build
configuration separately. A generator dependency change requires a
paired rebuild and compatibility review even if the version of the
Rust core or public package does not change.

Build verification refuses missing or mismatched actual generator/lock/
artifact identity and unapproved toolchain/target combinations. Loader
verification checks the resulting artifact's recorded, approved build
tuple; it neither installs nor guesses a compiler on the consumer.
No exact producer pins or runtime version floors are selected here.

## Stable surface and evolution

The independently approved public wrapper boundary may expose the
intentional semantic operations, disciplined metadata/initialization,
and documented types/opaque lifecycle values. It does **not** expose
wasm-bindgen helper exports, generated closure tables, imported glue,
automatic `__wbindgen*`/`__wbg*` names, raw linear-memory views, offsets,
allocator/deallocator, Rust struct layout or generated method spellings
as stable public APIs. A symbol's presence in a binary does not confer
public status. Intentional future ABI export names follow the
[naming conventions](../../standards/naming-conventions.md#wasm-and-native-interfaces)
where approved. Keep generated names intact for their paired wrapper;
do not design consumer compatibility around direct calls to them.

Review any ABI evolution against the previous approved artifact tuple:

- Diff the actual WASM import/export names, function signatures and
  relevant memory/table expectations, generated wrapper and types,
  intentional exported surface and required resources. This identifies
  pairing changes, even in private generated symbols; it is not a
  product semantic compatibility verdict.
- Compare versioned command/result fixtures, validation/selection and
  portable compatibility as applicable, owned output lifetime and
  stale/dispose/refusal behavior on exact emitted candidate artifacts.
  Include independently packed consumer initialization and deliberate
  mismatch controls for each claimed loading mode and host/runtime.
- Incompatible calling signatures/lifetime semantics increment
  `abiRevision`; incompatible representation/field/discriminator/
  decoding changes increment `wireRevision` (or introduce an explicitly
  different wire kind); incompatible semantic operation/profile changes
  require a reviewed contract/profile revision. Manifest grammar changes
  increment `metadataVersion` unless explicitly reviewed under the
  existing grammar. Do not use an additive optional field to smuggle a
  mandatory new command into an unsupported host.
- Rebuild and qualify the exact paired distribution, update the
  compatibility record, release notes and recovery/migration directions
  for affected consumers. A private-generator diff is not itself a
  public break if the complete new pair passes the intended known-host
  public contract; it also cannot justify mixing generated files.
  No publication or backward-compatibility promise is authorized by
  this policy.

Use a reviewed artifact inspector/fixture harness and equivalent
independent verification; no third-party tool, service, package, workflow
or dependency is selected or installed by this decision.

## Compatibility review examples

Symbolic candidate metadata below is notation for an **approved expected
tuple**, not real file digests or an emitted artifact. In the positive
case, metadata revision 1, `wasm-bridge-v1`, ABI revision 1, selected
wire-kind K revision 1, pair A, compatible profiles/families, expected
wrapper/module digests W-A/M-A and exact approved producer toolchain
record T-A are all present. K denotes whichever candidate representation
is later selected, not a commitment to either. Both wrapper and module
report pair A and the same ABI/wire identity before opening a document.

| Host / wrapper expectation vs actual artifact | Required initial disposition and next step |
| --- | --- |
| Host/paired wrapper expects metadata 1, ABI 1, K/1, pair A; actual paired module and manifest report precisely those fields; W-A/M-A/T-A, resource and approved path match. | Eligible for initialization; after complete verification and negotiation, permit open. This is a matching metadata desk-check, not an observed browser support result. |
| Same package label, but wrapper A expects ABI 1/K1 and module B reports ABI 2/K2 (or a different wire kind). | Refuse before handle; explicit unsupported ABI/wire mismatch, no trial decoding. Select an independently accepted compatible complete wrapper/module pair; update host contract deliberately if needed. |
| Same ABI and wire version numbers but wrapper A is paired with rebuilt module B or module bytes differing from M-A. | Artifact-pair or integrity refusal, despite version-string equality. Obtain the exact approved paired build and verify its complete resource set. |
| Older host understands metadata/ABI/wire 1; module manifest is version 2 or requires a new unsupported family. | Refuse incompatible metadata/required capability before open; no inference from private generated symbols. Upgrade to an accepted host+pair or deliberately choose an older approved artifact. |
| ABI metadata absent, malformed, truncated, or unknown wire identity | Refuse missing/malformed/unsupported metadata; no assumed default to 1. Rebuild or restore complete known metadata/artifact. |
| Manifest says crate and CLI generator revisions differ, actual build input record is absent, or target/build tuple is unapproved | Build/provenance refusal; no consumer compiler installation or guessed matching by package version. Reproduce and approve a complete matching build. |
| Resource digest/size or initialization path mismatches | Refuse integrity/unsupported initialization path; fetch only the expected approved bytes/path or use an explicitly accepted alternative. Missing bytes or a browser load failure is not an ABI compatibility success. |
| Admitted K/1 instance receives command encoded as K/2 or an unknown mandatory command discriminator | Typed unsupported wire/command refusal before staging any operation; no reinterpretation or silent retarget, no new revision. Construct a fresh command only under the accepted contract. |
| Admitted ABI/wire pair receives portable envelope version 2 not in declared reader profile | Preserve CODEC-001's unsupported-format-version refusal at open/import; no partial editable handle, no assumption that ABI equality grants document-format compatibility. |

Normalize initial loader failures as explicit bounded categories,
separate from CORE-003 document edit results:

| Loader category | Required distinction |
| --- | --- |
| `invalid-metadata` | Missing, malformed or unknown metadata grammar/version. |
| `incompatible-interface` | Unsupported contract, ABI/wire revision or kind, profile, or required family. |
| `artifact-pair-mismatch` / `artifact-integrity-failed` | Wrong wrapper/module identity vs actual size/digest failure. |
| `build-provenance-mismatch` | Missing, mismatched or unapproved producer toolchain/build record. |
| `unsupported-initialization-mode` | Path or required environment outside the approved tuple. |
| `resource-unavailable` / `initialization-fault` | Fetch/resource failure vs runtime compile/link/instantiation failure. |

These are design category identifiers, not a new serialized error schema.
After successful initialization, unsupported wire revision/command in an
attempted dispatch is an explicit bridge `schema-mismatch /
unsupported-wire-revision` or `unsupported-bridge-command` refusal, not
an edit sent to the core. Give safe next step and applicable accepted
identity (not untrusted input contents, private URLs, stack traces or
credentials). All pre-session failures publish no editable handle.
After admission, preserve core/codec/bridge typed failures and explicit
uncertain-outcome policy from WASM-001. Diagnostics must obey the
appropriate bounded control/validation limits; do not classify a
network failure, unsupported browser or compiler trap as a successful
compatibility check.

Retain the reviewed metadata checklist, same-pair and skew contrast,
artifact graph and qualifications required for actual independent
consumer tests. No package/version is published, no generated WASM or
JavaScript was run, and no compatibility, initialization-runtime or
benchmark support claim follows from the examples.
