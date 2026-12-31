# WASM-014 exact retained original synthetic comparison

See the [decision and scoped results](../../../../../docs/architecture/decisions/wasm-command-framing.md)
and [predeclared procedure](../README.md). The [archive manifest](archive-manifest-v1.json)
pins every original complete JSON receipt, chronological raw JSONL extent and
part, source/host/build inputs, prior actual producer/approved identity and
safe process logs. No artifact binary, historical producer command paths,
or external/user data is retained here. Earlier artifact build and actual new
browser execution are distinct. `formal-summary.json` is an exact value
projection of the successful protocol2 receipt's `summary`, not remeasurement.

The archive parts were gzip-compressed at level 9, mtime 0, empty filename,
keeping the original raw bytes complete and in order. Every receipt is one
lossless gzip member and every attempts file is reconstructed by ordered
concatenation of decompressed complete-line parts; no semantic projection of
the raw observations. The empty Not run attempts file has zero parts.
The original initial pure failing test log contains a local absolute path:
the actual log's digest and explicit observed test failure are retained,
rather than publishing that raw path. Other retained logs are exact UTF-8.

Verify every archived packed/raw part and reconstruction by running from
this directory:

```sh
python3 -B - <<'PY'
import gzip, hashlib, json
from pathlib import Path
def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
def unpack(info):
    packed = Path(info["file"]).read_bytes()
    assert pin(packed) == info["packed"]
    raw = gzip.decompress(packed)
    assert pin(raw) == info["raw"]
    return raw
m = json.loads(Path("archive-manifest-v1.json").read_bytes())
for name, expected in m["otherFiles"].items():
    assert pin(Path(name).read_bytes()) == expected
for run in m["runs"]:
    receipt = json.loads(unpack(run["receipt"]))
    attempts = b"".join(unpack(part) for part in run["attempts"]["parts"])
    assert pin(attempts) == run["attempts"]["raw"]
    assert len(attempts.splitlines()) == run["attempts"]["lineCount"]
    assert receipt["actualStatus"] == run["actualStatus"]
    if run["attempts"]["lineCount"]:
        assert receipt["attemptsFile"] == pin(attempts)
    if run["id"] == "protocol2-formal":
        assert receipt["summary"] == json.loads(
            Path("formal-summary.json").read_bytes()
        )
    print(run["id"], run["actualStatus"], run["admittedPairs"],
          run["attempts"]["lineCount"], run["unattemptedCount"])
PY
```

To execute a *new* qualification, use the exact clean measured procedure
tree recorded in the manifest (the equivalent hosted tree when its Git
commit ID differs), the earlier verified ordinary artifact with exact
manifest, approved record and actual producer receipt pinned here, and the
authorized exact Chromium/Playwright environment. Rebuild or obtain the
same reviewed artifact through the accepted producer/verifier, never assume
a new build output matches an earlier receipt. The runner deliberately
refuses identity drift; a different artifact needs a separately scoped
predeclared comparison, not a forced match. Run from the repository root
using the actual verified environment paths and new external empty receipt
directories (not the retained evidence):

```sh
"$PYTHON_WITH_PLAYWRIGHT" -B tests/browser/wasm/command-framing/run-framing.py \
  --mode calibration --artifact-root "$ARTIFACT_ROOT" \
  --approved-record "$APPROVED_RECORD" --producer-receipt "$PRODUCER_RECEIPT" \
  --browser-executable "$VERIFIED_BROWSER" --receipt-dir "$NEW_CALIBRATION"
# Independently verify the complete calibration before a new formal run.
"$PYTHON_WITH_PLAYWRIGHT" -B tests/browser/wasm/command-framing/run-framing.py \
  --mode formal --artifact-root "$ARTIFACT_ROOT" \
  --approved-record "$APPROVED_RECORD" --producer-receipt "$PRODUCER_RECEIPT" \
  --browser-executable "$VERIFIED_BROWSER" \
  --calibration-receipt "$NEW_CALIBRATION/receipt.json" \
  --receipt-dir "$NEW_FORMAL"
```

Do not concatenate different protocol attempts or treat new measurements
as the original recorded ones. The retained exact numeric values and original
clock readings describe the scoped actual run only.
