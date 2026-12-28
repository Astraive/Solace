# Fixture provenance and public evidence

**Status: proposed QA policy ([QA-004](https://github.com/Astraive/Solace/issues/51)).**
This applies to fixtures, generated outputs, and evidence proposed for
public source, issues, pull requests, and CI artifacts or logs. It does not
authorize publication of any private artifact, a project license, a registry
change, or a run against a live user account. Follow the
[QA-001 fixture conventions](fixture-conventions.md) for exact fixture identity
and the [target matrix](target-matrix.md) for what a run can establish.

## Decide admission before use or publication

The submitter records the input origin and intended use. An independent
reviewer checks the immutable revision, permission and scope; the maintainer
records **eligible for public admission**, **private-review only**, or
**rejected/held**, with the reason, review date, and conditions for recheck.
Do not run a fixture outside its approved use. Exact hashes identify bytes;
they do not grant use or redistribution rights.

| Check | Required evidence |
| --- | --- |
| Pin identity and origin | Stable fixture ID and revision, exact byte size and digest per input, and a source that the reviewer can verify. For generated inputs, pin source/generator revision, seeds, parameters, dependency/input versions, ordering, and encoding. Check those source inputs too; deterministic generation does not make customer-derived data synthetic. |
| Verify permitted use | Record the original creator or responsible source, exact upstream version or immutable locator, applicable license or explicit permission, and allowed targets/use. For imported assets, check all included and embedded components, including captions, fonts, imagery and metadata where present. Public availability, a URL, and a license label without scope are not permission. |
| Verify public redistribution | Check permission for these exact bytes or stated modification, intended distribution channel, and any required attribution, notices, source-offer, or share-alike terms. Record how obligations will be met. Hold for maintainer review if ownership, conditions, scope, or consistency is unclear. This review does not choose a Solace license. |
| Screen payload and context | Check the fixture and its metadata, expected outputs, embedded material, logs and attachments independently of licensing. Reject user/workspace exports, credentials, unique account or device identifiers, private locators, and real user content. Use a minimal synthetic case with its own identity instead. |
| Record disposition | Missing declared source or missing redistribution permission blocks public admission. Use **private-review only** only when the exact internal use *and* authorized reviewer access are separately verified; no permission to use means **rejected/held**, not private-review by default. Record retention/disposition and recheck on changes to origin, bytes, terms or use. |

For an approved private-review-only item, record the exact locator, revision
and digest only in the approved restricted record with its access controls.
A public note may name the criterion, what could not be shared, the reviewer
role, and whether a separately approved review or synthetic reproduction is
possible. Do not post the private fixture's hash or a gated attachment link,
and do not register private bytes in the public manifest. An unrun or
unreviewable required case is **Not run** with a reason; never replace it
with an unrelated Pass. If an acceptable synthetic replacement reproduces
the required behavior, review the change to fixture scope and rerun under
the replacement's new identity.

## Build a public receipt from allowed fields

Capture only necessary fields at the source. Construct the public receipt
from known-safe fields rather than dumping a log and trying to remove
recognizable strings. Review the actual outward payload, including linked
artifacts, aliases and CI annotations, before sharing. The same rules apply
to comments, screenshots, binary bundles and automatically generated
metadata. Persisted evidence has the access and retention limits in the
approved record, not the source system's defaults.

| Evidence needed | Public form | Exclude |
| --- | --- | --- |
| Fixture and procedure identity | ID, revision, precise size and digest of approved public fixture bytes, approved source or generator/procedure revision with pinned arguments. | Private input hashes, hidden origin paths, private datasets, raw exports, links that expose or point to restricted material. |
| Build and target comparability | Public source/artifact revision or digest if safe to disclose; platform/model class and OS, browser or toolchain versions as necessary; release/simulator/real-device mode. Omit or coarsen attributes that identify a person or device. | Serial numbers, advertising/hardware IDs, account IDs, emails, device or hostnames, private run or workspace IDs, absolute home paths. If coarsening removes a required fact, keep that check in approved restricted evidence and state the limit publicly. |
| Reproducible operation | Reviewed commands with synthetic placeholders and no credentials, fixture step names, expected/observed status or typed error code, and structural assertions such as input count, delta and unchanged state. | Environment dumps, process arguments containing secrets, authorization/cookie headers, query strings, request bodies, raw stack traces and logs. |
| Review, risks and observations | Approved public evidence links, criterion and scope, review disposition/date, whether fixture and target were available, limitations and non-identifying measurements. | Real workspace content in text excerpts, diffs, screenshots, videos, traces or attachments. Use a synthetic replay or a checked structural summary instead. |

For evidence that needs sensitive input, first try a synthetic reproducer
which preserves the tested invariant, not the identifying structure or
values of a real export. If the author cannot establish that every public
field is safe, hold the receipt; do not infer safety from a masking regex,
truncated token, hashed account ID, or renamed file. Do not paste private
material into a redaction tool or public review to ask whether it is safe.
If sensitive data is captured or exposed, stop propagation, restrict access
where authorized, and report privately under the
[security policy](../../SECURITY.md). Preserve only sanitized status and
follow the approved incident and retention process.

## Review walkthroughs

These are invented policy examples. No external asset was acquired, no user
data was inspected, and no editor check ran.

| Case | Review disposition and safe evidence |
| --- | --- |
| **Generated control:** `public-insert-control@1`, the original UTF-8 example bytes `{"op":"insert","text":"seed-17"}\n` (33 bytes, exactly one trailing LF); documented generation and permitted use are limited to this example. | Eligible in the illustrated review for public identity evidence: ID/revision, size 33, SHA-256 `5ca4d43ea1e423de4eb62a9aedc1906d57d013c57aafc51ad88da5275b11c8ed`, and expected receipt summary `operation=insert; inputClass=synthetic; verdict=Not run`. No package license, editor execution or target coverage follows. |
| **External asset:** invented `reference-icons@2`, exact upstream revision recorded in a restricted manifest; a valid evaluation grant permits the proposed internal run but does not permit public copies. | Public admission is blocked. Approved reviewers can match the exact identity in the restricted record. Public wording: “Distribution not permitted; use the approved review route or a separately reviewed synthetic replacement.” No asset bytes, restricted link, private metadata or digest in the public note. |
| **Negative control:** a fabricated record marked “actual user workspace export”; the submitter proposes removing the filename and including the input digest and selected raw diagnostic fields. | Reject public admission before copying or running anything. A changed name and digest do not sanitize an export or grant consent. Omit raw credentials, account/device identifiers and document bytes; record only “source class not permitted, Not run” and require a synthetic replacement. |
| **Negative control:** a purported synthetic asset has no declared source or reproducible generator input. | Reject/hold public admission even if its digest matches a supplied value. A matching checksum is not provenance. Recheck once origin, input identity, permission and intended use are recorded. |

The examples check policy classifications, not evidence authenticity or
product behavior. Keep public results in the
[receipt workflow](../project/management/delivery/verification-receipts.md).
