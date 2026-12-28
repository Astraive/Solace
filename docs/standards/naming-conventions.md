# Solace naming conventions

Use **Solace** in prose and the exact `Astraive/Solace` case in GitHub
links. The examples below describe conventions, not published package names,
working commands, or supported interfaces.

## Paths and branches

- Use lowercase kebab-case for ordinary directories, prose Markdown files,
  and scripts: `document-engine/`, `adapter-contract.md`.
- Keep conventional fixed names such as `README.md`, `AGENTS.md`,
  `Cargo.toml`, `package.json`, and `tsconfig.json`. The language-specific
  filename rules below take precedence; avoid paths differing only by case.
- Use slash-separated branch names with kebab-case segments, such as
  `docs/adapter-contract`. Follow the commit format in
  [CONTRIBUTING.md](../../CONTRIBUTING.md).

## Source identifiers

| Entity | Convention | Example |
| --- | --- | --- |
| Cargo crate name, feature | kebab-case | `solace-core`, `wasm-bindings` |
| Rust module and filename | snake_case | `block_store`, `block_store.rs` |
| Rust types, traits, enum variants | PascalCase | `DocumentStore`, `InsertBlock` |
| Rust function, field, local variable | snake_case | `apply_transaction`, `block_id` |
| Rust and TypeScript constants, environment variables | SCREAMING_SNAKE_CASE when fixed and public or configuration-level | `MAX_BLOCK_DEPTH`, `SOLACE_DATA_DIR` |
| TypeScript package name, ordinary non-component file | kebab-case | `solace-sdk`, `document-store.ts` |
| TypeScript class, interface, type and component | PascalCase | `BlockSnapshot`, `EditorSurface` |
| TypeScript functions, values, methods and fields | camelCase | `applyTransaction`, `blockId` |
| React component file, hook file | PascalCase for component; camelCase prefixed with `use` for hook | `EditorSurface.tsx`, `useEditorSelection.ts` |
| Swift and Kotlin types, methods and fields | platform conventions: PascalCase types; lower camelCase members | `EditorSurface`, `updateSelection` |

Keep host adapter names distinct from engine names. A Cargo package may use
hyphens although its Rust import uses underscores. Do not assume a registry
scope or package name is reserved without checking before publication.

## Boundaries and compatibility

Use camelCase for new TypeScript-visible JSON fields, and snake_case for new
SQL tables, columns, and Rust-native fields. Convert explicitly at the
serialization boundary (for example, `block_id` to `blockId`), and test the
emitted names with fixtures. Specify stable identifier and discriminator
formats in the schema before adoption; do not use labels or a display
title as an ID. Do not rename persisted fields, protocol tags, SDK exports, or
adapter endpoints silently. Follow [VERSIONING.md](../../VERSIONING.md) for
compatibility and migration expectations.

Run the relevant repository checks and verify exact case in file paths,
imports, and links.
