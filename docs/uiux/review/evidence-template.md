# Visual brief and acceptance record template

Use this template in the owning issue/PR or a reviewed document. For a
small change, retain all relevant fields but shorten explanations. For a
design document, identify the design review and mark future implementation
and rendered checks accurately. This is not a replacement for the
[run receipt](../../project/management/delivery/verification-receipts.md),
[fixture policy](../../quality/fixture-provenance.md), or
[phase gate](../../project/management/delivery/acceptance-gates.md).

## 1. Scope and direction

- Owning issue/change, exact requested scope:
- Surface, audience, task and expected observation:
- New work, refinement, or critique:
- Existing implementation, architecture and accepted design-contract references:
- Chosen hierarchy/layout, why it serves the task, meaningful alternative if considered:
- Reference/moodboard decision and exact source IDs; brand approved/proposed/pending:
- Actual content/data or explicitly synthetic fixture, source and claims status:
- Unresolved content/assets, permission and exclusions:
- Components/wrappers and constraints preserved, no-goals:

## 2. Candidate and target identity

- Candidate source commit, clean-tree state, actual build/artifact digest
  and version where applicable:
- Exact app route / component / entrypoint and user task/starting state:
- Fixture ID/revision/digests, procedure/version and safe data handling:
- Scope of applicable target(s): actual browser and version/OS,
  desktop host/WebView, or named device class/OS/build mode;
  simulated environments labeled separately:
- Theme/system preference, viewport/window, device scale/DPR, zoom/text size,
  orientation, input method, accessibility settings and relevant locale:
- Actual setup steps/commands, tooling, data reset and before/after comparison
  state (if applicable):

For each different target/configuration, retain its own identified
candidate/fixture and observation. Do not merge evidence from another
artifact, simulated device or stale screenshot into a current Pass.

## 3. Observation matrix

| Criterion / expected observation | Target/configuration and state | Actual observation | Status (Pass / Fail / Not run / Not applicable) | Proof or limitation / follow-up |
| --- | --- | --- | --- | --- |
| Main task and chosen hierarchy | | | | |
| Contrasting empty/error/permission or rejection path | | | | |
| Actual rendered layout, narrow/wide as applicable | | | | |
| Theme, contrast, visible state and keyboard focus | | | | |
| Accessible names, roles, actual input/assistive behavior as applicable | | | | |
| Responsive overflow, enlarged text/RTL/touch where applicable | | | | |
| Motion/reduced-motion, interruption and actual performance as required | | | | |
| Original assets, factual content and accepted component/token boundaries | | | | |

Add or split rows for required editor correctness, desktop/native targets,
consumer install, dashboards, visual regression or marketing copy.
A review of a screenshot is a visual/layout observation, not by itself
a product interaction, assistive or performance observation.

## 4. Visual proof and review

For implementation work, retain actual relevant rendered evidence from the
candidate, captured at the stated configuration and state. Link the safe
artifact and digest or the reviewed access method; for a short before/after
comparison record which is which and why conditions match. Check the actual
content at full size, across the whole relevant surface and additional
states, not just an image thumbnail. Label illustrative comps **proposed**.

Never post raw private workspace contents, account/device identifiers,
credentials, restricted reference imagery or third-party assets in public
screenshots, logs, mockups or links. If safe proof cannot be collected,
record the permitted synthetic/restricted review alternative or the gap.
Do not invent evidence.

- Self-review results: task/concept, structure, visual craft, behavior,
  accessibility/technical constraints. Note the highest-impact finding first.
- Actual commands/checks, result, scope and what was not run:
- Evidence link(s), specific candidate identities and safe limitations:
- Fixes made and affected rows rechecked:
- Independent reviewer, date, exact reviewed revision, scope and disposition:
- Unresolved findings / accountable follow-up / resume condition:
- Scope-specific style exception and rationale if applicable:
- Acceptance scope and owner decision where required:

A successful check does not establish platform support or authorize
shipment. See the [visual review guide](visual-review.md) and
[claim status rubric](../../standards/claim-status.md).
