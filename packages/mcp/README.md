# Planned Solace MCP integration

**Design locator only.** This directory is not a Bun workspace member,
published package or implemented transport. No import path, registry
namespace, executable, network endpoint, protocol conformance or host
support is promised here.

The [MCP-001 decision](../../docs/architecture/mcp-sdk-boundary.md)
defines the opt-in, reusable Bun-first server/client SDK, selected
official TypeScript SDK version candidates, relative export labels,
modern/legacy transport and injected authorized domain ownership.
The [FND-001 boundary](../../docs/architecture/decisions/workspace-boundaries.md)
reserves this optional package without adding reverse imports to the
portable engine, SDK, editors, apps or Rust service.

[MCP-002](https://github.com/Astraive/Solace/issues/415) will implement
and qualify the first package manifest, sources and explicit exports
after the required foundation gate. Use reviewed exact dependency
versions in the single root Bun lockfile. No model-provider keys, direct
storage imports or runtime side effects on import; a consumer must
explicitly inject its approved scope and backend interface. Local stdio,
configured remote HTTP, older hosts, auth and optional capabilities
need separate actual evidence before claiming support. Follow the
[claim status rubric](../../docs/standards/claim-status.md).
