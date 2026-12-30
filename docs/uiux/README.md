# Solace UI/UX handbook

**Repository working guidance.** Read this before designing, implementing,
refining or reviewing a Solace interface. The handbook is an independent
synthesis of ten requested design references and existing Solace decisions.
It defines the visual-work process and review expectations, not a library,
brand kit, actual shipped UI, supported platform or release authorization.

## Start here on each visual task

1. Read the existing surface and relevant accepted contracts below.
   Determine whether the task is a new design, scoped refinement or
   review. Don't redesign outside the request.
2. Record the [brief](foundation/brief-and-direction.md): real audience,
   task, information, required states and acceptance scope. For new
   visual direction, use the
   [moodboard/material procedure](foundation/moodboard-and-material.md)
   and resolve a coherent direction before extending it to many surfaces.
   Use the owner-supplied [brand identity](../branding/README.md) and
   [brand brief](foundation/brand-brief.md); unfinished typography and
   unqualified surfaces remain explicitly out of scope.
3. Open the guide for the actual surface(s) and component concerns.
   Use [layout and copy guidance](foundation/layout-and-copy.md) to
   make choices based on content, audience and behavior, not generic
   decoration. For an external influence, consult its pinned source and
   applicability in the [source index](references/upstream-index.md).
4. Implement small, reviewable changes using approved Solace components,
   tokens and architecture. Preserve actual content and interaction
   semantics. Do not install or execute the referenced skills or add
   their dependencies, asset kits, themes or scripts.
5. Complete the [visual review checklist](review/visual-review.md) and
   attach an [evidence record](review/evidence-template.md) to the owning
   PR/issue. Check the actual render and interaction where required,
   resolve meaningful findings, and obtain independent review before
   claiming visual acceptance. If a target is missing, report Not run.

## Choose the relevant guide

| Area | Read before work |
| --- | --- |
| Design intake, material and identity | [Brief and direction](foundation/brief-and-direction.md), [moodboard](foundation/moodboard-and-material.md), [brand brief](foundation/brand-brief.md), [layout/copy](foundation/layout-and-copy.md) |
| Working editor and standalone SDK examples | [Editor and SDK](surfaces/editor-and-sdk.md) |
| Workspace, data lists, dashboards and operations | [Workspace and dashboards](surfaces/workspace-and-dashboards.md) |
| Desktop WebView and native/mobile | [Native and desktop](surfaces/native-and-desktop.md) |
| Landing pages, public information and developer reading | [Marketing and documentation](surfaces/marketing-and-docs.md) |
| Controls, progress and UX states | [Component interactions](components/interaction-and-states.md) |
| Responsive, keyboard, touch and assistive behavior | [Responsive and accessibility](components/responsive-and-accessibility.md) |
| Transitions, gestures and visual performance | [Motion and performance](components/motion-and-performance.md) |
| Self-audit, independent review and proof | [Visual review](review/visual-review.md), [neutral editor accessibility smoke](review/editor-accessibility-smoke.md), [evidence record](review/evidence-template.md) |
| Reference rationale and applicability | [Pinned upstream sources](references/upstream-index.md) |

Pure backend, Rust engine and non-visual SDK tasks do not require a
moodboard or aesthetic intervention. A change to the visible behavior of
an adapter or example does require the applicable guidance.

## Precedence and related decisions

The user's actual approved scope and repository product/engineering
decisions, correctness, security and accessibility come before generic
design advice. The following contracts remain the authoritative sources
for exact values, ownership and validation:

- [Product vision](../product/vision.md),
  [workspace boundaries](../architecture/decisions/workspace-boundaries.md)
  and [SDK/adapters](../architecture/sdk-and-adapters.md)
  preserve Rust editing authority, the headless API and host ownership.
- [Design system](../standards/design-system.md),
  [semantic token contract](../design/monochrome-token-contract.md) and
  [interaction state matrix](../design/interaction-state-matrix.md)
  own monochrome functional roles, theme/accessibility and component
  wrapper decisions. The handbook adds process; it does not redefine those.
- [Original icon grammar](../design/icon-grammar.md) and
  [icon provenance](../design/icon-provenance.md) require independent
  first-party assets, not imports of a reference icon catalog.
- [Target inventory](../guides/toolchain-matrix.md),
  [fixture provenance](../quality/fixture-provenance.md),
  [target matrix](../quality/target-matrix.md),
  [benchmark methodology](../quality/performance-protocol.md),
  [evidence schema](../quality/evidence-schema.md) and
  [acceptance gates](../project/management/delivery/acceptance-gates.md)
  control evidence identity, target coverage and disposition.
- [Claim status](../standards/claim-status.md) and
  [release approval](../release/public-surface.md) govern product truth
  and what may be advertised or supported.

In a conflict, keep the applicable accepted contract and explain why a
reference does not apply. Changing a shared design, ownership, brand or
verification contract is a separate reviewed decision. Do not turn a
taste rule into a permission to compromise accessibility, user content,
data integrity or native platform behavior.

Follow the [repository instructions](../../AGENTS.md) and
[contribution/review rules](../../CONTRIBUTING.md).
