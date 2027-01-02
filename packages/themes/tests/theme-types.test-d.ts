/** Compile-only exact inference witnesses on the genuine trusted defineTheme call. */
import type { ThemeFamily } from "../src/theme-types";
import type { authoredTheme, themeFixture } from "./theme-fixture";

type Equal<A, B> = (<T>() => T extends A ? 1 : 2) extends (<T>() => T extends B ? 1 : 2)
  ? (<T>() => T extends B ? 1 : 2) extends (<T>() => T extends A ? 1 : 2) ? true : false
  : false;
type Expect<T extends true> = T;
type Author = typeof authoredTheme;
type ExpectedColors =
  | "canvas" | "surface" | "surface-raised" | "text" | "text-secondary" | "border"
  | "focus" | "hover" | "pressed" | "selection" | "selection-mark" | "solid-surface"
  | "solid-text" | "lab.ink" | "lab.quiet";
type ExactAuthor = Expect<Equal<Author, typeof themeFixture>>;
type ExactFamily = Expect<Equal<ThemeFamily, "colors" | "surfaces" | "fonts" | "spacing" | "radii" | "shadows" | "motion" | "breakpoints">>;
type ExactColorKeys = Expect<Equal<keyof Author["tokens"]["colors"], ExpectedColors>>;
type ExactSurfaceKeys = Expect<Equal<keyof Author["tokens"]["surfaces"], "canvas" | "panel" | "raised" | "solid" | "lab.panel">>;
type ExactFontKeys = Expect<Equal<keyof Author["tokens"]["fonts"], "body" | "mono" | "lab.reading">>;
type ExactSpacingKeys = Expect<Equal<keyof Author["tokens"]["spacing"], "none" | "small" | "medium" | "large" | "lab.gap">>;
type ExactRadiiKeys = Expect<Equal<keyof Author["tokens"]["radii"], "none" | "small" | "medium" | "large" | "lab.edge">>;
type ExactShadowKeys = Expect<Equal<keyof Author["tokens"]["shadows"], "none" | "raised" | "lab.lift">>;
type ExactMotionKeys = Expect<Equal<keyof Author["tokens"]["motion"], "none" | "standard" | "lab.pause">>;
type ExactBreakpointKeys = Expect<Equal<keyof Author["tokens"]["breakpoints"], "compact" | "wide" | "lab.compact">>;
type ExactId = Expect<Equal<Author["id"], "lab.preview">>;
type ExactVersion = Expect<Equal<Author["version"], 1>>;
type ExactCustomColor = Expect<Equal<Author["tokens"]["colors"]["lab.ink"], "#777777">>;
type ExactAlias = Expect<Equal<Author["tokens"]["colors"]["lab.quiet"], { readonly kind: "alias"; readonly role: "lab.ink" }>>;
type ExactSurfaceRef = Expect<Equal<Author["tokens"]["surfaces"]["lab.panel"]["foreground"], { readonly kind: "color-ref"; readonly role: "lab.quiet" }>>;
type ExactFontSize = Expect<Equal<Author["tokens"]["fonts"]["lab.reading"]["size"], { readonly unit: "px"; readonly value: 16 }>>;
type ExactFontRatio = Expect<Equal<Author["tokens"]["fonts"]["lab.reading"]["lineHeight"], { readonly unit: "ratio"; readonly value: 1.6 }>>;
type ExactWeight = Expect<Equal<Author["tokens"]["fonts"]["lab.reading"]["weight"], 500>>;
type ExactMotion = Expect<Equal<Author["tokens"]["motion"]["lab.pause"]["duration"], { readonly unit: "ms"; readonly value: 240 }>>;
type ExactBreakpoint = Expect<Equal<Author["tokens"]["breakpoints"]["lab.compact"]["role"], "compact">>;
