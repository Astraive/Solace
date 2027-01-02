/**
 * Trusted build-time authoring and already-decoded ordinary JSON data share
 * exactly this finite v1 validator. No evaluation, parser for raw JSON text,
 * activation, inheritance resolution, framework or resource loading.
 * Arbitrary host JavaScript proxies are not an admitted data boundary.
 */
import {
  THEME_REQUIRED_ROLES,
  type DeepReadonlyTheme,
  type GrayscaleThemeColor,
  type ThemeAlias,
  type ThemeAuthoringInput,
  type ThemeColorReference,
  type ThemeConcreteTokens,
  type ThemeData,
  type ThemeDuration,
  type ThemeEasing,
  type ThemeFamily,
  type ThemeFontFamily,
  type ThemeInputCheck,
  type ThemeLength,
  type ThemeRatio,
  type ThemeToken,
  type ThemeValidation,
  type ThemeValidationReason,
  type ThemeWeight,
} from "./theme-types";

const FAMILIES = Object.freeze([
  "colors", "surfaces", "fonts", "spacing", "radii", "shadows", "motion", "breakpoints",
] as const satisfies readonly ThemeFamily[]);
const MAX_FAMILY_ROLES = 64;
const MAX_TOTAL_ROLES = 256;
const MAX_ALIAS_EDGES = 16;

type DataRecord = Record<string,unknown>;
type AnyToken = ThemeToken<ThemeFamily>;
type ParsedMaps = Record<ThemeFamily,Record<string,AnyToken>>;

export class ThemeValidationError extends Error {
  readonly reason: ThemeValidationReason;
  readonly family?: ThemeFamily;

  constructor(reason: ThemeValidationReason, family?: ThemeFamily) {
    super(reason);
    this.name = "ThemeValidationError";
    this.reason = reason;
    this.family = family;
  }
}

function refuse(reason: ThemeValidationReason, family?: ThemeFamily): never {
  throw new ThemeValidationError(reason,family);
}

/**
 * Inspect own data descriptors instead of reading an arbitrary member.
 * No accessor value is invoked. Only plain/null-prototype records qualify;
 * exotic prototypes and symbols are refused. An already-decoded object
 * affords own-name extent inspection before bounded member copying.
 */
function dataRecord(
  value: unknown,
  family: ThemeFamily | undefined,
  wrongShape: ThemeValidationReason,
  maxKeys?: number,
  maxReason: ThemeValidationReason = wrongShape,
): DataRecord {
  if (typeof value === "function") refuse("invalid-data",family);
  if (typeof value !== "object" || value === null || Array.isArray(value)) {
    refuse(wrongShape,family);
  }
  const prototype = Object.getPrototypeOf(value);
  if ((prototype !== Object.prototype && prototype !== null)
    || Object.getOwnPropertySymbols(value).length !== 0) {
    refuse("invalid-data",family);
  }
  const names = Object.getOwnPropertyNames(value);
  if (maxKeys !== undefined && names.length > maxKeys) refuse(maxReason,family);
  const copy: DataRecord = Object.create(null) as DataRecord;
  for (const name of names) {
    const descriptor = Object.getOwnPropertyDescriptor(value,name);
    if (descriptor === undefined || !descriptor.enumerable || !("value" in descriptor)) {
      refuse("invalid-data",family);
    }
    copy[name]=descriptor.value;
  }
  return copy;
}

function exact(
  row: DataRecord,
  keys: readonly string[],
  reason: ThemeValidationReason,
  family?: ThemeFamily,
): void {
  if (Object.keys(row).length !== keys.length || keys.some(key => !Object.hasOwn(row,key))) {
    refuse(reason,family);
  }
}

function nameSyntax(value:string): boolean {
  return /^[a-z][a-z0-9-]{0,23}\.[a-z][a-z0-9-]{0,23}(?![\s\S])/.test(value);
}
function reservedName(value:string): boolean {
  return value.startsWith("solace.");
}
function numberWithin(
  value: unknown, min: number, max: number, family: ThemeFamily,
): number {
  if (typeof value !== "number") refuse("invalid-value",family);
  if (!Number.isFinite(value) || Object.is(value,-0) || value < min || value > max) {
    refuse("value-limit",family);
  }
  return value;
}
function unitValue<const U extends "px" | "ms" | "ratio">(
  input: unknown, unit: U, min: number, max: number, family: ThemeFamily,
): { readonly unit: U; readonly value: number } {
  const row = dataRecord(input,family,"invalid-value",2);
  exact(row,["unit","value"],"invalid-value",family);
  if (row.unit !== unit) refuse("invalid-unit",family);
  return {unit,value:numberWithin(row.value,min,max,family)};
}
function colorReference(input:unknown,family:ThemeFamily): ThemeColorReference {
  const row = dataRecord(input,family,"invalid-value",2);
  exact(row,["kind","role"],"invalid-value",family);
  if (row.kind !== "color-ref" || typeof row.role !== "string") refuse("invalid-value",family);
  return {kind:"color-ref",role:row.role};
}
function color(input:unknown,family:ThemeFamily): GrayscaleThemeColor {
  if (typeof input !== "string" || input.length !== 7 || !/^#[0-9a-f]{6}$/.test(input)
    || input.slice(1,3) !== input.slice(3,5) || input.slice(1,3) !== input.slice(5,7)) {
    refuse("invalid-value",family);
  }
  return input as GrayscaleThemeColor;
}
function length(input:unknown,min:number,max:number,family:ThemeFamily): ThemeLength {
  return unitValue(input,"px",min,max,family);
}
function duration(input:unknown,family:ThemeFamily): ThemeDuration {
  return unitValue(input,"ms",0,5000,family);
}
function ratio(input:unknown,family:ThemeFamily): ThemeRatio {
  return unitValue(input,"ratio",1,3,family);
}
function fontFamily(value:unknown,family:ThemeFamily): ThemeFontFamily {
  if (value === "system-sans" || value === "system-mono" || value === "system-serif") return value;
  return refuse("invalid-value",family);
}
function weight(value:unknown,family:ThemeFamily): ThemeWeight {
  const n=numberWithin(value,100,900,family);
  if (n%100!==0) refuse("value-limit",family);
  return n as ThemeWeight;
}
function easing(value:unknown,family:ThemeFamily): ThemeEasing {
  if (value === "linear" || value === "ease-in" || value === "ease-out" || value === "ease-in-out") return value;
  return refuse("invalid-value",family);
}

/** Parse an exact neutral token record, never a raw token expression. */
function token(value:unknown,family:ThemeFamily): AnyToken {
  if (typeof value === "function") refuse("invalid-data",family);
  const row = typeof value === "object" && value !== null && !Array.isArray(value)
    ? dataRecord(value,family,"invalid-value",6)
    : undefined;
  if (row?.kind === "alias") {
    exact(row,["kind","role"],"invalid-value",family);
    if (typeof row.role !== "string") refuse("invalid-value",family);
    return {kind:"alias",role:row.role};
  }
  switch(family) {
    case "colors": return color(value,family);
    case "surfaces": {
      if (row === undefined) refuse("invalid-value",family);
      exact(row,["background","foreground","border"],"invalid-value",family);
      return {
        background:colorReference(row.background,family),
        foreground:colorReference(row.foreground,family),
        border:colorReference(row.border,family),
      };
    }
    case "fonts": {
      if (row === undefined) refuse("invalid-value",family);
      exact(row,["family","size","weight","lineHeight"],"invalid-value",family);
      return {
        family:fontFamily(row.family,family),
        size:length(row.size,1,512,family),
        weight:weight(row.weight,family),
        lineHeight:ratio(row.lineHeight,family),
      };
    }
    case "spacing":
    case "radii": return length(value,0,256,family);
    case "shadows": {
      if (row === undefined) refuse("invalid-value",family);
      if (row.kind === "none") {
        exact(row,["kind"],"invalid-value",family);
        return {kind:"none"};
      }
      if (row.kind !== "shadow") refuse("invalid-value",family);
      exact(row,["kind","x","y","blur","spread","color"],"invalid-value",family);
      return {
        kind:"shadow",x:length(row.x,-256,256,family),y:length(row.y,-256,256,family),
        blur:length(row.blur,0,256,family),spread:length(row.spread,-256,256,family),
        color:colorReference(row.color,family),
      };
    }
    case "motion": {
      if (row === undefined) refuse("invalid-value",family);
      exact(row,["duration","easing"],"invalid-value",family);
      return {duration:duration(row.duration,family),easing:easing(row.easing,family)};
    }
    case "breakpoints": return length(value,1,8192,family);
  }
}

function alias(value:AnyToken): value is ThemeAlias {
  return typeof value === "object" && "kind" in value && value.kind === "alias";
}
function surface(value:AnyToken): value is ThemeConcreteTokens["surfaces"] {
  return typeof value === "object" && "background" in value;
}
function shadow(value:AnyToken): value is Extract<ThemeConcreteTokens["shadows"],{readonly kind:"shadow"}> {
  return typeof value === "object" && "kind" in value && value.kind === "shadow";
}
function checkedReference(map:Record<string,AnyToken>,role:string,family:ThemeFamily): void {
  if (!Object.hasOwn(map,role)) refuse("unknown-reference",family);
}

function checkReferences(maps:ParsedMaps): void {
  // Every concrete value and required registry was admitted before any
  // cross-reference is inspected. References carry no execution authority.
  for (const family of FAMILIES) {
    for (const value of Object.values(maps[family])) {
      if (alias(value)) checkedReference(maps[family],value.role,family);
      else if (surface(value)) {
        for (const ref of [value.background,value.foreground,value.border]) {
          checkedReference(maps.colors,ref.role,family);
        }
      } else if (shadow(value)) {
        checkedReference(maps.colors,value.color.role,family);
      }
    }
  }
  for (const family of FAMILIES) {
    const map=maps[family];
    for (const role of Object.keys(map)) {
      let current=role;
      let edges=0;
      const seen=new Set<string>();
      for (;;) {
        const value=map[current];
        if (value===undefined) refuse("unknown-reference",family);
        if (!alias(value)) break;
        if (seen.has(current)) refuse("alias-cycle",family);
        seen.add(current);
        if (edges===MAX_ALIAS_EDGES) refuse("alias-depth",family);
        edges++;
        current=value.role;
      }
    }
  }
}

/** Only already admitted, constructed primitive values and records arrive here. */
function canonicalFreeze(value:unknown): unknown {
  if (value===null || typeof value!=="object") return value;
  const from=value as DataRecord;
  const copy:DataRecord={};
  for (const key of Object.keys(from).sort()) {
    Object.defineProperty(copy,key,{
      enumerable:true,value:canonicalFreeze(from[key]),writable:false,configurable:false,
    });
  }
  return Object.freeze(copy);
}

function admit(input:unknown): ThemeData {
  const envelope=dataRecord(input,undefined,"invalid-data",3,"invalid-envelope");
  exact(envelope,["version","id","tokens"],"invalid-envelope");
  if (envelope.version!==1) refuse("unsupported-version");
  if (typeof envelope.id!=="string" || !nameSyntax(envelope.id) || reservedName(envelope.id)) {
    refuse("invalid-identity");
  }
  const tokens=dataRecord(envelope.tokens,undefined,"invalid-families",FAMILIES.length,"invalid-families");
  exact(tokens,FAMILIES,"invalid-families");
  const inputMaps=Object.create(null) as Record<ThemeFamily,DataRecord>;
  let total=0;
  for(const family of FAMILIES) {
    const row=dataRecord(tokens[family],family,"invalid-data",MAX_FAMILY_ROLES,"role-limit");
    inputMaps[family]=row;
    total+=Object.keys(row).length;
  }
  if(total>MAX_TOTAL_ROLES) refuse("role-limit");
  const maps=Object.create(null) as ParsedMaps;
  for(const family of FAMILIES) {
    const required:readonly string[]=THEME_REQUIRED_ROLES[family];
    const inputMap=inputMaps[family];
    for(const role of required) if(!Object.hasOwn(inputMap,role)) refuse("missing-role",family);
    const requiredSet=new Set(required);
    const custom=Object.keys(inputMap).filter(role=>!requiredSet.has(role)).sort();
    for(const role of custom) {
      if(!nameSyntax(role)) refuse("unknown-role",family);
      if(reservedName(role)) refuse("reserved-namespace",family);
    }
    const parsed:Record<string,AnyToken>=Object.create(null) as Record<string,AnyToken>;
    for(const role of [...required,...custom]) parsed[role]=token(inputMap[role],family);
    maps[family]=parsed;
  }
  checkReferences(maps);
  // Exact keys, values, type units and references were validated. The
  // constructed result retains aliases; it is not an active/resolved theme.
  return canonicalFreeze({version:1,id:envelope.id,tokens:maps}) as ThemeData;
}

/** Validate already-decoded neutral data; no raw-text parser or evaluator. */
export function validateThemeData(input:unknown): ThemeValidation {
  try {
    return Object.freeze({ok:true,data:admit(input)} as const);
  } catch(error) {
    if (!(error instanceof ThemeValidationError)) throw error;
    return error.family===undefined
      ? Object.freeze({ok:false,reason:error.reason} as const)
      : Object.freeze({ok:false,reason:error.reason,family:error.family} as const);
  }
}

/**
 * Only explicitly trusted developer build-time source calls this interface.
 * Const inference preserves concrete keys/literals and NoInfer prevents
 * dependent checks from widening an actual invalid declaration.
 * The shared data validator still runs before returning immutable data.
 */
export function defineTheme<const D extends ThemeAuthoringInput>(
  input:D & ThemeInputCheck<NoInfer<D>>,
): DeepReadonlyTheme<D> {
  const result=validateThemeData(input);
  if(!result.ok) throw new ThemeValidationError(result.reason,result.family);
  // Validation reconstructs the exact accepted literal properties and sorts
  // keys without changing their values. The generic return retains that
  // checked literal shape, rather than exposing a broad string registry.
  return result.data as unknown as DeepReadonlyTheme<D>;
}
