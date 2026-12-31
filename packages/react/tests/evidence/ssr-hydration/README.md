# REACT-004 current joined private local SSR and hydration qualification

This independently reviewed **private generated artifact** uses the exact detached manifest template `packages/react/packaging/manifest-v1.json`, materialized as the real packed/installed `package.json` with root named ESM, generated reachable declarations and exact tested React/ReactDOM 19.3.1 and SDK 0.0.0 peers. No canonical root React or DOM workspace package registration, dependency/lock changes, standalone DOM distribution or public registry release is claimed.

```tsx
import { HydratedEditorSurface, type HydrationBinding } from "solace-react";
const binding: HydrationBinding = { kind: "pending" };
<HydratedEditorSurface binding={binding} label="Document" editable={false} />;
```

Server and first hydration render the same deterministic disabled status. After the client commit, only the caller provides an already-open checked SDK session or visible missing/incompatible disposition; React never initializes or closes the engine. Existing React/DOM lifecycle and SDK authority remain the owner of mounted DOM and checked session respectively.

## Current accepted DOM integration

The actual #176 normal accepted source 93ee660 changed both consumed DOM mount/reconcile files. The earlier complete #207 proof on 21501594 is **not** reattributed to current. Its entire exact originally sealed evidence is preserved under [prior-21501594](prior-21501594/README.md), including the authentic prelaunch Not run, real overall Fail from the old blanket cache post-check and subsequent complete prior Pass.

The independent joined basis preserves the original expected-only A-ink fixture and all historical pins, checks all 22 current accepted pins and exactly two consumed changes, and explicitly pins the unconsumed newly added selection-map source. The current actual compiler mirrors the five exact source inputs; only the two accepted DOM SDK source import specifiers are mechanically changed in disposable staging to bare installed `solace-sdk`. The current actual generated React JS changed accordingly (33,605 bytes), while root/hydrated d.ts roles and package manifest remain identical; three unreachable compiler-only declarations, including new reconcile.d.ts, are not shipped. The successful pinned Bun build retains its optional AOT omission warning; actual source and independently installed strict checks passed. No AOT, raw selection mapper API or duplicate SDK owner.

## Actual current evidence

- Two actual fresh external frozen consumers: private React tar 8,913 bytes, exact historical local SDK and ordinary ABI5 WASM tar, six approved registry rows and exact local SRI/peer rows. All installed regular member bytes and installer metadata match all three tars. Original 2,822 cache rows unchanged with exactly 25 known regular local tar cache roles and three contained aliases; no registry changes or fallback.
- Actual named Node import and five deterministic disabled SSR renders under 12 calibrated named global/browser/network/WASM access traps, zero observed accesses and callbacks, explicit host React/server renderer loaded first. This is not a network/security sandbox. Actual installed strict types (114 checked files), seven exact type refusals and three actual private subpath refusals.
- Real local sandbox Chromium current positive: deterministic server markup hydrates with no recoverable error/console warning; host opens the original known doc-w, receives exact complete 138-byte SPS1, installs the actual checked SDK projection then explicitly adopts genuine completion. Exactly one observed read-only owned DOM paragraph shows ink. React unmount removes the owned DOM and leaves native live1; explicit host session detach/close once then teardown leaves native live0, zero edit invokes. Missing host makes no loader call; a separate actual same-extent one-byte installed WASM mismatch returns artifact-mismatch with one loader and zero native/DOM owner. No fallback or retry. These current semantic observations match the independently expected literal and earlier scoped actual rows (network completion order can differ).
- Historical exact 789dcd0 ordinary build and 40d7138 SDK pack remain separately attributed. Current actual consumer is acf087a, preceding full current proof d6eba67 is explicitly historical. Earlier actual failures not rewritten. Two current finite tool-prelaunch controls are Not run, not browser successes.

This satisfies the explicitly scoped isolated renderer, supplied real host-engine SSR/hydration and missing-binding criteria for the private artifact. It does not qualify canonical workspace registration, public distribution, arbitrary React versions or framework/device, physical AT/IME, editor mutation/history/selection-mapper support, performance or broad security.

Reproduce using the exact measured joined source, independently admitted current accepted DOM basis and historical approved local artifacts, pinned Bun 1.5.0/Node 24.24.0/Chromium 156.0.8078.159/Python Playwright 1.62.0, exact authorized cache and new external receipt directory:

```sh
python3 -B packages/react/tests/ssr-hydration/run-qualification.py --bun-executable "$BUN" --node-executable "$NODE" --browser-executable "$CHROMIUM" --cache-dir "$CACHE" --wasm-build-dir "$APPROVED_WASM_BUILD" --sdk-tar "$SDK_TAR" --sdk-pack-receipt "$SDK_RECEIPT" --sdk-source-dir "$SDK_MEASURED_SOURCE" --receipt-dir "$RECEIPT_DIR"
```
