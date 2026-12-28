# Package naming and distribution approval

**Status: proposed.** The candidate identifiers in the
[public surface matrix](public-surface.md) are source-tree labels, not
registry handles. No registry has been selected, no availability has been
verified, no name has been reserved, and the project license is undecided.
A public repository, green tests, issue closure, or merge is not consent to
register a name, publish a release, or redistribute included material.

## Record decisions before release

| Decision | Accountable owner and required record | Current state |
| --- | --- | --- |
| Registry, exact names, and scope control | Solace release owner selects a destination and exact name/scope for each release unit, including whether WASM is bundled or independently delivered and whether native targets are separate. Record dated availability/ownership evidence, the intended publisher, its organizational authorization, and any naming conflict. Verify control again before publication; a lookup is not a reservation. | Hold: destinations, availability, scopes, and publisher authority unverified |
| Solace's own license | Repository owner records the explicit license decision and its coverage for code, docs, assets, and binaries as applicable. Ensure the chosen notices and terms are present in the exact artifact before it is distributed. | Hold: no decision or permission implied by repository visibility |
| Included dependency and asset rights | Release owner obtains dependency and asset provenance review against the exact artifact inventory; include bundled WASM/native content and original icon provenance as applicable. Document permissions, obligations, required notices and exclusions. Escalate unresolved items to the owner; do not infer rights from availability or from a license field alone. | Hold: redistribution review has not happened |
| Public exports and supported targets | Component reviewer and release owner approve explicit export boundaries and compatibility tuples tied to exact artifact evidence. Standalone UI/icon packages require an additional owner decision; supporting them transitively does not commit to a stable API. | Hold: candidates only; `test-kit` is ineligible |
| Publication | Release owner explicitly approves the version, immutable artifact digests, publisher account, destination and channel after all gates pass. This approval is separate from accepting the engineering change. | Hold: not requested by this design ticket |

For a review record, link the candidate/revision, exact artifacts and
targets, scope/name and publisher confirmation, own-license decision,
dependency/artwork evidence, support receipts and owner sign-offs. Record
absent or declined decisions as **hold**, with the next accountable decision,
not as a publishable candidate. The review may proceed without live registry
access, but approval and publication cannot be inferred from it.

## Negative decision walk-through

| Situation | Decision |
| --- | --- |
| A namespace search looks clear, but no owner has approved the scope or proved control. | **Hold.** Availability alone grants neither reserved scope nor publish authority. |
| An approved organizational namespace has a publisher, but Solace's own license is undecided. | **Hold.** Scope control does not establish redistribution permission. |
| The own license is approved, but a packed dependency or icon has unresolved obligations or provenance. | **Hold.** Review the exact contents, replace/exclude the item or record acceptable evidence before distribution. |
| Artifacts are packed and verified, but no exact-version publication has been approved. | **Hold.** Local build and PR acceptance do not authorize publication. |

Do not reserve names, adopt a license, or publish as part of REL-001.
