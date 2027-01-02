/**
 * Source-only neutral v1 authoring vocabulary. No stock preset values,
 * renderer dependency, resource loader or host preference authority.
 * The previously accepted UI vocabulary remains the production baseline
 * until a separately reviewed migration.
 */
export const THEME_REQUIRED_ROLES = Object.freeze({
  colors: Object.freeze([
    "canvas", "surface", "surface-raised", "text", "text-secondary", "border",
    "focus", "hover", "pressed", "selection", "selection-mark", "solid-surface",
    "solid-text",
  ] as const),
  surfaces: Object.freeze(["canvas", "panel", "raised", "solid"] as const),
  fonts: Object.freeze(["body", "mono"] as const),
  spacing: Object.freeze(["none", "small", "medium", "large"] as const),
  radii: Object.freeze(["none", "small", "medium", "large"] as const),
  shadows: Object.freeze(["none", "raised"] as const),
  motion: Object.freeze(["none", "standard"] as const),
  breakpoints: Object.freeze(["compact", "wide"] as const),
});

export type ThemeFamily = keyof typeof THEME_REQUIRED_ROLES;
export type RequiredThemeRole<F extends ThemeFamily> = (typeof THEME_REQUIRED_ROLES)[F][number];

/** Lexical segment lengths/case/reserved names are further checked as data. */
export type NamespacedThemeRole = `${string}.${string}`;

type HexDigit = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
  | "a" | "b" | "c" | "d" | "e" | "f";
type HexByte = `${HexDigit}${HexDigit}`;
export type GrayscaleThemeColor = { [B in HexByte]: `#${B}${B}${B}` }[HexByte];

export type ThemeLength = { readonly unit: "px"; readonly value: number };
export type ThemeDuration = { readonly unit: "ms"; readonly value: number };
export type ThemeRatio = { readonly unit: "ratio"; readonly value: number };
export type ThemeWeight = 100 | 200 | 300 | 400 | 500 | 600 | 700 | 800 | 900;
export type ThemeFontFamily = "system-sans" | "system-mono" | "system-serif";
export type ThemeEasing = "linear" | "ease-in" | "ease-out" | "ease-in-out";

/** The referenced role is checked against the exact declaring theme. */
export type ThemeAlias<Role extends string = string> = {
  readonly kind: "alias";
  readonly role: Role;
};
export type ThemeColorReference<Role extends string = string> = {
  readonly kind: "color-ref";
  readonly role: Role;
};

export type ThemeSurface = {
  readonly background: ThemeColorReference;
  readonly foreground: ThemeColorReference;
  readonly border: ThemeColorReference;
};
export type ThemeFont = {
  readonly family: ThemeFontFamily;
  readonly size: ThemeLength;
  readonly weight: ThemeWeight;
  readonly lineHeight: ThemeRatio;
};
export type ThemeShadow = { readonly kind: "none" } | {
  readonly kind: "shadow";
  readonly x: ThemeLength;
  readonly y: ThemeLength;
  readonly blur: ThemeLength;
  readonly spread: ThemeLength;
  readonly color: ThemeColorReference;
};
export type ThemeMotion = {
  readonly duration: ThemeDuration;
  readonly easing: ThemeEasing;
};

export type ThemeConcreteTokens = {
  readonly colors: GrayscaleThemeColor;
  readonly surfaces: ThemeSurface;
  readonly fonts: ThemeFont;
  readonly spacing: ThemeLength;
  readonly radii: ThemeLength;
  readonly shadows: ThemeShadow;
  readonly motion: ThemeMotion;
  readonly breakpoints: ThemeLength;
};
export type ThemeToken<F extends ThemeFamily> = ThemeConcreteTokens[F] | ThemeAlias;
export type ThemeRoleMap<F extends ThemeFamily> =
  Readonly<Record<RequiredThemeRole<F>, ThemeToken<F>>> &
  Readonly<Partial<Record<NamespacedThemeRole, ThemeToken<F>>>>;
export type ThemeTokenMaps = { readonly [F in ThemeFamily]: ThemeRoleMap<F> };

export type ThemeAuthoringInput = {
  readonly version: 1;
  readonly id: NamespacedThemeRole;
  readonly tokens: ThemeTokenMaps;
};

export type DeepReadonlyTheme<T> = T extends object
  ? { readonly [K in keyof T]: DeepReadonlyTheme<T[K]> }
  : T;

/** Bounded immutable declarative data. References are retained, not resolved. */
export type ThemeData = DeepReadonlyTheme<ThemeAuthoringInput>;

export type ThemeValidationReason =
  | "invalid-data" | "invalid-envelope" | "unsupported-version"
  | "invalid-identity" | "invalid-families" | "role-limit"
  | "missing-role" | "unknown-role" | "reserved-namespace"
  | "invalid-value" | "invalid-unit" | "value-limit"
  | "unknown-reference" | "alias-cycle" | "alias-depth";

export type ThemeValidation = {
  readonly ok: true;
  readonly data: ThemeData;
} | {
  readonly ok: false;
  readonly reason: ThemeValidationReason;
  readonly family?: ThemeFamily;
};

type DeclaredRoles<D extends ThemeAuthoringInput,F extends ThemeFamily> =
  Extract<keyof D["tokens"][F],string>;
type AllowedRole<F extends ThemeFamily,K extends string> =
  K extends RequiredThemeRole<F> ? true :
  K extends NamespacedThemeRole ? K extends `solace.${string}` ? false : true : false;

type ExactMembers<V,S> = Exclude<keyof V,keyof S> extends never ? V : never;
type CheckColorRef<D extends ThemeAuthoringInput,V> =
  V extends ThemeColorReference<DeclaredRoles<D,"colors">>
    ? ExactMembers<V,ThemeColorReference>
    : never;

type CheckValue<D extends ThemeAuthoringInput,F extends ThemeFamily,V> =
  V extends ThemeAlias ? (
    V["role"] extends DeclaredRoles<D,F> ? ExactMembers<V,ThemeAlias> : never
  ) : F extends "surfaces" ? (
    V extends ThemeSurface
      ? ExactMembers<V,ThemeSurface> & {
        readonly background: CheckColorRef<D,V["background"]>;
        readonly foreground: CheckColorRef<D,V["foreground"]>;
        readonly border: CheckColorRef<D,V["border"]>;
      } : never
  ) : F extends "shadows" ? (
    V extends { readonly kind: "none" } ? ExactMembers<V,{ readonly kind: "none" }> :
    V extends Extract<ThemeShadow,{ readonly kind: "shadow" }>
      ? ExactMembers<V,Extract<ThemeShadow,{ readonly kind: "shadow" }>> & {
        readonly color: CheckColorRef<D,V["color"]>;
      } : never
  ) : F extends "colors" ? (
    V extends GrayscaleThemeColor ? V : never
  ) : V extends ThemeConcreteTokens[F] ? ExactMembers<V,ThemeConcreteTokens[F]> : never;

/**
 * Validate dependent keys against the same const-inferred input, without
 * widening the registry to a global string index or inventing aliases.
 * Runtime validation remains mandatory for numeric bounds and data shape.
 */
export type ThemeInputCheck<D extends ThemeAuthoringInput> =
  { readonly [K in Exclude<keyof D,keyof ThemeAuthoringInput>]: never } & {
    readonly id: D["id"] extends `solace.${string}` ? never : D["id"];
    readonly tokens: {
      readonly [F in keyof D["tokens"]]: F extends ThemeFamily ? {
        readonly [K in keyof D["tokens"][F]]: K extends string
          ? AllowedRole<F,K> extends true
            ? CheckValue<D,F,D["tokens"][F][K]> : never
          : never;
      } : never;
    };
  };
