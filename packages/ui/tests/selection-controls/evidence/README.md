# UI-007 exact scoped selection evidence

Fresh joined source `20ac4902685a042e49ac4cef11342eebc1a0e261` /
`e1d85222322a2efdf03028d6e67d55465b4c777d` used the exact pinned Bun and
sandboxed Chromium. All 25 observed states passed with stable actual AX roles,
names and pressed/checked values, explicit Off/On/Mixed cues including when
all cue/control paints were deliberately equalized, and the 39 captured trusted
pointer/key events across 14 input actions. Eleven host proposals included four
whose adoption the host withheld; disabled pointer and checkbox Enter events
made no proposal. Two local test-only SDK agent proposals were accepted and three
were refused. No global theme, document, external agent or device work is
qualified. The four actual screenshots are light, dark, equalized and forced
colors; focus and state remain explicit. Physical screen-reader speech is
Not run.

The earlier isolated source `bf4f58a7959b3a71cd370d7f5d4497a4dc3b6580` /
`38d488519005e18562dc15a1a44e772fd2de8e1b` passed 25 scoped source-relative
observations before the public entry or new trusted-input guard. Its actual raw
and compiler metadata are preserved separately (not relabeled); all four actual
screenshot bytes matched the current screenshots. Both receipts and both
compiler metadata files use deterministic, lossless gzip. The current uncompressed
browser receipt is 351,369 bytes; the earlier one is 342,377 bytes.

The exact current raw, packed and source hashes, historical pins, actual
pre-runtime Not run controls and pinned local tool identities are recorded in
[qualification-v1.json](qualification-v1.json). Verification logs are stored as
a lossless gzip JSON map of original UTF-8 text with each original byte extent
and digest; private absolute-path RED logs retain original pins and finite
diagnostic, not raw local paths. No broad CI, package, runtime or device claim.
