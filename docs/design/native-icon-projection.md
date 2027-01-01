# ICON-011: optional native glyph projection decision

**Status: optional native chrome design decision, not implementation or
physical-device qualification.** Track in
[ICON-011](https://github.com/Astraive/Solace/issues/73).
The two hard prerequisites
[ICON-001](https://github.com/Astraive/Solace/issues/56) and
[MOBILE-001](https://github.com/Astraive/Solace/issues/62) are
closed/completed at the reviewed source. No native glyph loader,
generated path artifact, rendering result, new runtime icon dependency,
package member/export, license or release is established here.
Native target support for this projection remains empty; all actual
native observations below are **Not run**.

## Decision and current fallback

Prefer investigating a **small generated, source-derived neutral native
path/primitive record** for an explicitly bounded four-concept mobile
chrome subset, if separately adopted and qualified later. Keep an
on-demand transport of exact original admitted source geometry as a
comparison option. Both candidates must use the same original geometry,
stable glyph ID/revision, inherited host foreground and one needed
glyph at a time. No actual native path grammar, generator, decoder,
rendering library or runtime dependency is selected or implemented.
This is an optional design direction and candidate list for later
review, not permission to add a native source edge, publish a package
or claim a platform-supported icon family.

**Current decision: labeled native controls are the required fallback.**
Do not require a glyph renderer to expose eligible native edit actions.
Until an exact native glyph path, dependency graph, original provenance,
physical target and accessibility evidence are accepted, use visible
meaningful text `Undo`, `Redo`, `Insert block` and `Remove block`
on the separately admitted native host actions. Preserve host-owned
enabled/disabled/read-only state, native accessible name, role and action
semantics; do not show an enabled control for an unqualified or
unauthorized SDK command. No new icon runtime dependency, web SVG module,
unapproved font, image or borrowed substitute is needed for this
fallback direction. Actual native control operation and VoiceOver/
TalkBack observations are not provided by this design.

The [native editing host](../architecture/mobile-host-contract.md)
keeps one checked SDK session and authoritative Rust document engine,
with distinct native surface, host chrome, lifecycle and app scope.
Icons are presentation-only, not commands, document/schema/history
state or permission. Preserve the existing
[workspace import allowlist](../architecture/decisions/workspace-boundaries.md)
and [SDK/adapters graph](../architecture/sdk-and-adapters.md).
`packages/mobile` consumes the admitted SDK interface and
`apps/mobile` composes its allowed mobile/SDK/native artifact path.
No new direct or transitive browser editor, DOM/React DOM, WebView/WASM,
Vercel UI SDK, web theme component or icon package runtime import enters
native editing. An explicitly adopted future build-time neutral data
artifact may be supplied through a separately reviewed host/boundary
decision; it is not a new allowed direct import by this document.

## Same exact action set and comparison conditions

The [original icon grammar](icon-grammar.md),
[provenance policy](icon-provenance.md) and
[design system](../standards/design-system.md) remain authoritative.
The accepted repository already contains the following exact original
source assets and their recorded scoped reviews. Read the
[canonical glyph registry](../../packages/icons/glyphs.json) and
individual source digests rather than copying/redrawing them.
They are independently authored geometric contributions, not external
icon paths, font outlines or copied assets. Existing permission/review
records establish their respective source and previously scoped
observations only; native derivative distribution, licensing, actual
native rendering and expanded target support need separate approval.
No new artwork or derivative bytes are created here.

Both concept options compare only these same four default glyphs,
all revision 1 and fixed direction (undo/redo mean editing history,
not automatic bidi navigation). Common conditions: viewBox
[0,0,24,24], unfilled outline, stroke width 2, round caps/joins,
`currentColor` source paint and uniform x/y scale. Preserve
aperture, interior clearances, optical shape distinction and intentional
intersections. The host supplies actual size/paint/position/state and
accessible meaning; non-color cues remain required. The proposed
moving/foreground contrast below uses 24dp for both paths as a
common illustrative native size, not a supported platform pixel
size, DPI or rendered comparison. Later target-specific density,
scale, smaller compact sizes and accessibility states need actual
qualification. Do not promote previous web source/board or desktop
evidence into native observations.

| Exact concept / fallback label | Original source / registry key | Revision / direction / source extent |
| --- | --- | --- |
| `undo` / Undo | [original SVG](../../packages/icons/glyphs/undo.svg), `glyphs.undo.default` | default@1, fixed, 272 B, SHA-256 `861d2ae632af4aa2411fa72ee6c2ffe07784e67f09281c740a2b73bb422419cd` |
| `redo` / Redo | [original SVG](../../packages/icons/glyphs/redo.svg), `glyphs.redo.default` | default@1, fixed, 271 B, SHA-256 `8d969a4052ce13884839f1c0930716cb9c8cf22cd862749c767341cac4dc6c36` |
| `insert-block` / Insert block | [original SVG](../../packages/icons/glyphs/insert-block.svg), `glyphs.insert-block.default` | default@1, fixed, 300 B, SHA-256 `2d66dbadae1d4a1ad68cd18ced2290764bbf00dc3f1db56388d42cef28ad9b34` |
| `remove-block` / Remove block | [original SVG](../../packages/icons/glyphs/remove-block.svg), `glyphs.remove-block.default` | default@1, fixed, 259 B, SHA-256 `62b7588ff7df3a38f1b0c5bb6d9571c2873a4dbcff77adac91aa8d18d2102146` |

All four registry records have exact
`independent-original-solace` origin, source-reviewed provenance,
author/construction, permission and reviewer record. Preserve their
full independent original source link and reviewed scope with
any future generated result. Neither the current web package export
nor a matching digest alone grants native rendering/distribution rights.
If missing, altered, withheld, unqualified or unreviewed, Hold that
individual candidate and use its named native action fallback. Maintain
[stable source naming](../standards/naming-conventions.md) and original
concept/variant/revision independent of locale-specific strings.

## Two design choices, one source of geometry

| Criterion | A: on-demand exact source geometry | B: generated native path/primitive record |
| --- | --- | --- |
| Source and selection | Admit one requested exact approved original SVG file/revision/hash at a time. Transport only the finite existing declared grammar geometry and immutable identity, never arbitrary untrusted SVG or externally fetched resources. | Deterministically derive one bounded selected record/capability from the same approved original source at reviewed build time. Supply only that glyph's versioned immutable data and exact original registry identity; no independent redrawing, generic shape catalog or whole-catalog eager load. |
| Mapping responsibility | A future lean native data-only decoder/transform must validate the admitted finite source subset, numeric extent, commands, viewport, style, path subpaths and primitives. No XML execution or arbitrary URL/style/component loading and no web SVG DOM renderer. Mapping and decode memory remain to be measured. | A future generation step must check exact input geometry/digests and emitted record grammar/bounds, preserve M/L/H/C path state, rounded rectangle and line semantics, viewport/stroke/cap/join/paint inheritance. Native host maps approved neutral data into its separately qualified platform path primitives; does not load the web SVG factory or accept unvalidated raw markup/unknown opcodes. |
| Paint and moving | Resolve exact current host foreground to native paint, same source and stroke/no-fill geometry at selected position and uniform scale. Do not bind static color or use DOM CSS inheritance. | Same explicit current host foreground input, same derived immutable geometry/identity/style and position/scale. Geometry is not regenerated merely because paint/placement changes; actual cache/load behavior must be measured. |
| Comparative extent and runtime/memory | Exact uncompressed SVG UTF-8 file length for each selected glyph below. Decode/parser/temporary strings/geometry objects and code/cache/metadata may have separate runtime and allocation footprint; none measured. | Prospective finite opcode+numeric payload extent below is illustrative only. Decoder/record headers, packaging, metadata, source identity, object memory/alignment and code size/load/caching/drawing costs still require actual measurement; no generated bytes or wire format selected. |
| Provenance and admission | Retain original committed source path, full digest, concept/variant/revision/grammar, original construction/review/permission and explicit approved target/scope. Refuse absent/mismatched/unqualified source rather than load something else. | Retain the identical original source/registry fields plus deterministic transformation/version, output digest, geometry/style equivalence and reviewer/target/scope. A generated record without original link or admitted transformation is held even if its shape looks similar. |
| Native graph and fallback | No process/browser/React DOM dependency; a future data-only implementation and actual compiled graph require separate approval. If unavailable or unsafe, named native text controls only. | Same no-browser/runtime icon dependency goal; optional neutral selected artifact needs independent source/packaging graph review. Same named native text fallback until and wherever actual native glyph qual fails. |
| Disposition | Comparison candidate, **Hold** decoder/loader/render and platform support. | Preferred bounded design direction for separate investigation because it can avoid transporting/parsing verbose SVG markup at runtime; **Hold** implementation, artifact, actual memory and native support pending exact qualification. |

Keep a single canonical original geometry registry; generated data is
a reviewed projection, not an independently editable authored native
glyph variant. Preserve exact paths and source revisions (no changed
shape or locale-dependent ID chosen from current paint), fill/stroke
rules and per-concept direction. A neutral path candidate is not an
executable renderer definition. The later generator/decoder must refuse
unsupported primitive/operand, invalid number/extent, malformed
subpath, altered provenance or unadmitted target; no automatic fallback
to a different glyph or remote source.

## Actual desk arithmetic, not native memory

The independent original expected-only bank is 13,453 bytes, SHA-256
`1b1987d13ea005e169ac4063b0859cdd4bb1e98f192091cf64d3b4172d08c0b3`.
The owner read the actual accepted four SVG/registry source files,
recomputed exact byte extents and SHA-256, and independently counted
the literal path commands/primitives and numeric operands. Every
selected source operand is exactly representable by finite
single-precision numbers in this restricted illustrative comparison.
That observation is a desk arithmetic check, not a selected numeric
wire type, conversion pipeline, generated native bytes, or proof that
any native API produces the same geometry.

For a deliberately simple **hypothetical geometric record** assume a
fixed eight-byte conceptual header per glyph (schema/style/count
indication only), one opcode byte per source path operation or primitive,
and four bytes per finite scalar operand. Use M/L/H/C counts as present
in the two path sources with moves distinguishing subpaths; the
horizontal operation requires preserved current point when mapping
to a platform path. Count one conceptual rounded-rectangle command
(x/y/width/height/single radius, equal radii for these exact sources)
and one line command (x1/y1/x2/y2) for each respective source element.
Ordered path/primitive and style semantics must be preserved exactly.
The assumed header is **not** an approved encoding or exhaustive
metadata representation; no native mapping, actual byte stream,
compression, generated file or cache was constructed. Qualification
must establish that a later concrete format can represent all necessary
identity/style/subpath/primitive and provenance information, and
independently remeasure its artifact/runtime overhead.

| Concept | Literal source operations/primitives | Commands | Numeric operands | A: exact original UTF-8 B | B: 8 + commands + 4 × operands (illustrative B) |
| --- | --- | ---: | ---: | ---: | ---: |
| `undo` | M, L, L, M, H, C, C | 7 | 21 | 272 | 99 |
| `redo` | M, L, L, M, H, C, C | 7 | 21 | 271 | 99 |
| `insert-block` | roundRect, line, line | 3 | 13 | 300 | 63 |
| `remove-block` | roundRect, line | 2 | 9 | 259 | 46 |
| Total four for desk arithmetic only | Same exact four, not a loaded catalog | 19 | 64 | 1,102 | 307 |

The difference in this uncompressed **illustrative payload calculation**
is 795 bytes across the four abstract records; do not conflate it
with a reduction of resident/peak memory, package size, launch,
CPU, frame work, latency, network, distribution or device performance.
For an individual glyph, compare precisely that one row; selecting
undo does not qualify loading redo/insert/remove or the catalog.
Exclude registry/provenance metadata, runtime loader code,
representation/encoding/container/compression, alignment, decoder
allocations, native path objects, cache, host overhead and draw timings
from both stated extents. An actual candidate would have to include and
measure the applicable costs, including provenance and graph closure,
on the same exact approved target. No native measurement or allocation
occurred in this decision review.

## Moving and foreground inheritance example

Use the same independent expected-only Undo case for **both** options,
not two different drawings. Concept `undo/default@1`, same exact
source geometry, fixed direction, viewBox and style, selected glyph
list [undo] only.

| Hypothetical host state | Expected presentation input (not rendered observation) |
| --- | --- |
| Initial native-light-proposed | Origin [10,20] dp, 24dp uniform square size, actual host-selected foreground illustrated by `#171717`; visible/native accessible action label Undo. |
| Host moves the control and selects native-dark-proposed | Origin [40,35] dp, same 24dp, foreground illustrated by `#f5f5f5`; still one selected Undo, same original geometry/identity/orientation and label. |

The supplied light/dark values are example semantic foreground inputs
from the [monochrome token contract](monochrome-token-contract.md),
not claims about actual physical native paint, contrast or inherited
CSS. The native host would resolve current foreground and semantic
state for its own control and provide the explicit paint input.
Move/translation and foreground change alter presentation only;
neither is a new glyph or editor operation, a reason to regenerate an
immutable geometry payload, a direction flip, nor an assertion of
allocated/cache objects or a single actual load. The owner checked
the two conceptual contexts and identical original glyph identity
and geometry; no native draw/recolor/move, actual host state or
engine command executed. The native action label/role/permission
belongs to the host; a decorative glyph inside a named action should
not form a second focus target or name. Verify actual selected/disabled,
destructive, focus and contrast/non-color semantics against the
[interaction state matrix](interaction-state-matrix.md), with missing
or unqualified glyph using the same visible text fallback.

## Negative: proposed DOM-dependent native renderer

The existing [web bound-glyph implementation](../../packages/icons/src/packed-glyph.ts)
binds trusted parsed source to an SVG instance-construction interface.
The [SVG instance renderer](../../packages/icons/src/svg-render.ts)
takes an injected document-like creation factory and calls its
`createElementNS`/attribute/node operations. This does **not** assert
that the actual module imports a global DOM, React DOM or window;
its existing framework-neutral host interface still constructs SVG
nodes, not independently qualified native geometry. Neither the
public web glyph entry nor a mock document factory is a native
path/device proof.

The independent adverse desk proposal adds a native module/source
edge using that web bound renderer and `document.createElementNS`,
window style resolution, React DOM, WebView/WASM or web UI components
to render icons. **Reject the architecture** under the existing
native host and dependency rules. An optional/conditional import,
shim, emulated DOM, browser viewport or injected fake SVG factory
does not turn it into a native path or justify a new source edge.
Do not solve this by importing private internals or installing a
browser renderer. Keep the named native text controls until a lean
separately approved neutral data and native host route qualifies.

The owner reviewed the literal negative proposal against the
accepted native graph and existing web renderer source; no actual
failing import, package build, native module, renderer or target test
was executed. A second negative is missing an exact original
provenance/reference/approval link for a derivative: Hold that
one proposed glyph, preserve the original, and use its visible
text fallback rather than inferred permission or substitute artwork.

## Per-case decision review and independent target requirements

The eight independent expected-only desk cases were reviewed under
the unchanged original source and scope. These are owner decision
dispositions, not product runtime results.

| Synthetic comparison | Owner desk disposition |
| --- | --- |
| `same-glyph-source` | Conditional candidate uses finite original admitted single-glyph source and exact registry identity; actual native parsing/allocation/loading/render remain Hold. |
| `same-glyph-generated` | Prefer prospective source-derived record for later bounded investigation; model arithmetic 99/99/63/46 only, exact identity/provenance and native equivalence needed. |
| `moving-foreground` | Same Undo geometry and label when host translation and actual foreground change; no blanket RTL flip, payload regeneration requirement or asserted cache/native loads. |
| `provenance-missing` | Hold derivative if original registry source/revision/hash and review/rights scope missing; no substitution or borrowed artwork. |
| `dom-proposal` | Reject proposed native dependency and document.createElementNS/window/ReactDOM route; current graph remains unchanged, no actual negative import execution. |
| `single-glyph` | Limit proposed admission to one requested reviewed glyph, not eager catalog; actual native packaged/load graph required later. |
| `fallback` | Named native text controls Undo, Redo, Insert block, Remove block, visible meaningful text and native role/name/enabled state; no glyph or icon runtime dependency. |
| `unsupported-native-target` | Physical iOS/Android and supplemental simulator/emulator Not run; no browser proof promoted or release-blocking glyph adoption. |

The prospective follow-on [ICON-015 #522](https://github.com/Astraive/Solace/issues/522)
has its own additional hard dependencies and exact owner-selected
artifact/target acceptance. This decision names the four-concept
bounded candidate direction but cannot turn its actual requirements
into Pass. If it is later adopted, pin and independently verify:

1. Exact admitted original source/registry and deterministic data
   transformation, validation/refusal, complete derivative source and
   output identities, style/geometry equivalence and applicable original
   contribution/license/provenance scope. No unknown/withheld source,
   arbitrary runtime markup or hardcoded paint/ID substitution.
2. Actual separate native compiled/packaged artifact, dependency/linked
   class/resource closure, one-glyph selected loading versus eager
   catalog negative, and no browser/DOM/React DOM, private web runtime
   or unsupported icon dependency edge. Missing/mismatched payload
   follows visible named text fallback; no speculative write.
3. Same actual physical release-device/OS/runtime/build and declared
   host controls, sizes/density/direction/foreground/state; compare
   original geometry to actual native renders, stroke/aperture and
   correct distinct action silhouettes, move/recolor without unintended
   recreation or action. Inspect actual adjacent contrast, names,
   roles, disabled/focus semantics and physical assistive evidence
   where required; no enlarged web image or screenshot-only pass.
4. Record actual uncompressed/packed payload and metadata/loader
   footprint, measured native allocated/retained/peak bytes and
   cold/repeat select/draw/move/recolor under matched conditions, with
   actual environment and separate target receipt. Do not reuse a
   desk byte formula as real memory or performance evidence.
5. Retain actual positive and invalid/missing/disallowed-glyph
   text-control fallback, keyboard/native navigation and permission
   behavior, independent reviewer disposition, named scope exclusions
   and separate release approval. Do not require icon adoption to
   qualify the existing baseline native editing targets.

Per the [mobile target matrix](../architecture/mobile-target-matrix.md)
and [native artifact target matrix](../architecture/native-target-matrix.md),
all actual rows remain **Not run**:

| Prospective target class | Current icon projection observation |
| --- | --- |
| Physical iOS/iPadOS arm64 | Not run; actual approved release-mode app/device and native/AT qualification required. |
| Physical Android arm64 | Not run; actual approved release-mode app/device and native/AT qualification required. |
| iOS arm64 Simulator | Not run, supplemental only. |
| Android x86-64 emulator | Not run, supplemental only. |

Host-only tests, development builds, web/desktop Chromium and emulated
mobile viewport, mock SVG factory or any existing source/visual proof
are not physical-release-device evidence. Existing native S3 mandatory
editing/input/selection/accessibility rows and their owner scope
remain unchanged; optional icon projection adoption is not a
release-blocking requirement or a waiver of mandatory target
evidence. Follow the [target matrix](../quality/target-matrix.md),
[acceptance gates](../project/management/delivery/acceptance-gates.md),
[release surface](../release/public-surface.md) and
[claim status](../standards/claim-status.md). No package or support
claim follows from the selected design direction.

## Exact reviewed source and desk evidence

Reviewed normal main `51cae887a8021c02767f32d94aaa45fb266c87dd`,
tree `c0b17e188e5b7c82abf721b3783dc376f692b8af`. The owner compared all 21 independent accepted
source anchors plus eight additional policy/root anchors against
actual Git and working bytes, read the four exact original SVGs and
their registry entries, recomputed command/operand and illustrative
per-glyph payload counts, verified identical host-move identity
and reviewed all eight expected-only cases. No geometry generation
artifact, loader/parser implementation, native drawing, UI/device,
memory or timing test ran. The existing actual web source/artifact
proof is not reattributed here. Only the single proposed decision
document is new; existing assets, manifests, package exports, graph,
root lock and baseline requirements are unchanged.

| Accepted anchor | Bytes | SHA-256 |
| --- | ---: | --- |
| `docs/design/icon-grammar.md` | 10530 | `84d86785a318788c6d7b2c08a7ed7f3d6e84517f34fbba41ac2be17ddce86bb2` |
| `docs/design/icon-provenance.md` | 6717 | `146aab70e2005fef41174f332efbad349f3e5a6b82ea1f5b65d8bad9910abaf6` |
| `docs/standards/design-system.md` | 3839 | `64aa1259f9e8ce500646b9a36773c038033f83dd06e68e041461093aad5f6e5f` |
| `docs/standards/naming-conventions.md` | 4306 | `6bd000bb75cb8eefe65a1f16c9affc5be4cfd8c195871b408dfc500bc37fa6f5` |
| `docs/architecture/sdk-and-adapters.md` | 8867 | `beb921578bfa1b62509b3da6f1b709411f24d972db5c56376279da5d5268f023` |
| `docs/architecture/mobile-host-contract.md` | 19948 | `d45a6ed9f991881d95ad8613119c1acde77bc4109c18e974b4ac82f730a2ad1a` |
| `docs/architecture/native-target-matrix.md` | 8445 | `a6ce6cb9a2abaf39133dddf3de4dc787064a704e520a3fe01030d74115bbbaa3` |
| `docs/architecture/decisions/workspace-boundaries.md` | 12459 | `e88f24225bf401c11944c4b6641ab94fefe9ba372580d911993b1a68a8fa7ae8` |
| `docs/quality/target-matrix.md` | 15051 | `30dbde6e39948ad06051631a32376998bdbc23c78f449f8ac0afb91faf4bcbbe` |
| `packages/icons/glyphs.json` | 49435 | `a1a0875e588d4347f2245aa7022631c9a988d747398df782d28a3f5eb99a6980` |
| `packages/icons/package.json` | 8432 | `85a8136582d41f7d1da4921cb1c4683cdf096f094ee22ad6ea801b395086581d` |
| `packages/icons/src/packed-glyph.ts` | 874 | `cc357372096a006b2b8324a0d01b0424a5a0dced7d092a6786816e4c275df620` |
| `packages/icons/src/svg-render.ts` | 3996 | `bb5d6a8635252e3a4a937b310c1f5569b90b502f29fd914b59d5b69c02281bfd` |
| `packages/icons/src/glyph-source.ts` | 10917 | `6d6c68910a384b751d86ac9a2984a350b92242202a5e5dec7018741eee888139` |
| `packages/icons/tests/visual/edit-actions.json` | 433 | `72501a202adcfcf523def2b75db653b0a6f5d38b407e2fe68e16fdd2cb074260` |
| `packages/icons/glyphs/undo.svg` | 272 | `861d2ae632af4aa2411fa72ee6c2ffe07784e67f09281c740a2b73bb422419cd` |
| `packages/icons/glyphs/redo.svg` | 271 | `8d969a4052ce13884839f1c0930716cb9c8cf22cd862749c767341cac4dc6c36` |
| `packages/icons/glyphs/insert-block.svg` | 300 | `2d66dbadae1d4a1ad68cd18ced2290764bbf00dc3f1db56388d42cef28ad9b34` |
| `packages/icons/glyphs/remove-block.svg` | 259 | `62b7588ff7df3a38f1b0c5bb6d9571c2873a4dbcff77adac91aa8d18d2102146` |
| `bun.lock` | 3477 | `cb1ddba46aaff304d3dbb3745d46a9c77dce05c45f6169c374927a7935912934` |
| `Cargo.lock` | 4996 | `c24bade51d1e32018bf4493ce0e9be1c0fd07d5997799660869ac2b8c4fc9ef6` |
| `docs/architecture/mobile-target-matrix.md` | 10047 | `66087c8f443fa80b04c54ca2abc22e3e5a9196c49200fb8caa3304f4090294a9` |
| `docs/design/monochrome-token-contract.md` | 7980 | `d7acfe8f94f197aa9c15b9a3bf109249b69af5b4b1f8cfd496f545a99c010542` |
| `docs/design/interaction-state-matrix.md` | 13621 | `a005ec91103f9406a28cbe3cd47b9a51a0a8d290ab3dc7d17b0d3af889339601` |
| `docs/project/management/delivery/acceptance-gates.md` | 3436 | `7763406a5f14180cc001d1465fca8bafc161d314ce80eeb2c8e3c417b3309ee1` |
| `docs/standards/claim-status.md` | 4503 | `119fac26fb4f1a7507726fc41cb8f432a04ccf94a627f531d6836a92d33985df` |
| `docs/release/public-surface.md` | 10419 | `3822ab26fa6007186c5be163f21781f9ae6a5ebbcf0ff10abc5c295e7627e1d1` |
| `package.json` | 471 | `b62eedfeae0c0d2e07451f95c03d032855b1f6277f70fedeab037d93dba2e454` |
| `Cargo.toml` | 143 | `ab967e4171c6210fd2047e963292946ed910f9edcb5e3839f24263801033c46d` |

Independent design review and project owner acceptance belong to
the issue/PR record. All actual native glyph supported-target
lists stay empty until independently qualified; no original asset
license/distribution, device, accessibility, benchmark, runtime
dependency or release is selected in this decision.
