# Verification receipts

Use one independently checkable record per criterion and target (or link a matrix with one row per pair). A clean build does not prove an edit round trip; an emulator does not prove device performance.

```text
Issue and criterion:
Commit / artifact version and digest:
Platform, hardware, OS / browser, build mode:
Fixture ID, exact commands, configuration:
Expected result:
Observed result / raw measurements:
Run status and reason: Pass | Fail | Not run | Not applicable
Evidence URL or sanitized excerpt:
Reviewer and follow-up:
```

For benchmark claims name the workload and selection pattern, document size, sample count and percentiles, cold/warm setup, comparable baseline revision, input-to-paint versus engine time, memory method, dropped frames and hardware. Use the [benchmark guide](../../../guides/benchmarking.md) for comparable workloads. Use synthetic files and redact identifiers. Check reproducibility before reusing a receipt on a new revision.
