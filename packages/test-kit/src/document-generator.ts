/**
 * Deterministic, original synthetic semantic workload plans. This test-only
 * generator is not the portable codec, editor runtime or benchmark runner.
 * v1 faithfully ports the six pinned SQA-S0 Python recipe bytes. v2 is a
 * distinct required-list-intent plan; current CORE-001/CODEC-001 must not
 * silently pretend groups constitute a supported list schema.
 */
export const s0Seed = 20261228;
export const blockCounts = [1000, 10000, 50000] as const;
export type BlockCount = typeof blockCounts[number];
export type WorkloadProfile = "plain" | "rich" | "mixed-lists";
export interface FixtureRecipe {
  readonly fixtureId: string;
  readonly fixtureRevision: number;
  readonly generatorRevision: 1 | 2;
  readonly seed: number;
  readonly profile: WorkloadProfile;
  readonly blockCount: BlockCount;
}

export type GeneratorErrorCode = "invalid-recipe" | "stale-identity" | "invalid-plan" | "hash-unavailable";
export class WorkloadGeneratorError extends Error {
  readonly code: GeneratorErrorCode;
  constructor(code: GeneratorErrorCode) { super(code); this.name = "WorkloadGeneratorError"; this.code = code; }
}
function refuse(code: GeneratorErrorCode): never { throw new WorkloadGeneratorError(code); }

export interface MarkRange {
  readonly startByte: number;
  readonly endByte: number;
  readonly marks: readonly ("bold" | "emphasis")[];
}
interface GroupBlock {
  readonly blockId: string;
  readonly type: "group";
  readonly properties: Record<string, never>;
  readonly childIds: string[]; // populated before the canonical output is frozen
}
interface ParagraphBlock {
  readonly blockId: string;
  readonly type: "paragraph";
  readonly properties: Record<string, never>;
  readonly childIds: readonly [];
  readonly text: string;
  readonly expectedMarks: readonly MarkRange[];
}
interface HeadingBlock {
  readonly blockId: string;
  readonly type: "heading";
  readonly properties: { readonly level: 2 };
  readonly childIds: readonly [];
  readonly text: string;
  readonly expectedMarks: readonly MarkRange[];
}
export type WorkloadBlock = GroupBlock | ParagraphBlock | HeadingBlock;

export interface CoreWorkloadStats {
  readonly totalBlocks: number;
  readonly groupBlocks: number;
  readonly headingBlocks: number;
  readonly paragraphBlocks: number;
  readonly depth: number;
  readonly textBytes: number;
  readonly maxBlockTextBytes: number;
}
export interface WorkloadListIntent {
  readonly listId: string;
  readonly containerBlockId: string;
  readonly kind: "ordered" | "bullet";
  readonly start: number | null;
  readonly itemBlockIds: readonly string[];
  readonly parent: { readonly listId: string; readonly itemBlockId: string } | null;
}
export interface ListIntentPlan {
  readonly conversionDisposition: "requires-reviewed-list-schema";
  readonly conversionContract: string;
  readonly lists: readonly WorkloadListIntent[];
}
interface ReferenceEdit {
  readonly blockId: string;
  readonly sourceCaret: { readonly byteOffset: number; readonly affinity: "after" };
  readonly insertText: "!";
  readonly expectedText: string;
  readonly expectedCaret: { readonly byteOffset: number; readonly affinity: "after" };
  readonly expectedSuccessorRevision: 2;
  readonly unchanged: string;
}
export interface DocumentWorkloadPlan {
  readonly fixtureId: string;
  readonly fixtureRevision: number;
  readonly definition: string;
  readonly seed: number;
  readonly profile: WorkloadProfile;
  readonly documentIdentity: string;
  readonly candidateStartingRevision: 1;
  readonly rootChildIds: readonly string[];
  readonly blocks: readonly WorkloadBlock[];
  readonly stats: CoreWorkloadStats;
  readonly referenceFirstEdit: ReferenceEdit;
  readonly contrast: string;
  /** v1 has no extra wire fields; v2 list intent is deliberately plan-only. */
  readonly generatorRevision?: 2;
  readonly listIntent?: ListIntentPlan;
}
export interface CanonicalWorkloadStats {
  readonly core: CoreWorkloadStats;
  readonly rootWidth: number;
  readonly maximumChildren: number;
  readonly markRuns: number;
  readonly markedTextBlocks: number;
  readonly textLengthDistribution: {
    readonly zero: number;
    readonly oneTo32: number;
    readonly thirtyThreeTo256: number;
    readonly twoFiftySevenTo4096: number;
    readonly over4096: number;
  };
  readonly listIntent: { readonly lists: number; readonly items: number; readonly ordered: number; readonly bullet: number; readonly nested: number } | null;
}
export interface GeneratedDocumentFixture {
  readonly recipe: FixtureRecipe;
  readonly plan: DocumentWorkloadPlan;
  readonly bytes: Uint8Array;
  readonly sha256: string;
}

const encoder = new TextEncoder();
const mixedBytes = new Uint8Array([0x41, 0x65, 0xcc, 0x81, 0xf0, 0x9f, 0x91, 0xa9, 0xe2, 0x80, 0x8d, 0xf0, 0x9f, 0x92, 0xbb, 0xd7, 0x90, 0xd7, 0x91, 0x5a]);
const mixedText = new TextDecoder("utf-8", { fatal: true }).decode(mixedBytes);

export function makeFixtureRecipe(
  profile: WorkloadProfile,
  count: BlockCount,
  seed = s0Seed,
  revision = 1,
): FixtureRecipe {
  if (profile !== "plain" && profile !== "rich" && profile !== "mixed-lists") refuse("invalid-recipe");
  if (!blockCounts.includes(count) || !Number.isSafeInteger(seed) || seed < 0 ||
      !Number.isSafeInteger(revision) || revision < 1) refuse("invalid-recipe");
  if (revision === 1 && seed !== s0Seed) refuse("stale-identity");
  return Object.freeze({
    fixtureId: profile === "mixed-lists" ? "qa006-benchmark-mixed-lists-" + count : "s0-benchmark-" + profile + "-" + count,
    fixtureRevision: revision,
    generatorRevision: profile === "mixed-lists" ? 2 : 1,
    seed, profile, blockCount: count,
  });
}

function checkedRecipe(recipe: FixtureRecipe): FixtureRecipe {
  const expected = makeFixtureRecipe(recipe.profile, recipe.blockCount, recipe.seed, recipe.fixtureRevision);
  if (recipe.fixtureId !== expected.fixtureId || recipe.generatorRevision !== expected.generatorRevision) {
    refuse("invalid-recipe");
  }
  return expected;
}

function padded(value: number, width: number): string {
  return String(value).padStart(width, "0");
}

function textBlock(index: number, text: string, marks: readonly MarkRange[], heading: boolean): ParagraphBlock | HeadingBlock {
  const blockId = "p" + padded(index, 6);
  if (heading) return { blockId, type: "heading", properties: { level: 2 }, childIds: [], text, expectedMarks: marks };
  return { blockId, type: "paragraph", properties: {}, childIds: [], text, expectedMarks: marks };
}

function derivedTree(rows: readonly WorkloadBlock[], root: readonly string[]): { ordered: WorkloadBlock[]; stats: CoreWorkloadStats } {
  const table = new Map(rows.map((row) => [row.blockId, row] as const));
  if (table.size !== rows.length) refuse("invalid-plan");
  const seen = new Set<string>();
  const ordered: WorkloadBlock[] = [];
  let depth = 0, groupBlocks = 0, headingBlocks = 0, paragraphBlocks = 0, textBytes = 0, maxBlockTextBytes = 0;
  const stack = [...root].reverse().map((id) => ({ id, level: 1 }));
  while (stack.length) {
    const current = stack.pop()!;
    const block = table.get(current.id);
    if (!block || seen.has(current.id) || current.level > 128) refuse("invalid-plan");
    seen.add(current.id);
    ordered.push(block);
    depth = Math.max(depth, current.level);
    if (block.type === "group") {
      groupBlocks++;
      for (let index = block.childIds.length - 1; index >= 0; index--) {
        stack.push({ id: block.childIds[index]!, level: current.level + 1 });
      }
    } else {
      if (block.childIds.length !== 0) refuse("invalid-plan");
      const bytes = encoder.encode(block.text).byteLength;
      if (bytes > 1_048_576) refuse("invalid-plan");
      textBytes += bytes;
      if (textBytes > 67_108_864) refuse("invalid-plan");
      maxBlockTextBytes = Math.max(maxBlockTextBytes, bytes);
      if (block.type === "heading") headingBlocks++;
      else paragraphBlocks++;
    }
  }
  if (seen.size !== rows.length) refuse("invalid-plan");
  return {
    ordered,
    stats: { totalBlocks: ordered.length, groupBlocks, headingBlocks, paragraphBlocks, depth, textBytes, maxBlockTextBytes },
  };
}

function buildListIntent(groups: readonly GroupBlock[], table: ReadonlyMap<string, WorkloadBlock>): ListIntentPlan {
  const select = (index: number, limit: number): string[] => {
    const group = groups[index];
    if (!group) refuse("invalid-plan");
    const items = group.childIds.filter((id) => table.get(id)?.type === "paragraph").slice(0, limit);
    if (items.length < 2) refuse("invalid-plan");
    return items;
  };
  const rootItems = select(3, 5);
  const lists: WorkloadListIntent[] = [
    { listId: "ordered-deep", containerBlockId: "g03", kind: "ordered", start: 3, itemBlockIds: rootItems, parent: null },
    { listId: "bullet-nested", containerBlockId: "g04", kind: "bullet", start: null, itemBlockIds: select(4, 6), parent: { listId: "ordered-deep", itemBlockId: rootItems[0]! } },
    { listId: "bullet-wide", containerBlockId: "g20", kind: "bullet", start: null, itemBlockIds: select(20, 64), parent: null },
    { listId: "ordered-wide", containerBlockId: "g21", kind: "ordered", start: 1, itemBlockIds: select(21, 64), parent: null },
  ];
  return {
    conversionDisposition: "requires-reviewed-list-schema",
    conversionContract: "Required list intent is non-portable plan data, not an admitted CORE-001 block type. A converter must preserve ordered/bullet roles, start, item identities/order, nested parent and marks in a reviewed list schema, or refuse; never flatten to groups or misreport portable parity. Re-pin conversion and actual block counts for comparisons.",
    lists,
  };
}

function buildPlan(recipe: FixtureRecipe): DocumentWorkloadPlan {
  const rich = recipe.profile !== "plain";
  const withLists = recipe.profile === "mixed-lists";
  const rows: WorkloadBlock[] = [];
  const root: string[] = [];
  const groups: GroupBlock[] = [];
  if (rich) {
    for (let i = 0; i < 32; i++) groups.push({ blockId: "g" + padded(i, 2), type: "group", properties: {}, childIds: [] });
    for (let i = 0; i < 15; i++) groups[i]!.childIds.push(groups[i + 1]!.blockId);
    root.push(groups[0]!.blockId, ...groups.slice(16).map(group => group.blockId));
    rows.push(...groups);
  }
  const texts = recipe.blockCount - groups.length;
  const appendIndex = Math.floor(texts / 2);
  for (let i = 0; i < texts; i++) {
    let text = "Entry " + padded(i, 6) + " seed " + recipe.seed;
    if (rich) {
      if (i === 0) text = "x".repeat(65_536);
      else if (i === 1) text = mixedText;
      else if (i % 11 === 0) text = "Heading " + padded(i, 6);
    }
    const heading = rich && i > 1 && i !== appendIndex && i % 11 === 0;
    let marks: MarkRange[] = [];
    if (rich && i > 1 && i !== appendIndex && !heading && i % 3 === 0) {
      marks = [{ startByte: 0, endByte: 5, marks: ["bold"] }];
    }
    if (rich && i === 1) marks = [{ startByte: 4, endByte: 15, marks: ["bold"] }];
    // v2 exercises the other known attribute-free mark without changing any
    // historical S0 v1 bytes or the unmarked append reference.
    if (withLists && i > 2 && i !== appendIndex && !heading && i % 5 === 0) {
      marks = [{ startByte: 0, endByte: 5, marks: marks.length ? ["bold", "emphasis"] : ["emphasis"] }];
    }
    const row = textBlock(i, text, marks, heading);
    rows.push(row);
    if (groups.length) groups[i % groups.length]!.childIds.push(row.blockId);
    else root.push(row.blockId);
  }
  const { ordered, stats } = derivedTree(rows, root);
  if (stats.totalBlocks !== recipe.blockCount) refuse("invalid-plan");
  const table = new Map(rows.map((row) => [row.blockId, row] as const));
  const anchor = table.get("p" + padded(appendIndex, 6));
  if (!anchor || anchor.type !== "paragraph" || anchor.expectedMarks.length) refuse("invalid-plan");
  const offset = encoder.encode(anchor.text).byteLength;
  const referenceFirstEdit: ReferenceEdit = {
    blockId: anchor.blockId,
    sourceCaret: { byteOffset: offset, affinity: "after" },
    insertText: "!", expectedText: anchor.text + "!",
    expectedCaret: { byteOffset: offset + 1, affinity: "after" },
    expectedSuccessorRevision: 2,
    unchanged: "All unrelated document content, IDs, marks and order; host focus/selection at declared target and actual correct render also required.",
  };
  const common = {
    fixtureId: recipe.fixtureId,
    fixtureRevision: recipe.fixtureRevision,
    definition: withLists ? "Private semantic mixed workload plan with required list intent, not a portable encoding" : "Private semantic workload plan, not a portable encoding",
    seed: recipe.seed,
    profile: recipe.profile,
    documentIdentity: "doc-bench-" + recipe.profile + "-" + recipe.blockCount,
    candidateStartingRevision: 1 as const,
    rootChildIds: root,
    blocks: ordered,
    stats,
    referenceFirstEdit,
    contrast: "Correct document text with wrong/unobserved caret or focus must fail timing eligibility. Handler-only timestamps are not actual presentation; mismatched baseline feature/target is non-comparable.",
  };
  return withLists ? { ...common, generatorRevision: 2, listIntent: buildListIntent(groups, table) } : common;
}

/** Stable sorted object-key JSON, UTF-8, exactly one trailing LF, no whitespace
 * or Unicode normalization other than the explicit serialization. v1 matches
 * Python json.dumps(ensure_ascii=False, sort_keys=True, separators=(',',':')). */
function canonicalJson(value: unknown): string {
  if (value === null || typeof value === "boolean" || typeof value === "string") return JSON.stringify(value);
  if (typeof value === "number" && Number.isSafeInteger(value)) return JSON.stringify(value);
  if (Array.isArray(value)) return "[" + value.map(canonicalJson).join(",") + "]";
  if (typeof value === "object" && value !== null) {
    const object = value as Record<string, unknown>;
    const keys = Object.keys(object).sort();
    return "{" + keys.map((key) => JSON.stringify(key) + ":" + canonicalJson(object[key])).join(",") + "}";
  }
  return refuse("invalid-plan");
}
export function canonicalSemanticBytes(value: DocumentWorkloadPlan | FixtureRecipe): Uint8Array {
  return encoder.encode(canonicalJson(value) + "\n");
}
export async function sha256Hex(bytes: Uint8Array): Promise<string> {
  const subtle = globalThis.crypto?.subtle;
  if (!subtle) refuse("hash-unavailable");
  try {
    const owned = new Uint8Array(bytes);
    const digest = await subtle.digest("SHA-256", owned.buffer);
    return Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, "0")).join("");
  } catch {
    refuse("hash-unavailable");
  }
}

export async function generateDocumentFixture(recipe: FixtureRecipe): Promise<GeneratedDocumentFixture> {
  const checked = checkedRecipe(recipe);
  const plan = buildPlan(checked);
  const bytes = canonicalSemanticBytes(plan);
  return { recipe: checked, plan, bytes, sha256: await sha256Hex(bytes) };
}

export function canonicalWorkloadStats(plan: DocumentWorkloadPlan): CanonicalWorkloadStats {
  const { stats } = derivedTree(plan.blocks, plan.rootChildIds);
  const distribution = { zero: 0, oneTo32: 0, thirtyThreeTo256: 0, twoFiftySevenTo4096: 0, over4096: 0 };
  let maximumChildren = 0, markRuns = 0, markedTextBlocks = 0;
  for (const b of plan.blocks) {
    maximumChildren = Math.max(maximumChildren, b.childIds.length);
    if (b.type === "group") continue;
    const length = encoder.encode(b.text).byteLength;
    if (length === 0) distribution.zero++;
    else if (length <= 32) distribution.oneTo32++;
    else if (length <= 256) distribution.thirtyThreeTo256++;
    else if (length <= 4096) distribution.twoFiftySevenTo4096++;
    else distribution.over4096++;
    if (b.expectedMarks.length) markedTextBlocks++;
    markRuns += b.expectedMarks.length;
  }
  const lists = plan.listIntent?.lists;
  return {
    core: stats, rootWidth: plan.rootChildIds.length, maximumChildren,
    markRuns, markedTextBlocks, textLengthDistribution: distribution,
    listIntent: lists ? {
      lists: lists.length,
      items: lists.reduce((sum, list) => sum + list.itemBlockIds.length, 0),
      ordered: lists.filter(list => list.kind === "ordered").length,
      bullet: lists.filter(list => list.kind === "bullet").length,
      nested: lists.filter(list => list.parent !== null).length,
    } : null,
  };
}
