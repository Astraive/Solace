import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";
import {
  SEMANTIC_TOKEN_ROLES,
  SEMANTIC_THEMES,
  type GrayscaleColor,
} from "solace-ui/tokens";

const fixture = fileURLToPath(new URL("./standalone-consumer.ts", import.meta.url));
const valid: GrayscaleColor = "#a0a0a0";
// @ts-expect-error A chromatic literal is not a canonical grayscale token.
const invalid: GrayscaleColor = "#224466";

test("standalone subpath imports only platform-neutral tokens", () => {
  expect(valid).toBe("#a0a0a0");
  expect(invalid as string).toBe("#224466"); // Compile-time contrast above, no runtime admission.
  const result = Bun.spawnSync([process.execPath, fixture], { stdout: "pipe", stderr: "pipe" });
  expect(result.exitCode).toBe(0);
  expect(new TextDecoder().decode(result.stderr)).toBe("");
  expect(JSON.parse(new TextDecoder().decode(result.stdout))).toEqual({
    roles: SEMANTIC_TOKEN_ROLES,
    themes: SEMANTIC_THEMES,
  });
});

test("a standalone token bundle has one JS entry and no stylesheet or component dependency", async () => {
  const result = await Bun.build({
    entrypoints: [fixture], target: "browser", format: "esm",
  });
  expect(result.success).toBe(true);
  expect(result.logs).toEqual([]);
  expect(result.outputs.map(output => output.kind)).toEqual(["entry-point"]);
  expect(result.outputs.every(output => output.path.endsWith(".js"))).toBe(true);
  expect(Bun.resolveSync("solace-ui/tokens", import.meta.dir)).toBe(
    fileURLToPath(new URL("../src/tokens.ts", import.meta.url)),
  );
  expect(Bun.resolveSync("solace-ui/theme.css", import.meta.dir)).toBe(
    fileURLToPath(new URL("../src/theme.css", import.meta.url)),
  );
});
