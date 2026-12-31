# REACT-004 private local React SSR and hydration qualification

This scoped candidate deliberately uses a detached **private generated artifact**, not a root Bun workspace registration or a package published to any registry. The reviewed manifest template is `packages/react/packaging/manifest-v1.json`, materialized as the actual private tarball `package.json` with named root ESM and generated declarations and the exact tested React 19.3.1, React DOM 19.3.1 and already qualified local SDK 0.0.0 peers. A canonical `packages/react/package.json`, standalone DOM package, broader public exports and distribution remain separate unqualified registration/release work; the root lock and existing React/DOM/SDK sources are unchanged.

```tsx
import { HydratedEditorSurface, type HydrationBinding } from "solace-react";

// The consumer, not the adapter, owns a checked SDK session and engine.
const binding: HydrationBinding = { kind: "pending" };
<HydratedEditorSurface binding={binding} label="Document" editable={false} />;
```

The server and first client hydration render only a deterministic disabled status placeholder. After the client commits, the host supplies a caller-owned checked session or the explicit missing/incompatible disposition. The existing React lifecycle mounts the existing DOM adapter; the SSR wrapper does not open, initialize, close, or retry an engine. A current finite mount failure is an unavailable status and removes the owned attachment, not caller-session disposal. This exact qualification covers the known read-only single unmarked paragraph path, not arbitrary rich blocks or every client lifecycle.

## Actual evidence

- The private compiler mirrors exact accepted React/DOM source, with precisely two mechanical changes in disposable staging: the accepted DOM runtime and type imports from the SDK source path are replaced by external bare `solace-sdk`. The closed output has one React entry and its two reachable public declarations. React and SDK are external and the independent browser bundle contains one actual installed SDK runtime identity. Two unreachable compiler declarations are not shipped. The pinned Bun builder exited successfully with a retained warning omitting its optional generated AOT output; the source strict and independent installed type checker actually passed. No AOT or arbitrary compiler claim.
- Three local artifacts (private React, historical exact SDK and ordinary WASM) installed in two independent frozen offline consumers with exactly six accepted registry rows and the three predeclared local tar integrity/peer rows. The actual original 2,822 cache records remained byte/link-identical; exactly 25 regular local-tar role files and three contained installer aliases were added, no registry rows altered. Installed roles remain exact.
- The separate actual fresh Node process imported the actual installed named React entry and rendered five identical disabled server placeholders under 12 calibrated named browser/global/network/WASM watchpoints, with zero observed accesses and zero host callbacks. React host server renderer was loaded first; this is a scoped access observation, not a general sandbox. Installed strict types and seven exact refused type cases and three real private subpath refusals.
- Real local sandbox Chromium hydrated the exact server markup without mismatch or warning. The separately host-initialized ordinary ABI5 binding opened the original known doc-w, captured exact complete 138-byte SPS1, installed that actual projection into the public SDK stream, explicitly adopted the genuine completion, and displayed the original read-only P1 text ink in a single observed connected native DOM attachment. React unmount removed only the owned DOM, actual native live count stayed one; explicit caller session disposal detached and closed once, and host teardown left zero native live handles. No edit invocation. Genuine missing host binding made no loader call. Separate actual same-extent one-byte-mismatched installed WASM role produced typed artifact-mismatch with one loader attempt and zero native/DOM owners. No retry/fallback/network beyond verified local assets.
- Historical product WASM source 789dcd0 and SDK pack measured 40d7138 are explicitly reused only after exact relevant source/build-input equality to accepted 21501594, not relabeled as a new producer or prior browser pass. Actual consumer source is d6eba67; metadata is separate.
- Three initial actual prelaunch Not run receipts preserve the compiler flag, incomplete local lock, and installed fixture strict errors. A real previous whole browser run completed the semantic scenarios but failed the original blanket post-cache guard; its raw overall Fail is retained. The corrected exact guard checks original registry identity and all three known local-tar cache directories, then the fresh actual complete current Pass. Two further actual tool-prelaunch refusals are Not run, not browser results.

The live acceptance is scoped to the isolated renderer, actual supplied host engine, deterministic SSR/hydration and disabled missing-binding behavior. No canonical root workspace/package registration, public registry/release, general framework or browser/device target, physical AT/IME, performance, editor mutation, arbitrary host authority, or general security claim.

## Reproduce

With this exact measured source, separately approved historical SDK tar/receipt/measured checkout and ordinary ABI5 build, pinned Bun 1.5.0, Node 24.24.0, Chromium 156.0.8078.159, Python Playwright 1.62.0, exact authorized contained cache and a new external directory:

```sh
python3 -B packages/react/tests/ssr-hydration/run-qualification.py --bun-executable "$BUN" --node-executable "$NODE" --browser-executable "$CHROMIUM" --cache-dir "$CACHE" --wasm-build-dir "$APPROVED_WASM_BUILD" --sdk-tar "$SDK_TAR" --sdk-pack-receipt "$SDK_RECEIPT" --sdk-source-dir "$SDK_MEASURED_SOURCE" --receipt-dir "$RECEIPT_DIR"
```

The generated private artifacts are not included as distribution files in this evidence packet; exact identities/roles, projected lock, original raw receipts and actual local verification logs are retained.
