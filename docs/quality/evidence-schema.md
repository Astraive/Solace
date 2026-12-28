# Evidence document contracts

**Status: proposed contract ([QA-002](https://github.com/Astraive/Solace/issues/49)).**
These are three distinct versioned records, not implementation, an accepted
gate, or a release. Use the [criterion and target matrix](target-matrix.md)
and [fixture conventions](fixture-conventions.md) to plan observations, the
[deterministic evidence policy](../project/management/delivery/evidence-records.md)
and [receipt policy](../project/management/delivery/verification-receipts.md)
to capture them, and the
[gate policy](../project/management/delivery/acceptance-gates.md) to decide
what those observations support.

## Version and identify records

Every document requires its own `documentType`, `schemaVersion` and
immutable `recordId`. The three independent version lines start at
`semantic-result@1`, `run-receipt@1` and `gate-decision@1` respectively
(the value of `schemaVersion` is the integer 1 for each example). Replacing
one schema does not change the others. Treat an unknown type or version as
unreviewable; do not coerce it to a different record. A record reference
must resolve to the immutable revision it identifies. For exported or
external files include a SHA-256 of exact bytes and a safe reproducible
locator. Correction creates a new record with a reference to the one it
supersedes; never rewrite prior evidence.

A source revision is an exact commit, not a branch name. A subject is the
candidate build/artifact or reviewed decision: record its kind, identifier,
exact source revision, and content SHA-256 when bytes are produced or
reviewed. A fixture identity includes ID, immutable revision and the
manifest's file sizes and digests. A procedure identity includes a
version-pinned safe locator, source revision and the digest of executable
or reviewed steps. The same ID or display name is not proof of a digest
match. Test-specific normalized identifiers, path tokens and field
ordering must be predeclared by the reproducible comparison procedure;
do not normalize away an outcome difference.

## Required content and limits

| Type | Required contents | Limit |
| --- | --- | --- |
| `semantic-result@1` | Issue, criterion, case key, exact source revision, fixture and procedure identities; normalized expected and observed semantic fields; one per-case Pass or Fail with reason. A negative test may Pass only when the expected refusal and unchanged state are observed. | No timing (including capture timestamps or performance metrics), absolute paths, account/device identifiers, or mutable URLs. Keep semantic revision/caret values and stable relative case identifiers when they are part of semantics. Incomplete or unrun cases belong only in a receipt. |
| `run-receipt@1` | Issue, criterion, exact subject, target ID and modality with the named environment/build mode; pinned fixture or decision source and procedure; reproducible commands/steps, expected and observed outcome, status and limitations; UTC record time, and UTC capture time when a run was captured. Include immutable evidence references and any joined semantic result IDs. | A receipt documents one observation, not a gate. Separate benchmarking measurements from deterministic outcomes. For Not run, state what was unavailable without inventing an observation, candidate digest, or capture time. For Not applicable, point to the approved scope exclusion; no fabricated observation. |
| `gate-decision@1` | Gate and phase, versioned candidate and exact scope revision; criterion × target ledger linking exact prerequisite decisions and applicable receipt IDs, dispositions and limitations; approved exclusions (if any), gaps, independent reviewer identity/disposition/date, owner decision/date and recheck conditions. | A valid receipt or passing review does not by itself accept a gate. Even an accepted gate authorizes only the recorded scope and never publishes or approves a release. |

Match referenced evidence on criterion, fixture/decision, procedure, source,
candidate artifact where applicable, and actual target/configuration.
Normalized semantic results deliberately do not encode modality or time:
the receipt pins the production subject and target on which they were
observed. A shared result cannot establish multiple targets without
independent matching receipts. Elapsed timing is allowed only as an
observed value in an applicable receipt, with the measurement boundary and
known limitations. Review receipts can carry a decision source instead of
a product fixture, never invent a run.

## Invalidation and precedence

| Change or gap | Reviewer disposition |
| --- | --- |
| Fixture bytes, revision, permitted use, or generation differs. | Old results/receipts are historical. Re-admit the input and rerun affected rows; an incomparable result cannot replace the missing one. |
| Artifact/source changes or digest differs. | Do not borrow the old trace to advance the new build. Obtain a matching receipt for each affected criterion × target. |
| Procedure, setup, build mode, environment or target changed. | Re-evaluate the affected comparisons. Rerun where results depend on the change; document the basis for retaining unaffected rows. |
| Scope expands, shrinks, or unresolved requirements change. | Review the new scope revision and dependencies, record the changed ledger, and re-evaluate acceptance. A removal is not Not applicable without approved exclusion; a new required row is Not run until observed. |
| New passing result follows a failed result. | Preserve both with immutable references. A qualified independent reviewer must reconcile the specific failure and approve the replacement evidence for the applicable scope and identity, with rationale and rerun link. Do not retroactively turn a Fail into Pass; unresolved reproducibility or contradictory results hold the affected scope. |

For an affected mandatory row with missing, stale, incomplete or unresolved
evidence, record Hold on the gate, plus the owner, evidence needed, and
resume condition. Use the target matrix's modality rules; a scope change
cannot recast emulation as physical evidence. No status has precedence on
recency alone. Do not copy a prior sign-off into a new gate revision.

## Worked review examples

All IDs, revisions, hashes, timings, and dispositions below are synthetic
examples. They are not digests of shipped files, commands to run, actual
test outputs, reviewer sign-offs, or release authorization. Example references
stand for immutable records kept under the publication and redaction rules.

A normalized **transaction** records only its stable expected and observed
semantics. Its companion receipt binds it to a real-browser modality in the
example ledger without adding machine details to the normalized result.

```json
{
  "documentType": "semantic-result", "schemaVersion": 1, "recordId": "example-edit-result",
  "issue": "QA-002", "criterion": "S2.2", "caseKey": "append-text",
  "sourceRevision": "1111111111111111111111111111111111111111",
  "fixtureRef": "example-edit-smoke@1",
  "procedureRef": "example-browser-edit-procedure@1",
  "expected": {"text": "AB", "selectionOffset": 2, "documentRevision": 1},
  "observed": {"text": "AB", "selectionOffset": 2, "documentRevision": 1},
  "status": "Pass", "reason": "Text, selection and revision match the pinned checkpoints."
}
```

The **transaction run receipt** binds the normalized record to the
candidate, target, and capture. The normalized result alone cannot stand in
for this receipt in the gate ledger.

```json
{
  "documentType": "run-receipt", "schemaVersion": 1, "recordId": "example-edit-receipt",
  "issue": "QA-002", "criterion": "S2.2",
  "subject": {
    "kind": "artifact", "id": "example-candidate-a",
    "sourceRevision": "1111111111111111111111111111111111111111",
    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  "target": {"id": "example-browser-a", "modality": "real browser", "environmentRef": "example-browser-config@1", "buildMode": "release"},
  "fixtureRef": "example-edit-smoke@1",
  "procedureRef": "example-browser-edit-procedure@1",
  "steps": ["Mount the candidate SDK in the pinned browser setup.", "Append B to A, then inspect the text, selection and revision."],
  "expected": "The registered append-text checkpoints match.",
  "observed": "The final text, selection and revision match the normalized result.",
  "status": "Pass", "limitations": "Only the registered edit and declared target were observed.",
  "capturedAt": "2027-01-01T00:00:00Z", "recordedAt": "2027-01-01T00:10:00Z",
  "semanticResultRefs": ["example-edit-result"],
  "evidenceRefs": ["example-browser-edit-capture@1"]
}
```

A **benchmark run** is a separate target-specific receipt with a synthetic
timing and an evidence pointer to the matched baseline and correctness
capture. The illustrative acceptance here is only a threshold check within
the example; the actual benchmark protocol must be independently approved.

```json
{
  "documentType": "run-receipt", "schemaVersion": 1, "recordId": "example-bench-receipt",
  "issue": "QA-002", "criterion": "S2.5",
  "subject": {
    "kind": "artifact", "id": "example-candidate-a",
    "sourceRevision": "1111111111111111111111111111111111111111",
    "sha256": "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
  },
  "target": {"id": "example-browser-a", "modality": "real browser", "environmentRef": "example-browser-config@1", "buildMode": "release"},
  "fixtureRef": "example-benchmark-scenario@1",
  "procedureRef": "example-benchmark-procedure@1",
  "steps": ["Load the matched baseline and candidate on the pinned browser setup.", "Run the same warm edit workload, check resulting state and capture input-to-paint."],
  "expected": {"correctness": "match", "maximumP95InputToPaintMs": 30},
  "observed": {"correctness": "match", "p95InputToPaintMs": 25, "sampleCount": 200},
  "status": "Pass", "limitations": "Warm input-to-paint on this target only; no cold or other-target claim.",
  "capturedAt": "2027-01-01T00:00:00Z", "recordedAt": "2027-01-01T00:10:00Z",
  "evidenceRefs": ["example-candidate-baseline-capture@1"]
}
```

A **gate decision** shows why these observations cannot authorize release
or even accept all of S2. It references the transaction's distinct receipt
(`example-edit-receipt`, which pins the same transaction fixture,
procedure and candidate plus target and capture identity) rather than
using the normalized transaction result as a substitute for the receipt.
For brevity the prerequisite and pending scope rows are represented by
immutable ledger references; they are part of the decision record.

```json
{
  "documentType": "gate-decision", "schemaVersion": 1, "recordId": "example-s2-held",
  "gate": "SQA-S2", "phase": "S2",
  "candidateRef": "example-candidate-a@1", "scopeRef": "example-s2-required-targets@1",
  "prerequisiteDecisionRefs": ["example-s1-scoped-decision@1"],
  "rows": [
    {"criterion": "S2.2", "targetId": "example-browser-a", "receiptRef": "example-edit-receipt", "disposition": "eligible", "reviewer": "example-web-reviewer"},
    {"criterion": "S2.5", "targetId": "example-browser-a", "receiptRef": "example-bench-receipt", "disposition": "subset only", "reviewer": "example-performance-reviewer"},
    {"criterion": "S2.4", "targetId": "example-browser-a", "receiptRef": null, "disposition": "Not run", "reviewer": "example-accessibility-reviewer"}
  ],
  "fullLedgerRef": "example-s2-evidence-ledger@1", "approvedExclusions": [],
  "independentDisposition": {"reviewer": "example-gate-reviewer", "decision": "hold", "reviewedAt": "2027-01-01T01:00:00Z"},
  "ownerDecision": {"owner": "example-project-owner", "decision": "held", "decidedAt": "2027-01-01T01:05:00Z"},
  "recheck": {"owner": "example-maintainer", "condition": "Obtain actual accessibility and complete cold/warm benchmark evidence; reconcile the full ledger."}
}
```

| Contrasting review | Correct disposition |
| --- | --- |
| The candidate now identifies build B, but the benchmark receipt still carries build A's digest/trace. | Ineligible for build B, even with a valid schema, a Pass status, or a newer timestamp. Keep build A's historical receipt; mark the build B row missing and hold it pending a matching run. |
| A required browser/accessibility row is relabeled Not applicable without an approved scope decision. | Reject the exclusion. Keep the required row Not run and hold acceptance pending the actual evidence or an explicit reviewed scope change. |
| A new Pass linked after a Fail has no independent comparison of the failure's fixture, exact build, procedure, and rerun evidence. | Preserve both records and hold the affected acceptance; record independent failure resolution before the new result can satisfy the row. |
| All scoped rows become eligible and the owner accepts this gate. | Acceptance applies only to this scope and revision. Separate release approval is still required. |
