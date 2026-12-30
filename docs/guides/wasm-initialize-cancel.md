# Scoped browser initialization cancellation

[WASM-013 #258](https://github.com/Astraive/Solace/issues/258) exercises
the existing ordinary ABI5 binding using a **test-only single-slot caller
owner**. The fixture does not add a public cancellation API, a Rust
operation, router or framework mount policy. It uses the ordinary genuine
async loader, explicit synchronous known open, close and teardown.

## Ownership and completion

The current caller owns one opaque, fresh attempt identity; the attempt
separately owns any real initialized binding and emitted document handle
until publication. A successful real open does not by itself publish a
session. Publication checks the exact still-current attempt identity
before exposing its binding and handle. Same lexical document ID,
revision and instance-local stamp are not interchangeable authority.

Cancellation first invalidates the exact attempt in the caller slot:

- **Before loader completion:** the slot is empty immediately. The
  outstanding initializer may still finish; this qualification does not
  claim transport cancellation or an early guarantee of cleanup. A late
  real ready binding is verified to have zero native live documents,
  must never open the canceled input, and is explicitly torn down.
- **After real handle emission, before publication:** the caller owns
  the originating binding and exact handle. Close the handle once, observe
  native live count zero while its binding is still live and refuse the
  retired token, then tear down. A delayed host continuation has no
  publication or further cleanup ownership.
- A new valid attempt can proceed after invalidation. A callback or
  cancellation belonging to an old attempt cannot replace or close the
  newer current binding. A successful close/teardown is an observed
  acknowledgement, not a conclusion drawn from losing a JS reference;
  the test owner claims cleanup before the first native release call.
  An exception or uncertain release is not a successful cleanup result:
  do not reenter that release or start a new attempt through this owner.
  A separate pure synthetic caller callback control verifies the
  irreversible claim; it does not simulate or measure a native failure.

The [native handle authority contract](../architecture/contracts/wasm-handles.md)
and [exchange contract](../architecture/contracts/wasm-exchange.md)
remain unchanged. The closed facade returns zero for its own closed
state; that observation is distinct from actual native live count zero
measured **before** teardown. This is not a memory reclamation or
resource measurement beyond the scoped live-session/explicit-release
observations.

## Actual deterministic contrasts

The [fixture admission](../../tests/fixtures/wasm/initialize-cancel-v1/fixture-v1.json)
reuses three independently authored 399-byte known documents A, B and C
with the same lexical `doc-w/P1` identities and different text.

1. A real local HTTP response gate holds A's WASM bytes before its
   initialization can finish. Cancel the attempt, initialize/open and
   publish a fresh C, then release the actual HTTP response. Late A
   really initializes but opens no handle and is torn down. C remains
   the exact same handle and lineage, with unchanged text `new` and
   initial revision zero.
2. B actually initializes and emits a real handle; a host continuation
   gate holds publication. Cancel and close B, verify zero live
   documents before its originating binding teardown, and publish fresh
   C. Resume the old continuation: it cannot publish B. The retired
   and foreign token reads refuse with the exact finite invalid-handle
   diagnostic, and C is unchanged.
3. Independently repeat actual fresh A, B and C open and close in order,
   comparing their exact initial states and distinct handle/lineage
   identities and isolating old tokens. No prior document is credited
   as a new accepted edit.

There is no mocked registry, substituted WASM instance, sleep-based
race ordering, external service or hidden retry. The real sandboxed
browser receipt records the HTTP gate and request/byte inventory, all
ordered caller events, actual loader/open/close/teardown outcomes,
before-teardown native counts, stale/foreign diagnostic and current
observations. The fixture owner is not a reusable production API.

## Reproduce

Build the exact clean accepted ordinary product source listed in the
[qualification record](../../tests/fixtures/wasm/initialize-cancel-v1/qualification-v1.json)
using pinned offline prerequisites from [contributor preflight](contributor-preflight.md):

```sh
python3 scripts/build-wasm-bootstrap.py --scope wasm007-explicit-exchange-v1 \
  --receipt-dir "$ARTIFACT_BUILD" --toolchain-dir "$RUST_BIN" \
  --wasm-bindgen-bin "$BINDGEN" --bun-bin "$BUN" --cargo-cache-dir "$CARGO_CACHE"
```

From the named separate clean measured consumer source, use this fresh
outside-repository output directory and actual pinned sandboxed Chromium:

```sh
SOLACE_CANCEL_PRODUCER_ROOT="$PRODUCER_ROOT" \
SOLACE_CANCEL_ARTIFACT_BUILD="$ARTIFACT_BUILD" \
SOLACE_BROWSER_EXECUTABLE="$BROWSER" \
SOLACE_BROWSER_RECEIPT_DIR="$ACTUAL_RECEIPT" \
"$BUN" test --no-install tests/browser/wasm/initialize-cancel.test.ts
```

The runner verifies exact accepted producer revision/tree, all source
locks, approved artifact identity, actual producer byte roles and
tracked input/admission pins, and permits only the scoped verification
paths in the separately measured consumer. It refuses a stale source
pair and optimized assertions before runtime (the corresponding actual
negative receipts remain **Not run**). The corrected actual browser
source is separate from the subsequent type-only declaration and
qualification record. It rechecks all identities after
runtime. Reproduction on a later source needs reviewed evidence, not a
claim that an earlier artifact was built from that later tree.
