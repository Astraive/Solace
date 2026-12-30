// Original synthetic browser consumer of the very same emitted data-only module.
// This explicit CSSOM mapping is fixture behavior, not a production stylesheet.
import * as packed from "/packed-tokens.mjs";

function linear(byte) {
  const channel = byte / 255;
  return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
}
function observedRole(scope, role) {
  const element = scope.querySelector('[data-role="' + role + '"]');
  const rendered = getComputedStyle(element).color;
  const match = /^rgb\((\d+), (\d+), (\d+)\)$/.exec(rendered);
  if (!match) throw new Error("expected opaque computed sRGB");
  const [r, g, b] = match.slice(1).map(Number);
  const value = "#" + [r, g, b].map(byte => byte.toString(16).padStart(2, "0")).join("");
  return { role, value, relativeLuminance: 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b) };
}

function resolve(scope, payload) {
  const checked = packed.validateSemanticTokens(payload);
  if (!checked.ok) return { kind: "refused", diagnostic: checked };
  // Never apply any values before complete role admission.
  for (const role of packed.SEMANTIC_TOKEN_ROLES) {
    scope.style.setProperty("--fixture-token-" + role, checked.tokens[role]);
    const element = document.createElement("span");
    element.setAttribute("data-role", role);
    element.textContent = role;
    element.style.color = "var(--fixture-token-" + role + ")";
    scope.append(element);
  }
  return {
    kind: "resolved",
    roles: packed.SEMANTIC_TOKEN_ROLES.map(role => observedRole(scope, role)),
  };
}

const snapshots = [];
const negative = [];
for (const mode of ["light", "dark"]) {
  const scope = document.getElementById(mode);
  const payload = JSON.parse(JSON.stringify(packed.SEMANTIC_THEMES[mode]));
  const current = resolve(scope, payload);
  if (current.kind !== "resolved") throw new Error("known-token-resolution");
  snapshots.push({ mode, roles: current.roles });
  const missing = { ...payload };
  delete missing["selection-mark"];
  const before = scope.getAttribute("style");
  const beforeRoles = JSON.stringify(current.roles);
  const beforeCount = scope.children.length;
  const result = resolve(scope, missing);
  if (result.kind !== "refused" || result.diagnostic.reason !== "missing-role"
      || result.diagnostic.role !== "selection-mark" || Object.hasOwn(result, "roles")) {
    throw new Error("missing-role-not-refused");
  }
  negative.push({
    mode, missingRole: "selection-mark", result,
    acceptedSnapshotUnchanged: before === scope.getAttribute("style")
      && beforeRoles === JSON.stringify(packed.SEMANTIC_TOKEN_ROLES.map(role => observedRole(scope, role)))
      && beforeCount === scope.children.length,
  });
}
window.ui003Observation = {
  schema: "solace.ui003.browser-resolver.v1",
  runtime: "actual browser computed-color synthetic resolver, no product UI",
  snapshots, negative,
};
