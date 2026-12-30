/** Emit actual token-export bytes and every declared opaque contrast pair. */
import {
  SEMANTIC_TOKEN_ROLES,
  SEMANTIC_THEMES,
  type SemanticTokenRole,
} from "solace-ui/tokens";

function luminance(hex: string): number {
  const linear = [1, 3, 5].map(offset => {
    const value = Number.parseInt(hex.slice(offset, offset + 2), 16) / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * linear[0]! + 0.7152 * linear[1]! + 0.0722 * linear[2]!;
}

const backgrounds = ["canvas", "surface", "surface-raised", "hover", "pressed", "selection"] as const;
const minimums = {
  text: 4.5, "text-secondary": 4.5, border: 3, focus: 3, "selection-mark": 3, "solid-surface": 3,
} as const;
const modes = ["light", "dark"] as const;
const observations = modes.flatMap(mode => {
  const values = SEMANTIC_THEMES[mode];
  const pairs = Object.entries(minimums).flatMap(([foreground, minimum]) =>
    backgrounds.map(background => ({ foreground: foreground as SemanticTokenRole, background, minimum })));
  const solid = { foreground: "solid-text", background: "solid-surface", minimum: 4.5 } as const;
  return [...pairs, solid].map(pair => {
    const foregroundColor = values[pair.foreground];
    const backgroundColor = values[pair.background];
    const x = luminance(foregroundColor);
    const y = luminance(backgroundColor);
    const ratio = (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
    return { mode, ...pair, foregroundColor, backgroundColor, ratio, passes: ratio >= pair.minimum };
  });
});
if (observations.length !== 74 || !observations.every(pair => pair.passes)) {
  throw new Error("UI-001 contrast matrix refused");
}
console.log(JSON.stringify({
  schema: "solace.ui002-token-observations.v1",
  source: "actual semantic token export; numerical opaque contrast only",
  roles: SEMANTIC_TOKEN_ROLES,
  themes: SEMANTIC_THEMES,
  observations,
}));
