import { expect, test } from "bun:test";
import { renderToString } from "react-dom/server";
import { ThemeProvider, type ThemePreference } from "solace-ui/theme";

test("explicit opposite SSR scopes apply only their own theme", () => {
  expect(typeof window).toBe("undefined");
  expect(typeof document).toBe("undefined");
  expect(renderToString(
    <><ThemeProvider preference="light"><p>Light root</p></ThemeProvider>
      <ThemeProvider preference="dark"><p>Dark root</p></ThemeProvider></>,
  )).toBe('<div data-solace-theme="light"><p>Light root</p></div><div data-solace-theme="dark"><p>Dark root</p></div>');
});

test("system uses deterministic SSR fallback or the supplied hydration snapshot", () => {
  expect(renderToString(<ThemeProvider preference="system"><span>Fallback</span></ThemeProvider>))
    .toBe('<div data-solace-theme="light"><span>Fallback</span></div>');
  expect(renderToString(<ThemeProvider preference="system" initialSystemTheme="dark"><span>Hint</span></ThemeProvider>))
    .toBe('<div data-solace-theme="dark"><span>Hint</span></div>');
  expect(renderToString(<ThemeProvider preference="light" initialSystemTheme="dark"><span>Override</span></ThemeProvider>))
    .toBe('<div data-solace-theme="light"><span>Override</span></div>');
});

test("nested theme boundary does not recolor authored content", () => {
  const preference: ThemePreference = "dark";
  expect(renderToString(
    <ThemeProvider preference="light">
      <ThemeProvider preference={preference}><span style={{ color: "#c04521", backgroundColor: "#2546ac" }}>Authored</span></ThemeProvider>
    </ThemeProvider>,
  )).toBe('<div data-solace-theme="light"><div data-solace-theme="dark"><span style="color:#c04521;background-color:#2546ac">Authored</span></div></div>');
});
