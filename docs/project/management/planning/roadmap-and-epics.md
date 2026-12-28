# Roadmap and epics

Plan the SDK first as an independently usable product; the self-hostable workspace and prospective TONY Spaces integration consume its documented boundary. Use the [vision](../../../product/vision.md) for scope; do not treat this roadmap as shipped features or a TONY launch dependency.

| Area | Epic outcome | First gate |
| --- | --- | --- |
| Foundation | Record package boundaries, document model and evidence matrix. | S0 |
| Rust engine and WASM | Exercise edit, undo and portable format semantics with identical observable results on native and browser WASM. | S1 |
| TypeScript SDK and web editor | Embed a local editor in an independent browser app with explicit DOM session, keyboard, IME and selection behavior. | S2 |
| Native adapters | Verify the shared engine through native editable surfaces and the React Native adapter on declared iOS and Android targets. | S3 |
| Workspace and sync | Reproduce an isolated self-hosted deployment with authorization, restore and supported offline/concurrent-edit behavior. | S4 |
| Integration and release engineering | Test versioned SDK consumption and an independent TONY integration candidate without claiming deployment. | S5 |

Publish an epic only after identifying its accountable boundary and a first atomic child. Every child links its accepted requirement and a test or reviewed decision. Use short workstream IDs such as `CORE-001` or `SDK-001` only after verifying uniqueness. The examples reserve no live issues. A release proposal links all applicable gates and approval records; it is not a schedule or permission to release.
