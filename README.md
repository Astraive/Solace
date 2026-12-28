# Solace

Solace is a planned block editor SDK and self-hostable workspace, with a Rust document engine and a TypeScript API.

> **Status: planning baseline.** This repository defines the product and engineering direction. There is no released editor, installable SDK, hosted workspace, or measured performance result yet.

## Two ways to use Solace

- **Embed the editor.** Use the headless TypeScript SDK with your own UI, or use the planned ready-to-embed editor with its built-in controls. Neither should require a Solace account or server.
- **Host the workspace.** Run a notes and documents application built on the same editing engine and documented SDK. Storage, accounts, collaboration, and hosting belong to the workspace, not the editor.

TONY Spaces is the intended first downstream consumer, not a dependency or an existing integration. TONY and other hosts should use public interfaces rather than a private fork.

## What we are designing for

- Fast input and predictable memory usage as documents grow.
- Portable, versioned documents and explicit import/export boundaries.
- Correct keyboard, selection, composition, and accessibility behavior across supported platforms.
- Local editing without a network round-trip; collaboration as an optional integration.
- [Monochrome workspace UI and original Phosphor-inspired icons](docs/standards/design-system.md).

Start with the [product vision](docs/product/vision.md), [Bun-first monorepo plan](docs/architecture/monorepo-layout.md), or [documentation index](docs/README.md).
