import { SEMANTIC_TOKEN_ROLES, SEMANTIC_THEMES } from "solace-ui/tokens";

// Runs as a standalone data consumer, without a DOM, renderer or stylesheet.
if (Object.hasOwn(globalThis, "document") || Object.hasOwn(globalThis, "window")) {
  throw new Error("expected a standalone non-DOM host");
}
console.log(JSON.stringify({ roles: SEMANTIC_TOKEN_ROLES, themes: SEMANTIC_THEMES }));
