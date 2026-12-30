// Original synthetic native-style data resolver. Bun executes this fixture;
// it is not a React Native renderer, device run, or package distribution.
import { pathToFileURL } from "node:url";

const packed = await import(pathToFileURL(process.argv[2]).href);
const roles = packed.SEMANTIC_TOKEN_ROLES;
const modes = ["light", "dark"];

function luminance(hex) {
  const bytes = [1, 3, 5].map(offset => Number.parseInt(hex.slice(offset, offset + 2), 16));
  const [r, g, b] = bytes.map(byte => {
    const channel = byte / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

// A native host resolves named values directly from the data, no CSS,
// component library, browser global or platform-specific font dependency.
function resolve(payload) {
  const checked = packed.validateSemanticTokens(payload);
  if (!checked.ok) return { kind: "refused", diagnostic: checked };
  return {
    kind: "resolved",
    roles: roles.map(role => ({
      role,
      value: checked.tokens[role],
      relativeLuminance: luminance(checked.tokens[role]),
    })),
  };
}

const snapshots = [];
const negative = [];
for (const mode of modes) {
  const payload = JSON.parse(JSON.stringify(packed.SEMANTIC_THEMES[mode]));
  const current = resolve(payload);
  if (current.kind !== "resolved") throw new Error("known-token-resolution");
  snapshots.push({ mode, roles: current.roles });
  const missing = { ...payload };
  delete missing["selection-mark"];
  const before = JSON.stringify(current);
  const result = resolve(missing);
  if (result.kind !== "refused" || result.diagnostic.reason !== "missing-role"
      || result.diagnostic.role !== "selection-mark" || Object.hasOwn(result, "roles")) {
    throw new Error("missing-role-not-refused");
  }
  negative.push({
    mode, missingRole: "selection-mark", result,
    acceptedSnapshotUnchanged: before === JSON.stringify(current),
  });
}
console.log(JSON.stringify({
  schema: "solace.ui003.native-resolver.v1",
  runtime: "synthetic native-style resolver in Bun, not device runtime",
  snapshots, negative,
}));
