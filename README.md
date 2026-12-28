# Solace

Solace is a planned block editor SDK and self-hostable workspace, with a Rust document engine and a TypeScript API.

> **Status: planning baseline.** This repository defines the product and engineering direction. There is no released editor, installable SDK, hosted workspace, or measured performance result yet.

## Two planned ways to use Solace

- **Embed the editor.** The design offers a headless TypeScript SDK for custom interfaces and a ready-to-embed editor with built-in controls. Neither should require a Solace account or server.
- **Host the workspace.** A planned self-hostable notes and documents app will use the same editing engine and SDK. Storage, accounts, collaboration, and hosting belong to the workspace, not the editor.

These are planned capabilities, not installation or deployment instructions. See the [claim status rubric](docs/standards/claim-status.md) for what qualifies as verified or released.

TONY Spaces is the intended first downstream consumer, not a dependency or an existing integration. TONY and other hosts should use public interfaces rather than a private fork.

## What we are designing for

- Fast input and predictable memory usage as documents grow.
- Portable, versioned documents and explicit import/export boundaries.
- Correct keyboard, selection, composition, and accessibility behavior across supported platforms.
- Local editing without a network round-trip; collaboration as an optional integration.
- [Monochrome workspace UI and original Phosphor-inspired icons](docs/standards/design-system.md).

Start with the [product vision](docs/product/vision.md), [Bun-first monorepo plan](docs/architecture/monorepo-layout.md), or [documentation index](docs/README.md).
