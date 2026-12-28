# Editor and embeddable SDK surfaces

The document is the primary work surface. Keep editing comfortable in
both long writing sessions and compact embeds, without making the editor
depend on workspace navigation, account, persistence or service state.
Follow [SDK and adapter boundaries](../../architecture/sdk-and-adapters.md),
[engine contracts](../../architecture/document-engine.md) and
[workspace ownership](../../architecture/decisions/workspace-boundaries.md).

## Composing an editor

- Preserve a clear document/content region. Keep actions near their
  context: block actions near the block, text formatting near relevant
  selection, broader navigation and settings outside the editing flow.
  Avoid permanent toolbars or rails without a real purpose.
- The optional composed editor's defaults must not become mandatory
  chrome for custom hosts. Use documented public entrypoints and host
  configuration; the headless SDK and Rust core never import UI
  components, visual design tokens or visual libraries.
- Do not treat a selection, viewport, font or render coordinate as
  canonical document state. Retain stable identities and follow review
  contracts for caret, history, change-set and recovery semantics.
- Make menu, command picker, toolbar and block actions familiar and
  discoverable. Provide labels/search when icon-only meaning is
  ambiguous. Read and follow the
  [first-party icon grammar](../../design/icon-grammar.md);
  prefer named text controls where a glyph has not qualified.
- Preserve focused/composing content and selection endpoints through
  layout changes. Do not hide an active cursor behind sticky controls,
  replace DOM identity unnecessarily or block editing to animate chrome.
  Follow the actual adapter's accepted IME, keyboard, focus and input
  contract rather than simulating selection or guessing geometry.
- Follow the [neutral editor accessibility smoke](../review/editor-accessibility-smoke.md).
  Where reordering is supported, provide both a keyboard action and a
  click/tap-only non-drag Move path with the same validated semantics.

## States that matter for editing

An edit accepted locally is not a durable save or sync acknowledgement.
Use explicit state when showing pending, saved, offline, read-only,
unauthorized, invalid, conflicting, disconnected or recovering behavior.
Do not put a success mark on an optimistic change that still needs
authority or acknowledgement. Surface rejected edits in a useful form
without moving focus unexpectedly or destroying recoverable text.

Do not create an automatic retry/synchronization path in the UI or SDK
example. The approved application and engine command paths own
authorization, revision continuity, validation and recovery. Preserve the
host's decision about storage and identity. A demonstration must not
send or alter real user material unless explicitly in scope.

## SDK documentation and playgrounds

The SDK remains a separate public-consumer candidate.

- Show one clear integration journey per example, rather than every
  possible extension in one screen. Keep examples understandable
  without proprietary app shell or workspace state.
- Clearly distinguish a schematic, local source example, packed consumer
  and shipped supported API. Do not show invented install commands,
  registry names or accessible controls as working when the actual
  artifact is unavailable.
- Once an installable candidate exists, build a standalone consumer
  using only approved exports and actual supplied binding. Test the
  relevant edit, failure and teardown. A monorepo source import or type
  check is not proof that another developer can install or use the SDK.
- Keep actual document behavior intact while customizing chrome. External
  hosts may use their own visual material through permitted inputs
  without forking Solace or importing private internals. TONY is an
  external optional consumer, as specified in
  [INT-001](../../integrations/tony-boundary.md).

Reference review lessons: task-oriented UI composition (affectUI,
No Slop UI), focused hierarchy (frontend-design), and real interaction
and finish checks (Impeccable). See the
[reference index](../references/upstream-index.md).
