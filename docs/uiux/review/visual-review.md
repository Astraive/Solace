# Visual quality gate and review checklist

Use this checklist for every new or visually changed Solace surface.
Scale the number of observations to the affected scope: an isolated
button fix need not redesign a workspace, but still needs its changed
states and affected hosts checked. A design-only change gets design
review, not a claim about rendering. Review a real implementation at
actual intended sizes and relevant task states before calling it visually
accepted.

## Before implementation

- [ ] Read the [design brief](../foundation/brief-and-direction.md),
  [approved design-system guidance](../../standards/design-system.md)
  and relevant surface/component guide. Record existing patterns and what
  must remain unchanged.
- [ ] Name the primary task, audience, surface type, scope/non-goals and
  evidence needed for that task.
- [ ] Record the chosen hierarchy and relevant alternatives. For new
  direction, reference the approved moodboard/material review and
  [brand brief](../foundation/brand-brief.md); record what is provisional.
- [ ] Inventory real content, assets, data, claims and their sources.
  Remove unsupported material or explicitly identify the synthetic
  example/placeholder. Do not alter domain authority or adopted
  component dependencies to solve visual problems.
- [ ] Establish the expected task, negative/control path, relevant
  themes, states, host configurations and reviewer roles.

## Self-review after building

Evaluate the actual surface, not just implementation intent. Start with
the highest-impact problem.

| Dimension | Review question | Example of a finding |
| --- | --- | --- |
| Task and concept | Does the interface answer the user's specific question or support the intended editing/operation journey? | A release queue opens with decorative claims instead of records the operator must investigate. |
| Information structure | Do grouping, emphasis, order and labels match actual information and decisions? | Equal-status containers make a blocking item look no more important than unrelated data. |
| Visual craft | Do alignment, whitespace, type, colors, shape and details serve that structure and remain consistent over adjacent states? | Redundant decorative icon stamps, unneeded nested cards, inconsistent baselines or arbitrary shadow/radii distract. |
| Behavior and content | Are controls usable, status/state truthful, and empty, busy, error, permission and recovery outcomes clear? | A pending host save shows an unearned completion marker. |
| Technical integrity | Do accepted token, ownership, source/asset, responsive, input accessibility and performance constraints hold? | A UI changes authority, imports an unapproved component kit, clips focus or relies on a color-only indicator. |

Familiar patterns can be correct. Do not turn taste observations into
universal prohibitions: a list, equal peer grid or focus on one centered
subject may be exactly right. Explain why a finding matters to the
specific task; fix the underlying information or concept problem before
microscopic styling. Preserve existing good decisions in a refinement.

### Required evidence checks for the affected scope

- [ ] Inspect the **actual rendered** candidate, not only source, an image
  generation result, or the author's description. Record the analyzed
  revision, artifact, target, exact size/zoom and state. For new pages
  inspect the entire page or relevant scroll regions as well as first view.
- [ ] Repeat important observations in relevant light/dark themes,
  forced-colors if applicable, and responsive configurations. Follow
  [responsive/accessibility](../components/responsive-and-accessibility.md)
  and the applicable accepted target matrix.
- [ ] Exercise the main user action and contrasting failure/control;
  inspect focus, selection, labels, results and state recovery as relevant.
  For editor surfaces, validate actual document/caret behavior as well as
  chrome. Apply the [neutral editor accessibility smoke](editor-accessibility-smoke.md)
  for relevant editor changes. Keep runtime observations tied to the actual
  artifact and fixture; a static view is not proof of interaction.
- [ ] Check component/token reuse, original asset provenance, truthful
  data, visual hierarchy and stable layout. Inspect accessibility,
  motion/reduced-motion and appropriate performance behavior separately.
- [ ] If comparison is the task, reproduce the same data, filters,
  selected target, scroll, theme, viewport and starting state in both
  versions. Disclose a change in default behavior instead of presenting
  it as a like-for-like comparison.
- [ ] Address meaningful findings and repeat affected checks at the
  updated revision. Document unresolved gaps and retained choices.

Use the [evidence template](evidence-template.md) for the review record.
Where actual rendering, target access or a necessary input is missing,
preserve the verified source/design findings and explicitly report the
required rendered or runtime observation **Not run**. Never fabricate a
screenshot, user action, test, viewer reaction or performance number.
Not applicable requires reviewed scope justification; don't use it to
hide a missing required target.

## Independent disposition

Before accepting a visually changed surface, an independent reviewer
checks the actual artifact and applicable required evidence against the
brief. The author cannot independently attest their own work. Record
reviewed identity, findings, reviewer and decision in the PR/issue.

- A wrong user task, inaccessible essential interaction, misleading claim,
  data/permission failure, broken original-asset rule or missing mandatory
  evidence is a blocker for the affected acceptance.
- An execution/style concern with demonstrated functional adequacy may
  have a documented rationale or deferred improvement. Name the owner,
  exact scope and review trigger rather than waiving everything by taste.
- Never waive a required security, data correctness, accessibility or
  approved design constraint as a visual preference.
- Do not merge on a claim of visual acceptance for missing mandatory
  target evidence. If a narrower design-only or explicitly scoped change
  is accepted, identify that scope separately from an unverified product
  target. Repository review, phase gate and release approval remain
  distinct decisions under the
  [acceptance policy](../../project/management/delivery/acceptance-gates.md).

This adapts task/concept/structure critique, technical audit and
rendered finish checks from design-anti-slop, Impeccable, Hallmark,
No Slop UI and the other [reviewed references](../references/upstream-index.md).
No third-party detector, copied rubric or externally installed gate
is required.
