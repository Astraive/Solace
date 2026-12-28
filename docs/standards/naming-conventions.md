# Solace naming conventions

Use **Solace** in prose and the exact `Astraive/Solace` case in GitHub
links. The examples below describe conventions, not published package names,
working commands, or supported interfaces.

## Paths and branches

- Use lowercase kebab-case for ordinary directories, prose Markdown files,
  and scripts: `document-engine/`, `adapter-contract.md`.
- Keep conventional fixed names such as `README.md`, `AGENTS.md`,
  `Cargo.toml`, `package.json`, `bun.lock`, and `tsconfig.json`. The language-specific
  filename rules below take precedence; avoid paths differing only by case.
- Use slash-separated branch names with kebab-case segments, such as
  `docs/adapter-contract`. Commit subjects use `type(scope): msg` or
  `type(scope): msg [TICKET-ID]` for a real ticket only. Follow the
  [contribution and attribution rules](../../CONTRIBUTING.md#commits-and-attribution).

## Source identifiers

| Entity | Convention | Example |
| --- | --- | --- |
| Cargo crate name, feature | kebab-case | `solace-core`, `wasm-bindings` |
| Rust module, module directory, source file | snake_case | `block_store`, `block_store/`, `block_store.rs` |
| Rust structs, enums, traits, variants, type aliases, type parameters | PascalCase | `DocumentStore`, `InsertBlock`, `T` |
| Rust functions, methods, fields, local variables, macros | snake_case | `apply_transaction`, `block_id` |
| Rust lifetimes | lowercase | `'a`, `'ctx` |
| Rust and TypeScript constants, environment variables | SCREAMING_SNAKE_CASE when fixed and public or configuration-level | `MAX_BLOCK_DEPTH`, `SOLACE_DATA_DIR` |
| TypeScript package name, ordinary non-component file | kebab-case | `solace-sdk`, `document-store.ts` |
| TypeScript class, interface, type and component | PascalCase | `BlockSnapshot`, `EditorSurface` |
| TypeScript functions, values, methods and fields | camelCase | `applyTransaction`, `blockId` |
| React component file, hook file | PascalCase for component; camelCase prefixed with `use` for hook | `EditorSurface.tsx`, `useEditorSelection.ts` |
| SVG glyph source | kebab-case concept name | `insert-block.svg` |
| Swift and Kotlin types, methods and fields | platform conventions: PascalCase types; lower camelCase members | `EditorSurface`, `updateSelection` |
| Swift and Kotlin source file names | PascalCase for a file named after the main type | `EditorSurface.swift`, `EditorSurface.kt` |
| CLI flags, subcommands and API path segments | kebab-case | `--no-server`, `/api/block-types` |
| Event identifiers | dot.case, versioned explicitly if serialized | `solace.document.changed` |

Keep host adapter names distinct from engine names. A Cargo package may use
hyphens although its Rust import uses underscores. Do not assume a registry
scope or package name is reserved without checking before publication.

See the [design system](design-system.md#icon-package) for original SVG artwork
and wrapper naming.

## WASM and native interfaces

Keep Rust implementation names in snake_case and expose intentional
TypeScript-facing names in camelCase or PascalCase, as appropriate. Name
binary or native C ABI exports explicitly using a stable `solace_` prefix
and snake_case. Swift and Kotlin wrappers should expose idiomatic native
names rather than mechanically copying the ABI spelling. Do not rename
generated binding files or symbols when the generator or platform requires
a fixed naming scheme; configure or wrap the output instead. Keep FFI
interop spelling centralized at the adapter boundary and verify it with
consumer fixtures.

## Boundaries and compatibility

Use camelCase for new TypeScript-visible JSON fields, and snake_case for new
SQL tables, columns, and Rust-native fields. Convert explicitly at the
serialization boundary (for example, `block_id` to `blockId`), and test the
emitted names with fixtures. Specify stable identifier and discriminator
formats in the schema before adoption; do not use labels or a display
title as an ID. Do not rename persisted fields, protocol tags, SDK exports, or
adapter endpoints silently. Follow [VERSIONING.md](../../VERSIONING.md) for
compatibility and migration expectations.

Run rustfmt and Clippy for Rust, and the configured TypeScript and
platform checks as applicable. Verify exact case in file paths, imports,
and links.
