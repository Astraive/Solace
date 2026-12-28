# SDK and adapters

**Status: proposed.** Names and signatures are illustrative; no package names or APIs are shipped.

## TypeScript boundary

Provide the same typed command and document contracts to framework wrappers and standalone hosts. The core adapter receives an engine handle, exposes explicit operations and transactions, and subscribes to ordered changes. Hosts own the editor container and optional persistence; selecting a framework does not change the file format or operation semantics.

Expose documented, versioned extension points for block schemas, commands, renderers, and import/export. Schema validation and engine invariants remain in force when an extension is installed. Presentation plugins should not implicitly grant file, network, or storage access. Make extension loading opt-in; do not require heavy blocks, syntax highlighting, or embeds on the initial editor path.

## Web rendering and input

- Keep the DOM adapter in TypeScript, with the browser responsible for text rendering, accessibility and platform input. React is an adapter for lifecycle, components, and host integration, not a dependency of the model.
- Reconcile changes at block granularity. Preserve stable DOM identity for focused or composing content; do not remount or rebuild the whole page on ordinary edits.
- Evaluate variable-height virtualization for long documents. Keep active composition and selection endpoints mounted, and design cross-block selection, scrolling, focus, clipboard, and accessible navigation before shipping the optimized path. Provide a supported alternative if virtualization breaks any required behavior.
- Keep synchronous work on the edit path bounded. Move expensive indexing, import and export, and deferred media work off that path; do not put a worker round-trip between a keystroke and its visible result without measuring the impact.
- Translate OS or browser composition state, clipboard formats, keyboard shortcuts, pointer interactions, and selection anchors explicitly. Test Unicode, right-to-left, screen-reader, native selection, and undo behavior instead of only simulating keyboard events.

The [monochrome design system and original icons](../standards/design-system.md)
are optional visual layers. They do not belong in the headless SDK or in
the edit path.

## Native mobile path

The initial proposal is React Native and Expo for navigation and surrounding UI, with a native editor surface using platform text primitives on iOS and Android. Rust native bindings reuse the document contract; typed, small edit operations cross the platform boundary. Avoid a controlled text input per rendered block or full-document message per edit. Exact Swift/Kotlin, renderer and bridge choices are contingent on prototype measurements.

Native support needs release builds on actual devices. Desktop viewport emulation can check layout, not native input, dropped frames, memory limits, screen-reader behavior, or keyboard and selection semantics.

## Consumer gates

A standalone TypeScript consumer must run without workspace infrastructure. The first React app proves the adapter independently; the workspace and TONY must use documented interfaces. Additional adapters need their own integration and accessibility tests. Check production bundle initialization, copy/paste and focus, edit stability under large documents, and extension compatibility before widening the support matrix.
