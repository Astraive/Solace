# Native mixed engine trace, revision 1

Original synthetic [CORE-026](https://github.com/Astraive/Solace/issues/107)
reference. `inputs.rs` fixes the initial document, caller input sequence and
ordered commands independently of `mod.rs`'s authored literal oracle. Neither
derives reference outcomes from the product under test. Before the native
run, check the committed two exact input identities in `manifest-v1.json`:

```sh
python3 - <<'PY'
import hashlib, json, pathlib
m = json.loads(pathlib.Path(
    "crates/solace-core/tests/trace_replay_fixtures/manifest-v1.json"
).read_text())
f = m["fixture"]
assert m["schemaVersion"] == 1
assert (f["id"], f["revision"]) == ("native-mixed-engine-trace", 1)
assert f["provenance"]["kind"] == "original-synthetic"
assert f["provenance"]["redistributionPermitted"] is True
assert f["targets"] == ["rust-native-debug", "rust-native-release"]
assert [x["label"] for x in f["inputs"]] == ["inputs", "oracle"]
for x in f["inputs"]:
    path = pathlib.Path(x["path"])
    expected = "inputs.rs" if x["label"] == "inputs" else "mod.rs"
    assert path == pathlib.Path("crates/solace-core/tests/trace_replay_fixtures") / expected
    assert not path.is_symlink() and path.resolve().is_relative_to(pathlib.Path.cwd())
    data = path.read_bytes()
    assert (len(data), hashlib.sha256(data).hexdigest()) == (x["byteLength"], x["sha256"])
print("native-mixed-engine-trace@1 input identities verified")
PY
cargo test -p solace-core --test trace_replay --locked -- --nocapture
cargo test -p solace-core --test trace_replay --locked --release -- --nocapture
```

Use the exact locked toolchain/dependencies selected by the repository and
report the actual source revision and target configuration separately.
Procedure: Rust integration test `trace_replay.rs` (pin its exact digest from
the run). This is a native engine verification fixture, not a portable
renderer schema or interchange format. No browser/WASM, DOM, real device,
remote deployment, broad Unicode repertoire, IME or performance is claimed.

## Independent accounting

The expected groups use the accepted
[history-record accounting v1](../../../../docs/architecture/contracts/history-record-accounting.md).
Original accepted revisions 8 (insert), 9 (move), 10 (replace + two marks),
17 (delete), 19 (property) have independently calculated logical charges
415, 453, 737, 423 and 277 respectively. Charge each row pair's stable ID,
before/after option tags and exact block images; count child IDs, scalar
text and individual mark runs/sets with their length/count prefixes; count
one directional record's rows plus root-list option twice; add transaction
header (28), group header (15) and before/after endpoint records. Caret P1
charges 25, backward range 50 and two unresolved endpoints 10.

The insertion group has two records: G1 old/new child lists and absent/new G3;
then G3 old/new children and absent/new P3. The move records G3 plus both
affected parent images. Formatting records three exact P3 pairs (unmarked
`solar ink` → unmarked `solar wind` → bold region → canonical two runs).
Delete records the G2 parent plus the two removed rows; divergent property
records H1 level 2 → 3. None changes the root list. Each command is a separate
group; actual LIFO undo/redo moves original groups unchanged between stacks
while every accepted replay receives a new revision. Only actual new Changed
clears redo. Full hidden group IDs are not a public API: the oracle checks
depth, exact aggregate logical bytes, public top original revision and
contents/order through each real undo/redo result.

Seven specialized history transitions provide real replay metadata but no
successful ordinary compact records; explicit snapshot recovery is a separate
CORE-025 scope. The actual native test obtains one initial immutable
capture and one explicit fresh capture after each specialized transition.
It compares the full captured document and scope/revision against the
same original successor oracle, proves previously held views unchanged,
and verifies the read leaves local undo/redo, receipt queues, and current
revision untouched. The test reader uses actual contiguous compact
receipt contexts after explicit adoption, refuses an unrecovered stale
base and refuses duplicate deltas; it is not a complete renderer/portable
consumer implementation. A native trace must not fabricate missing records.
The two additional mismatch controls alter expected recovered text and
the expected wrong-base refusal at the exact named operation.
