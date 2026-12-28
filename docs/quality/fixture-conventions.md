# Deterministic fixture conventions

**Status: proposed evidence policy ([QA-001](https://github.com/Astraive/Solace/issues/47)).**
This defines what a future fixture manifest must record. It does not add a
registry, schema, runner, product fixture, or verification result. Follow the
[editor fixture policy](../project/management/delivery/editor-fixtures.md)
and attach actual observations as distinct
[deterministic records](../project/management/delivery/evidence-records.md)
and [run receipts](../project/management/delivery/verification-receipts.md).

## Identify and reproduce each revision

| Record field | Convention |
| --- | --- |
| Fixture ID | Stable lowercase kebab-case scenario name, independent of a filename, target, and the issue's display title. An ID represents one purpose; a materially different purpose gets a new ID. |
| Fixture revision | Positive integer, beginning at 1, immutable once referenced. Add a new revision when input bytes, generation, permitted uses, expected observation, or calibration changes; keep prior revisions readable. Cite the pair, e.g. `evidence-text-calibration@1`. |
| Input identity | List each input's repository-relative locator or reproducible generated/imported locator, byte size, and lowercase hexadecimal SHA-256 of exact bytes. Keep file order explicit when meaningful. Text hashes include encoding, line endings, and final newline; no digest-time normalization. |
| Generation or import | For generated data pin the source revision, generator version, seed, parameters, dependencies, and output ordering/encoding. For imported data pin the origin and version and record how the input was obtained. An independent runner must regenerate or obtain the exact bytes and check the size and digest. |
| Source and use permission | Record creator or provenance, license or explicit permission reference, permitted run targets, and whether redistribution is permitted. Original synthetic data is preferred. If use is approved but redistribution is not, record the approved access/reproduction route, not the bytes. Unclear permission, private/user data, secrets, and unredacted traces are inadmissible. |
| Expected observation | Predeclare the operation boundary, compared fields/checkpoints, exact or explicitly normalized comparison, contrasting outcome, and what this case does not prove. For rejected edits include absence of partial effects, not just an error code. For a performance workload predeclare how correctness and comparison are checked; measured timings belong in the receipt, not the fixture. |
| Scope and calibration | Identify applicable criterion and target modes; pair a reference with a contrasting case that would expose a false Pass. State which mismatch, stale identity, or incomplete observation it detects and the expected disposition. Calibration deliberately exercises the check, not an unqualified product target. |

Fixture and procedure revisions are separate, and neither identifies an
artifact or target. A run receipt pins all four independently: fixture
ID/revision/digests, procedure revision, artifact/source identity, and exact
target/configuration. For shared parity, use the same immutable fixture and
consumer-independent expected checkpoints on each applicable target; do not
rewrite expected output independently until the engines agree. Do not
capture sample results as expectations after the run.

## Admission sequence

Apply the [provenance and public-evidence policy](fixture-provenance.md) before
placing inputs or results in a public registry, repository, CI output, or
review thread. Admission to an approved private run does not allow public
redistribution.

1. Match the fixture to the criterion, verify explicit permission for this use,
   and compare every required input's bytes to its pinned size and digest.
   Missing, mismatched, unverifiable, or disallowed inputs cannot support
   a product verdict. Record a required run blocked before execution as
   **Not run** with the reason and owner; never substitute another fixture.
2. Run the reference and contrast through the declared production boundary.
   Capture expected and actual observations. An intentional refusal may
   support **Pass** only when the exact refusal and state preservation are
   observed by the applicable production path. An observed deviation is a
   **Fail**; incomplete observation cannot support Pass.
3. Run the calibration where applicable, separately from the product verdict.
   If an altered or incomplete observation is accepted as a passing product
   result, hold the dependent acceptance until the checker is corrected and
   the affected evidence is reproduced.
4. Preserve revision references and the safe evidence needed for independent
   reproduction. Recheck affected criteria when changing the source,
   procedure, fixture, artifact, or target. Keep private evidence out of
   public issues and retain prior failed observations without relabeling them.

## Synthetic review examples (not product evidence)

These inline byte strings are authored for this documentation example. Use is
limited here to calibrating identity and expected-observation review;
the example registers no product fixture. ASCII shown as escaped bytes
below means UTF-8 with no byte-order mark.

| Case | Bytes/identity | Expected review result |
| --- | --- | --- |
| Reference identity | `evidence-text-calibration@1`, bytes `hello\n`, size 6, SHA-256 `5891b5b522d5df086d0ff0b110fbd9d21bb4fc7163af34d08286a2e846f6be03` | Identity matches. This is not evidence of the editor's behavior. |
| Missing final LF | Present `hello` (5 bytes; SHA-256 `2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824`) as the same revision | Reject the changed input before the run. Any required product row remains Not run. |
| Unobserved end | Reference input matches, but the receipt omits the named post-edit checkpoint | The digest proves input identity only. Reject a Pass; record incomplete evidence and hold mandatory acceptance pending a full capture. |

A future editor case should be equally specific: for invalid-range rejection,
record the declared pre-state, expected typed refusal, unchanged canonical
document, revision and history, then capture each field. A success flag or a
matching digest alone cannot carry those observations.
