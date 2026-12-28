/**
 * Explicit Node/Bun test-only fixture source. The portable registry has no
 * import of this adapter. Only an inspected, immutable, host-chosen root is
 * admitted; this is not a race-proof sandbox for attacker-controlled dirs.
 */
import { constants, type Stats } from "node:fs";
import { lstat, open, readdir, realpath, type FileHandle } from "node:fs/promises";
import { isAbsolute, join, relative, sep } from "node:path";
import {
  FixtureAdmissionError,
  normalizeFixturePolicy,
  requireFixtureLocator,
  type AdmissionCode,
  type FixtureByteSource,
  type FixtureRegistryPolicy,
} from "./fixture-registry.ts";

function refuse(code: AdmissionCode): never {
  throw new FixtureAdmissionError(code);
}

function fileIdentityMatches(before: Stats, after: Stats): boolean {
  return before.dev === after.dev && before.ino === after.ino;
}

function inside(root: string, candidate: string): boolean {
  const r = relative(root, candidate);
  return r.length > 0 && r !== ".." && !r.startsWith(".." + sep) && !isAbsolute(r);
}

function safeFsFailure(error: unknown): never {
  if (error instanceof FixtureAdmissionError) throw error;
  if (typeof error === "object" && error !== null && "code" in error && error.code === "ELOOP") {
    refuse("path-refused");
  }
  return refuse("input-unavailable"); // do not leak the original path/cause
}

async function resolveRegularFile(
  root: string,
  originalRoot: Stats,
  locator: string,
): Promise<{ path: string; stat: Stats }> {
  const currentRoot = await lstat(root);
  if (!currentRoot.isDirectory() || currentRoot.isSymbolicLink() || !fileIdentityMatches(originalRoot, currentRoot)) {
    refuse("path-refused");
  }
  let current = root;
  let finalStat: Stats | undefined;
  const segments = locator.split("/");
  for (let index = 0; index < segments.length; index++) {
    const segment = segments[index]!;
    // Explicit name match means case-insensitive FS cannot silently select a
    // different registered filename. No input file content is opened here.
    const names = await readdir(current);
    if (!names.includes(segment)) {
      if (names.some((name) => name.toLowerCase() === segment.toLowerCase())) refuse("path-refused");
      refuse("input-unavailable");
    }
    current = join(current, segment);
    if (!inside(root, current)) refuse("path-refused");
    const stat = await lstat(current);
    if (stat.isSymbolicLink()) refuse("path-refused");
    if (index === segments.length - 1) {
      if (!stat.isFile()) refuse("path-refused");
      finalStat = stat;
    } else if (!stat.isDirectory()) {
      refuse("path-refused");
    }
  }
  if (!finalStat) refuse("path-refused");
  const canonical = await realpath(current);
  if (!inside(root, canonical) || canonical !== current) refuse("path-refused");
  return { path: canonical, stat: finalStat };
}

async function boundedRead(
  file: { path: string; stat: Stats },
  expectedLength: number,
): Promise<Uint8Array> {
  if (file.stat.size !== expectedLength) refuse("length-mismatch");
  let handle: FileHandle | undefined;
  try {
    // Reject a last-component link if the host exposes no-follow; nonblocking
    // avoids waiting indefinitely should a special file be substituted. The
    // verified opened-file identity is checked before any bytes are read.
    const flags = constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0) | (constants.O_NONBLOCK ?? 0);
    handle = await open(file.path, flags);
    const before = await handle.stat();
    if (!before.isFile() || !fileIdentityMatches(file.stat, before)) refuse("path-refused");
    if (before.size !== expectedLength) refuse("length-mismatch");

    // Read at most the authorized declared bytes plus one growth probe. Read
    // from the same descriptor throughout; never use unbounded readFile.
    const buffer = new Uint8Array(expectedLength + 1);
    let offset = 0;
    while (offset < buffer.length) {
      const { bytesRead } = await handle.read(buffer, offset, buffer.length - offset, offset);
      if (bytesRead === 0) break;
      if (!Number.isSafeInteger(bytesRead) || bytesRead < 0 || bytesRead > buffer.length - offset) {
        refuse("input-unavailable");
      }
      offset += bytesRead;
    }
    const after = await handle.stat();
    if (offset !== expectedLength || after.size !== expectedLength) refuse("length-mismatch");
    if (!after.isFile() || !fileIdentityMatches(before, after) ||
        before.mtimeMs !== after.mtimeMs || before.ctimeMs !== after.ctimeMs) refuse("input-unavailable");
    return buffer.slice(0, offset);
  } finally {
    if (handle) await handle.close();
  }
}

/** A host must supply an absolute trusted immutable checkout root explicitly. */
export async function createNodeFixtureSource(
  trustedRoot: string,
  overrides?: Partial<FixtureRegistryPolicy>,
): Promise<FixtureByteSource> {
  if (typeof trustedRoot !== "string" || !isAbsolute(trustedRoot)) refuse("path-refused");
  const policy = normalizeFixturePolicy(overrides);
  let root: string;
  let originalRoot: Stats;
  try {
    root = await realpath(trustedRoot);
    originalRoot = await lstat(root);
    if (!originalRoot.isDirectory() || originalRoot.isSymbolicLink()) refuse("path-refused");
  } catch (error) {
    safeFsFailure(error);
  }
  return Object.freeze({
    read: async (path: string, expectedByteLength: number): Promise<Uint8Array> => {
      const locator = requireFixtureLocator(path, policy.allowedRoots, policy.maxPathCharacters);
      if (!Number.isSafeInteger(expectedByteLength) || expectedByteLength < 0) refuse("manifest-invalid");
      if (expectedByteLength > policy.maxInputBytes) refuse("budget-exceeded");
      try {
        const file = await resolveRegularFile(root, originalRoot, locator);
        return await boundedRead(file, expectedByteLength);
      } catch (error) {
        safeFsFailure(error);
      }
    },
  });
}
