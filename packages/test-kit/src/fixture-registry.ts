/**
 * Test-only immutable fixture admission. Host byte sources are explicit; no
 * filesystem, network, process or production editor import belongs here.
 */
export type AdmissionCode =
  | "manifest-invalid" | "unknown-fixture" | "unknown-revision" | "target-mismatch"
  | "provenance-refused" | "path-refused" | "input-unavailable" | "length-mismatch"
  | "digest-mismatch" | "budget-exceeded" | "hash-unavailable" | "history-changed";

export interface AdmissionContext {
  readonly fixtureId?: string;
  readonly revision?: number;
  readonly inputLabel?: string;
}

export class FixtureAdmissionError extends Error {
  readonly code: AdmissionCode;
  readonly context: Readonly<AdmissionContext>;
  constructor(code: AdmissionCode, context: AdmissionContext = {}) {
    super(code); // no raw path, bytes, external exception or credential
    this.name = "FixtureAdmissionError";
    this.code = code;
    this.context = Object.freeze({ ...context });
  }
}

export interface FixtureInput {
  readonly label: string;
  readonly path: string;
  readonly byteLength: number;
  readonly sha256: string;
}

export type FixtureGeneration =
  | { readonly method: "authored-literal"; readonly encoding: "utf-8"; readonly lineEndings: "LF" }
  | {
      readonly method: "deterministic-generator";
      readonly generatorId: string;
      readonly sourceRevision: string;
      readonly version: string;
      readonly seed: number;
      readonly parametersSha256: string;
      readonly encoding: "utf-8" | "binary";
      readonly lineEndings: "LF" | "none";
    };

export interface FixtureProvenance {
  readonly kind: "original-synthetic";
  readonly source: string;
  readonly creator: string;
  readonly originRef: string;
  readonly permissionRef: string;
  readonly permittedPurpose: string;
  readonly permittedTargets: readonly string[];
  readonly redistributionPermitted: true;
  readonly generation: FixtureGeneration;
  readonly retention: "preserve-historical-revisions";
}

export interface FixtureExpectation {
  readonly checkpoint: string;
  readonly contrast: string;
  readonly limitation: string;
}

export interface FixtureRecord {
  readonly id: string;
  readonly revision: number;
  readonly class: string;
  readonly issue: string;
  readonly criterion: string;
  readonly purpose: string;
  readonly targets: readonly string[];
  readonly inputs: readonly FixtureInput[];
  readonly provenance: FixtureProvenance;
  readonly expectation: FixtureExpectation;
}

export interface FixtureRegistryManifest {
  readonly schemaVersion: 1;
  readonly fixtures: readonly FixtureRecord[];
}

export interface FixtureLookup {
  readonly id: string;
  readonly revision: number;
  readonly target: string;
}

export interface FixtureRegistryPolicy {
  readonly allowedTargets: readonly string[];
  readonly allowedRoots: readonly string[];
  readonly allowedClasses: readonly string[];
  readonly allowedPurposes: readonly string[];
  readonly maxInputBytes: number;
  readonly maxFixtureBytes: number;
  readonly maxRecords: number;
  readonly maxInputsPerFixture: number;
  readonly maxPathCharacters: number;
}

/** Initial scratch calibration budget; larger suites require explicit review. */
export const defaultFixtureRegistryPolicy: FixtureRegistryPolicy = Object.freeze({
  allowedTargets: Object.freeze(["bun", "node", "browser"]),
  allowedRoots: Object.freeze(["tests/editor/inputs"]),
  allowedClasses: Object.freeze(["synthetic-calibration"]),
  allowedPurposes: Object.freeze(["fixture-reader-calibration"]),
  maxInputBytes: 65_536,
  maxFixtureBytes: 65_536,
  maxRecords: 1024,
  maxInputsPerFixture: 16,
  maxPathCharacters: 512,
});

const stableId = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const sha256Pattern = /^[0-9a-f]{64}$/;
const gitShaPattern = /^[0-9a-f]{40}$/;
const pathSegment = /^[a-z0-9](?:[a-z0-9._-]*[a-z0-9])?$/;
const reservedWindowsSegment = /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)/;

function refuse(code: AdmissionCode, context?: AdmissionContext): never {
  throw new FixtureAdmissionError(code, context);
}

function plainRecord(value: unknown): value is Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return false;
  const prototype = Object.getPrototypeOf(value);
  // The manifest is JSON, not a caller object with inherited fields or getters.
  if (prototype !== Object.prototype && prototype !== null) return false;
  return Object.values(Object.getOwnPropertyDescriptors(value)).every((d) => "value" in d);
}

function asRecord(value: unknown, code: AdmissionCode = "manifest-invalid"): Record<string, unknown> {
  return plainRecord(value) ? value : refuse(code);
}

function keys(obj: Record<string, unknown>, expected: readonly string[], code: AdmissionCode = "manifest-invalid"): void {
  const actual = Object.keys(obj);
  if (actual.length !== expected.length || expected.some((k) => !Object.hasOwn(obj, k))) refuse(code);
}

function text(value: unknown, code: AdmissionCode = "manifest-invalid"): string {
  if (typeof value !== "string" || value.trim().length === 0 || value.length > 8192) refuse(code);
  return value;
}

function id(value: unknown, code: AdmissionCode = "manifest-invalid"): string {
  if (typeof value !== "string" || value.length > 128 || !stableId.test(value)) refuse(code);
  return value;
}

function natural(value: unknown, code: AdmissionCode = "manifest-invalid"): number {
  if (typeof value !== "number" || !Number.isSafeInteger(value) || value < 0) refuse(code);
  return value;
}

function positive(value: unknown, code: AdmissionCode = "manifest-invalid"): number {
  const n = natural(value, code);
  if (n < 1) refuse(code);
  return n;
}

function sha256(value: unknown, code: AdmissionCode = "manifest-invalid"): string {
  if (typeof value !== "string" || !sha256Pattern.test(value)) refuse(code);
  return value;
}

function uniqueIds(value: unknown, code: AdmissionCode = "manifest-invalid"): readonly string[] {
  if (!Array.isArray(value) || value.length === 0 || value.length > 64) refuse(code);
  const values = value.map((x: unknown) => id(x, code));
  if (new Set(values).size !== values.length) refuse(code);
  return Object.freeze(values);
}

function safeRelativePath(value: unknown, maxCharacters: number): string {
  if (typeof value !== "string" || value.length === 0 || value.length > maxCharacters) refuse("path-refused");
  const segments = value.split("/");
  if (segments.some((segment) => !pathSegment.test(segment) || reservedWindowsSegment.test(segment))) {
    refuse("path-refused");
  }
  return value;
}

/** Lexical and approved-root check, independent of platform I/O. */
export function requireFixtureLocator(
  value: unknown,
  roots: readonly string[] = defaultFixtureRegistryPolicy.allowedRoots,
  maxCharacters = defaultFixtureRegistryPolicy.maxPathCharacters,
): string {
  const path = safeRelativePath(value, maxCharacters);
  if (roots.length === 0 || !roots.some((root) => path.startsWith(safeRelativePath(root, maxCharacters) + "/"))) {
    refuse("path-refused");
  }
  return path;
}

export function normalizeFixturePolicy(overrides: Partial<FixtureRegistryPolicy> = {}): FixtureRegistryPolicy {
  const maxInputBytes = positive(overrides.maxInputBytes ?? defaultFixtureRegistryPolicy.maxInputBytes);
  const maxFixtureBytes = positive(overrides.maxFixtureBytes ?? defaultFixtureRegistryPolicy.maxFixtureBytes);
  const maxRecords = positive(overrides.maxRecords ?? defaultFixtureRegistryPolicy.maxRecords);
  const maxInputsPerFixture = positive(overrides.maxInputsPerFixture ?? defaultFixtureRegistryPolicy.maxInputsPerFixture);
  const maxPathCharacters = positive(overrides.maxPathCharacters ?? defaultFixtureRegistryPolicy.maxPathCharacters);
  // Leave room for an extra-byte probe without integer overflow.
  if (maxInputBytes >= Number.MAX_SAFE_INTEGER) refuse("manifest-invalid");
  const allowedTargets = uniqueIds(overrides.allowedTargets ?? defaultFixtureRegistryPolicy.allowedTargets);
  const allowedClasses = uniqueIds(overrides.allowedClasses ?? defaultFixtureRegistryPolicy.allowedClasses);
  const allowedPurposes = uniqueIds(overrides.allowedPurposes ?? defaultFixtureRegistryPolicy.allowedPurposes);
  const rootValues = overrides.allowedRoots ?? defaultFixtureRegistryPolicy.allowedRoots;
  if (!Array.isArray(rootValues) || rootValues.length === 0) refuse("manifest-invalid");
  const allowedRoots = rootValues.map((root: unknown) => safeRelativePath(root, maxPathCharacters));
  if (new Set(allowedRoots).size !== allowedRoots.length) refuse("manifest-invalid");
  return Object.freeze({
    allowedTargets, allowedRoots: Object.freeze(allowedRoots), allowedClasses, allowedPurposes,
    maxInputBytes, maxFixtureBytes, maxRecords, maxInputsPerFixture, maxPathCharacters,
  });
}

function parseGeneration(value: unknown): FixtureGeneration {
  const code = "provenance-refused";
  const obj = asRecord(value, code);
  if (obj.method === "authored-literal") {
    keys(obj, ["method", "encoding", "lineEndings"], code);
    if (obj.encoding !== "utf-8" || obj.lineEndings !== "LF") refuse(code);
    return Object.freeze({ method: "authored-literal", encoding: "utf-8", lineEndings: "LF" });
  }
  if (obj.method === "deterministic-generator") {
    keys(obj, ["method", "generatorId", "sourceRevision", "version", "seed", "parametersSha256", "encoding", "lineEndings"], code);
    if (typeof obj.sourceRevision !== "string" || !gitShaPattern.test(obj.sourceRevision)) refuse(code);
    if (obj.encoding !== "utf-8" && obj.encoding !== "binary") refuse(code);
    if (obj.lineEndings !== "LF" && obj.lineEndings !== "none") refuse(code);
    if (obj.encoding === "binary" && obj.lineEndings !== "none") refuse(code);
    return Object.freeze({
      method: "deterministic-generator",
      generatorId: id(obj.generatorId, code),
      sourceRevision: obj.sourceRevision,
      version: text(obj.version, code), seed: natural(obj.seed, code),
      parametersSha256: sha256(obj.parametersSha256, code),
      encoding: obj.encoding, lineEndings: obj.lineEndings,
    });
  }
  return refuse(code);
}

function parseProvenance(value: unknown, targets: readonly string[], purpose: string): FixtureProvenance {
  const code = "provenance-refused";
  const obj = asRecord(value, code);
  keys(obj, [
    "kind", "source", "creator", "originRef", "permissionRef", "permittedPurpose",
    "permittedTargets", "redistributionPermitted", "generation", "retention",
  ], code);
  if (obj.kind !== "original-synthetic" || obj.permittedPurpose !== purpose ||
      obj.redistributionPermitted !== true || obj.retention !== "preserve-historical-revisions") refuse(code);
  const permittedTargets = uniqueIds(obj.permittedTargets, code);
  if (permittedTargets.length !== targets.length || targets.some((target) => !permittedTargets.includes(target))) refuse(code);
  return Object.freeze({
    kind: "original-synthetic", source: text(obj.source, code), creator: text(obj.creator, code),
    originRef: text(obj.originRef, code), permissionRef: text(obj.permissionRef, code),
    permittedPurpose: purpose, permittedTargets,
    redistributionPermitted: true, generation: parseGeneration(obj.generation), retention: "preserve-historical-revisions",
  });
}

function parseInput(value: unknown, policy: FixtureRegistryPolicy): FixtureInput {
  const obj = asRecord(value);
  keys(obj, ["label", "path", "byteLength", "sha256"]);
  const byteLength = natural(obj.byteLength);
  if (byteLength > policy.maxInputBytes) refuse("budget-exceeded");
  return Object.freeze({
    label: id(obj.label), path: requireFixtureLocator(obj.path, policy.allowedRoots, policy.maxPathCharacters),
    byteLength, sha256: sha256(obj.sha256),
  });
}

function parseFixture(value: unknown, policy: FixtureRegistryPolicy): FixtureRecord {
  const obj = asRecord(value);
  if (!Object.hasOwn(obj, "provenance")) refuse("provenance-refused");
  const fixtureClass = id(obj.class, "provenance-refused");
  const purpose = id(obj.purpose, "provenance-refused");
  if (!policy.allowedClasses.includes(fixtureClass) || !policy.allowedPurposes.includes(purpose)) refuse("provenance-refused");
  keys(obj, ["id", "revision", "class", "issue", "criterion", "purpose", "targets", "inputs", "provenance", "expectation"]);
  const targets = uniqueIds(obj.targets);
  if (targets.some((target) => !policy.allowedTargets.includes(target))) refuse("target-mismatch");
  const provenance = parseProvenance(obj.provenance, targets, purpose);
  if (!Array.isArray(obj.inputs) || obj.inputs.length === 0) refuse("manifest-invalid");
  if (obj.inputs.length > policy.maxInputsPerFixture) refuse("budget-exceeded");
  const inputs = obj.inputs.map((input: unknown) => parseInput(input, policy));
  if (new Set(inputs.map((input) => input.label)).size !== inputs.length ||
      new Set(inputs.map((input) => input.path)).size !== inputs.length) refuse("manifest-invalid");
  let total = 0;
  for (const input of inputs) {
    if (input.byteLength > policy.maxFixtureBytes - total) refuse("budget-exceeded");
    total += input.byteLength;
  }
  const expected = asRecord(obj.expectation);
  keys(expected, ["checkpoint", "contrast", "limitation"]);
  return Object.freeze({
    id: id(obj.id), revision: positive(obj.revision), class: fixtureClass,
    issue: text(obj.issue), criterion: id(obj.criterion), purpose,
    targets, inputs: Object.freeze(inputs), provenance,
    expectation: Object.freeze({ checkpoint: text(expected.checkpoint), contrast: text(expected.contrast), limitation: text(expected.limitation) }),
  });
}

export class FixtureRegistry {
  #records: ReadonlyMap<string, ReadonlyMap<number, FixtureRecord>>;
  readonly policy: FixtureRegistryPolicy;

  private constructor(records: ReadonlyMap<string, ReadonlyMap<number, FixtureRecord>>, policy: FixtureRegistryPolicy) {
    this.#records = records;
    this.policy = policy;
    Object.freeze(this);
  }

  static fromManifest(raw: unknown, overrides?: Partial<FixtureRegistryPolicy>): FixtureRegistry {
    const policy = normalizeFixturePolicy(overrides);
    const obj = asRecord(raw);
    keys(obj, ["schemaVersion", "fixtures"]);
    if (obj.schemaVersion !== 1 || !Array.isArray(obj.fixtures) || obj.fixtures.length === 0) refuse("manifest-invalid");
    if (obj.fixtures.length > policy.maxRecords) refuse("budget-exceeded");

    const byId = new Map<string, Map<number, FixtureRecord>>();
    for (const value of obj.fixtures) {
      const record = parseFixture(value, policy);
      let versions = byId.get(record.id);
      if (!versions) {
        versions = new Map();
        byId.set(record.id, versions);
      }
      if (versions.has(record.revision)) refuse("manifest-invalid");
      versions.set(record.revision, record);
    }
    for (const versions of byId.values()) {
      // No missing historical revisions. Bounded by manifest record count.
      for (let revision = 1; revision <= versions.size; revision++) {
        if (!versions.has(revision)) refuse("manifest-invalid");
      }
    }
    return new FixtureRegistry(byId, policy);
  }

  lookup(query: FixtureLookup): FixtureRecord {
    const fixtureId = id(query?.id, "unknown-fixture");
    const versions = this.#records.get(fixtureId);
    if (!versions) refuse("unknown-fixture", { fixtureId });
    const revision = positive(query?.revision, "unknown-revision");
    const record = versions.get(revision);
    if (!record) refuse("unknown-revision", { fixtureId, revision });
    if (typeof query.target !== "string" || !record.targets.includes(query.target)) {
      refuse("target-mismatch", { fixtureId, revision });
    }
    return record;
  }

  /** Snapshot of already validated, deeply frozen metadata; no input bytes. */
  records(): readonly FixtureRecord[] {
    return Object.freeze([...this.#records.values()].flatMap((versions) => [...versions.values()]));
  }
}

/** Comparison is against a separately pinned prior registry; order-sensitive input
 * arrays and all prior expected/provenance/permission fields remain immutable. */
export function assertAppendOnlyRegistry(previous: FixtureRegistry, current: FixtureRegistry): void {
  const next = new Map(current.records().map((record) => [record.id + "@" + record.revision, record] as const));
  for (const record of previous.records()) {
    const candidate = next.get(record.id + "@" + record.revision);
    // All records come from the same validation/named-field construction.
    if (!candidate || JSON.stringify(candidate) !== JSON.stringify(record)) {
      refuse("history-changed", { fixtureId: record.id, revision: record.revision });
    }
  }
}

export interface FixtureByteSource {
  read(path: string, expectedByteLength: number): Uint8Array | Promise<Uint8Array>;
}
export interface ResolvedFixture {
  readonly identity: FixtureRecord;
  readonly inputs: readonly { readonly identity: FixtureInput; readonly bytes: Uint8Array }[];
}
function safeInputContext(record: FixtureRecord, input: FixtureInput): AdmissionContext {
  return { fixtureId: record.id, revision: record.revision, inputLabel: input.label };
}

function isBytes(value: unknown): value is Uint8Array {
  // Other typed arrays/DataView do not express the same ordered byte contract.
  // Recognize a Uint8Array from another realm without interpreting an arbitrary
  // object as bytes. Clone before any asynchronous work.
  return ArrayBuffer.isView(value) && Object.prototype.toString.call(value) === "[object Uint8Array]";
}

function safeSourceCode(error: unknown): AdmissionCode {
  if (error instanceof FixtureAdmissionError) {
    switch (error.code) {
      case "path-refused":
      case "input-unavailable":
      case "length-mismatch":
      case "budget-exceeded":
        return error.code;
    }
  }
  return "input-unavailable";
}

async function digestBytes(bytes: Uint8Array, context: AdmissionContext): Promise<string> {
  const subtle = globalThis.crypto?.subtle;
  if (!subtle) refuse("hash-unavailable", context);
  try {
    // This is an owned copy, so the ArrayBuffer contains exactly the intended
    // bytes rather than an offset/longer ArrayBuffer or shared mutable storage.
    const hash = await subtle.digest("SHA-256", bytes.buffer as ArrayBuffer);
    return Array.from(new Uint8Array(hash), (byte) => byte.toString(16).padStart(2, "0")).join("");
  } catch {
    refuse("hash-unavailable", context);
  }
}

export async function resolveFixture(registry: FixtureRegistry, query: FixtureLookup, source: FixtureByteSource): Promise<ResolvedFixture> {
  // Lookup performs exact identity, target and provenance checks before the
  // host is invoked. Never fall back to another revision, loader or path.
  const record = registry.lookup(query);
  const inputs: Array<{ readonly identity: FixtureInput; readonly bytes: Uint8Array }> = [];
  for (const input of record.inputs) {
    const context = safeInputContext(record, input);
    let loaded: unknown;
    try {
      loaded = await source.read(input.path, input.byteLength);
    } catch (error) {
      refuse(safeSourceCode(error), context);
    }
    if (!isBytes(loaded)) refuse("input-unavailable", context);
    if (loaded.byteLength !== input.byteLength) refuse("length-mismatch", context);
    let bytes: Uint8Array;
    try {
      bytes = new Uint8Array(loaded);
    } catch {
      refuse("input-unavailable", context);
    }
    if (bytes.byteLength !== input.byteLength) refuse("length-mismatch", context);
    if (await digestBytes(bytes, context) !== input.sha256) refuse("digest-mismatch", context);
    inputs.push(Object.freeze({ identity: input, bytes }));
  }
  // Only a complete validated ordered result escapes; owned byte copies can
  // be consumed/mutated by the runner, but cannot alter the registry or source.
  return Object.freeze({ identity: record, inputs: Object.freeze(inputs) });
}

export async function withAdmittedFixture<T>(
  registry: FixtureRegistry,
  query: FixtureLookup,
  source: FixtureByteSource,
  runner: (fixture: ResolvedFixture) => T | Promise<T>,
): Promise<T> {
  const resolved = await resolveFixture(registry, query, source);
  return await runner(resolved);
}

/** Explicit in-memory/bundled host map; never performs URL or filesystem I/O. */
export function createMapFixtureSource(
  inputs: ReadonlyMap<string, Uint8Array>,
  overrides?: Partial<FixtureRegistryPolicy>,
): FixtureByteSource {
  const policy = normalizeFixturePolicy(overrides);
  const captured = new Map<string, Uint8Array>();
  for (const [locator, raw] of inputs) {
    const path = requireFixtureLocator(locator, policy.allowedRoots, policy.maxPathCharacters);
    if (!isBytes(raw)) refuse("input-unavailable");
    if (raw.byteLength > policy.maxInputBytes) refuse("budget-exceeded");
    captured.set(path, new Uint8Array(raw));
  }
  return Object.freeze({
    read: async (locator: string, expectedByteLength: number): Promise<Uint8Array> => {
      const path = requireFixtureLocator(locator, policy.allowedRoots, policy.maxPathCharacters);
      const length = natural(expectedByteLength);
      if (length > policy.maxInputBytes) refuse("budget-exceeded");
      const bytes = captured.get(path);
      if (!bytes) refuse("input-unavailable");
      if (bytes.byteLength !== length) refuse("length-mismatch");
      return new Uint8Array(bytes);
    },
  });
}
