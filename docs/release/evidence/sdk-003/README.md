# SDK-003 — Isolated injected session lifecycle

[SDK-003](https://github.com/Astraive/Solace/issues/169) implements a
headless, caller-injected lifecycle facade. It preserves the existing
private SDK package and semantic identity `sdk-session-v1`. It does not
choose a binding, interpret a document, or construct another editing
engine. The caller retains its factory; each admitted session takes
exclusive ownership of its distinct returned port. The application can
switch between independent session references, never retarget an
existing handle.

The package entry exports `openSession`, `SessionLifecycleError`, the
existing identity, and their associated binding and lifecycle types.
A successful public open returns the exact initial opaque
document/lineage/revision context, profile, lifecycle state and
idempotent `dispose()`. No raw port or generic command/capture/observer
method is exposed. A session begins `open-needs-snapshot`; the
source-internal lifecycle test seams require an explicit binding
capture and an admitted baseline callback before any recording
operation. They do not implement actual model projection, typed
portable commands, compact record validation or reconciled document
observation. Those remain separate SDK-004 and subsequent tickets.

The scoped operation gate serializes one binding operation at a time
with the exact last admitted context. An actual operation leaves the
facade seeking a new baseline rather than inventing an installed
successor projection. The private lifecycle notification seam scopes
owned binding notifications to one document/lineage, delays delivery
until the active operation settles, detaches observers and refuses
ambiguous deliveries; its small count limits are **not** the future
public document observer queue/byte contract. Payload ownership belongs
to the injected port. Closing invalidates new work and delivery
immediately, detaches once, waits for admitted work to settle and
releases the port exactly once. Unknown failed release reserves that
lineage within the same factory; no guessed second close or alias.
A duplicate already-live port/lineage is refused, never released on
the assumption that it is a new resource. Independent factory
recovery owns ambiguous handle admission/cleanup. After successful
cleanup the factory is responsible for issuing a fresh lineage for a
new port; the SDK does not accumulate unbounded successful-history
tombstones.

## Actual scoped tests

The actual evaluated clean source is
`f3f09ca8c77a9d6d8de23de16cf67f851fac22e6`, tree
`e880a90922653a95e67ee63fc24b747e5f399a4e`. Run the existing pinned
Bun package/root checks, and the source-checkout local pack runner. Set
the four shell variables to the exact verified Bun binary, observed Node
binary, verified local Bun cache directory and a fresh absent external
receipt directory before running:

```sh
(cd packages/sdk && bun run test)
bun run test:bootstrap
python3 packages/sdk/test/verify-packed.py \
  --bun "$BUN" --node "$NODE" \
  --bun-cache "$CACHE" \
  --receipt-dir "$RECEIPT_DIR"
```

The [qualification](qualification-v1.json), [actual packed
receipt](packed-lifecycle-receipt.json) and [declared graph](declared-graph.json)
retain these actual observations:

- 16 lifecycle recording-binding tests and 23 headless fence tests
  (39/39), root bootstrap 17/17, hook tests 19/19 and strict existing
  test-kit types. No SDK-003 root lock change; zero SDK dependency
  edges in the actual declared workspace graph.
- Two independent actual recording documents A and B each contain
  block ID P1. Editing A once changes its revision, history and
  event; the exact B capture/history/notifications remain unchanged.
  A double disposal returns one cleanup promise, releases once and
  ignores a deliberately retained late callback. B subsequently
  performs its own recording edit. Wrong scope, busy, pre-entry,
  capture race, cancellation and ambiguous failed cleanup controls
  refuse without closing another live handle.
- Actual private tarball 2,792 bytes, four regular files: manifest,
  built ESM, index declaration and its required local session
  declaration. The tarball contains no raw source, generated AOT
  source, separate internal runtime module, DOM/UI or concrete
  engine artifact. Explicit package exports contain only the
  public root entry.
- Separate actual installed Node 24.24.0 and Bun 1.5.0 consumers
  import by package name, DOM-free. A recording factory opens and
  disposes the public facade with exactly one detach/release and
  zero capture/invoke calls. Strict installed declarations accept
  the public interface; wrong identity fails TS2322 and an attempt
  to select the private operation from the public entry fails TS2305.
  Real forbidden React prepack refuses before any dist or tar output.
  The historical SDK-002 receipt remains bound to its earlier
  **identity-only** measured source; replay it at that source.

These observations qualify recording-binding session ownership only;
no actual Rust/WASM/native binding, portable editing/selection/history
implementation, renderer, browser runtime, account, file I/O,
registry publication or broader product/platform support is claimed.
