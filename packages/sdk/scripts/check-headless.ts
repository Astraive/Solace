import { lstatSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { isDeepStrictEqual } from "node:util";
import { fileURLToPath } from "node:url";

const manifest = {
  name: "solace-sdk",
  version: "0.0.0",
  private: true,
  type: "module",
  types: "./dist/index.d.ts",
  exports: { ".": {
    types: "./dist/index.d.ts",
    import: "./dist/index.js",
    default: "./dist/index.js",
  } },
  files: ["dist/index.js", "dist/index.d.ts", "dist/session.d.ts", "dist/commands.d.ts", "dist/changes.d.ts", "dist/extensions.d.ts", "dist/selection.d.ts", "dist/effects.d.ts", "dist/document-io.d.ts", "dist/history.d.ts", "dist/extension-resolution.d.ts", "dist/extension-options.d.ts", "dist/binding-capabilities.d.ts"],
  scripts: {
    "check:boundary": "bun scripts/check-headless.ts",
    check: "bun run check:boundary && bun check --no-script -p tsconfig.json",
    build: "bun run check && bun build src/index.ts --dts --format=esm --target=browser --packages=external --outdir=dist && bun scripts/check-built-entry.ts",
    test: "bun run check && bun check --no-script -p tsconfig.test.json && bun test --timeout 60000 test",
    prepack: "bun run build",
  },
};
const compiler = {
  compilerOptions: {
    target: "ESNext",
    module: "Preserve",
    moduleResolution: "bundler",
    lib: ["ESNext"],
    types: [],
    strict: true,
    noEmit: true,
    noUncheckedIndexedAccess: true,
    skipLibCheck: false,
  },
  include: ["src/index.ts", "src/session.ts", "src/commands.ts", "src/changes.ts", "src/extensions.ts", "src/selection.ts", "src/effects.ts", "src/document-io.ts", "src/history.ts", "src/extension-resolution.ts", "src/extension-options.ts", "src/binding-capabilities.ts"],
};

// Closed package entry and eleven owned modules with explicit local edges. The runtime
// scan sees actual value edges; the conservative source-token refusal also
// covers erased type references and unscanned dependency syntax. This is a
// scoped source/package fence, not a general hostile-code sandbox.
const publicEntry = "export {\n  SDK_SESSION_CONTRACT,\n  SessionLifecycleError,\n  openSession,\n  openNegotiatedSession,\n  readBindingCapabilities,\n  type BindingCapabilityRead,\n  type SdkSessionContract,\n  type BindingContext,\n  type SessionOpenRequest,\n  type BindingSnapshot,\n  type BindingDelivery,\n  type BindingOperation,\n  type ScopedSessionBinding,\n  type BindingFactory,\n  type SessionLifecycleState,\n  type SessionLifecycleCode,\n  type EditingSession,\n} from \"./session.js\";\nexport {\n  submitBatch,\n  submitCommand,\n  type BlockParent,\n  type MarkRunInput,\n  type InsertBlockInput,\n  type CommandPropertyValue,\n  type PropertyEntry,\n  type CommandOperation,\n  type CommandOffset,\n  type CommandEndpoint,\n  type CommandSelection,\n  type CommandHistory,\n  type CommandBatch,\n  type SingleCommand,\n  type CommandOptions,\n  type CommandDiagnostic,\n  type CompactMarkAdjustment,\n  type CompactBlock,\n  type CompactRecord,\n  type MappedEndpoint,\n  type CompactSelection,\n  type CompactChangeSet,\n  type BindingCommandReply,\n  type HostCommandReason,\n  type CommandOutcome,\n} from \"./commands.js\";\nexport {\n  SDK_COMPACT_DELIVERY_VERSION,\n  attachChanges,\n  type CompactDeliveryV1,\n  type ProjectionSnapshot,\n  type ProjectionBlock,\n  type ChangeNotification,\n  type ChangeStream,\n} from \"./changes.js\";\nexport {\n  SDK_EXTENSION_CONTRACT,\n  ExtensionLifecycleError,\n  registerExtensions,\n  openRegisteredSession,\n  invokeRegisteredCommand,\n  resolveRegisteredRenderer,\n  type ExtensionOperation,\n  type ExtensionProposal,\n  type ExtensionCompatibility,\n  type ExtensionBindingCapabilities,\n  type ExtensionApiRange,\n  type ExtensionOrigin,\n  type ExtensionBlock,\n  type ExtensionCommand,\n  type ExtensionRenderer,\n  type ExtensionCodec,\n  type ExtensionManifest,\n  type RegisteredExtension,\n  type ExtensionRegistry,\n  type RegistrationRefusalReason,\n  type RegistrationResult,\n  type ExtensionRefusalReason,\n  type ExtensionRefusal,\n  type ExtensionCommandOutcome,\n  type RendererResolution,\n} from \"./extensions.js\";\nexport {\n  SDK_SELECTION_READ_VERSION,\n  SelectionStateError,\n  observeSelection,\n  type SelectionStateReader,\n  type SelectionStateRequest,\n  type SelectionStateReply,\n  type SelectionReadDiagnostic,\n  type CommandAvailability,\n  type SelectionReadReason,\n  type SelectionReadResult,\n  type SelectionUnavailableReason,\n  type LostSelectionRole,\n  type LostSelection,\n  type SelectionChannelValues,\n  type SelectionChannel,\n  type SelectionObserver,\n} from \"./selection.js\";\nexport {\n  attachHostEffects,\n  type EffectToken,\n  type TelemetryEffect,\n  type DocumentEffect,\n  type EffectLane,\n  type EffectSettlement,\n  type HostEffectOptions,\n  type HostEffects,\n} from \"./effects.js\";\nexport {\n  SDK_DOCUMENT_IO_VERSION,\n  PortableImportRefusal,\n  DocumentIOError,\n  createDocumentIO,\n  type PortableTarget,\n  type PortableExportRequest,\n  type PortableImportRequest,\n  type PortableDiagnostic,\n  type PortableIdentity,\n  type PortableAssessment,\n  type PortableReport,\n  type PortableExportBindingReply,\n  type PortablePreviewBindingReply,\n  type PortableCancelBindingReply,\n  type DocumentIOAuthority,\n  type DocumentIOReason,\n  type PendingPortableImport,\n  type CaptureSnapshotResult,\n  type ExportPortableResult,\n  type PreviewPortableResult,\n  type AcceptPortableResult,\n  type CancelPortableResult,\n  type DocumentIO,\n} from \"./document-io.js\";\nexport {\n  SDK_LOCAL_HISTORY_VERSION,\n  readLocalHistory,\n  replayLocalHistory,\n  endLocalTypingRun,\n  type SdkLocalHistoryVersion,\n  type LocalHistoryDirection,\n  type LocalHistoryAction,\n  type LocalHistoryRequest,\n  type LocalHistoryGroup,\n  type LocalHistorySummary,\n  type LocalHistoryReplay,\n  type BindingLocalHistoryReply,\n  type LocalHistoryCapability,\n  type LocalHistoryRefusalReason,\n  type LocalHistoryOutcome,\n} from \"./history.js\";\nexport {\n  resolveExtensionPlan,\n  type ExtensionPeer,\n  type ExtensionPlanEntry,\n  type ResolvedExtensionPeer,\n  type ResolvedExtension,\n  type ExtensionPlan,\n  type ExtensionPlanDiagnostic,\n  type ExtensionPlanRefusal,\n  type ExtensionPlanResult,\n} from \"./extension-resolution.js\";\nexport {\n  SDK_EXTENSION_OPTIONS_VERSION,\n  ExtensionOptionsError,\n  resolveExtensionOptions,\n  openConfiguredSession,\n  type ExtensionOptionValue,\n  type ExtensionOptionEffect,\n  type ExtensionOptionRuntime,\n  type ExtensionOptionDefinition,\n  type ExtensionOptionDescriptor,\n  type ExtensionOptionOverride,\n  type ResolvedExtensionOption,\n  type ResolvedExtensionOptions,\n  type ExtensionOptionsSnapshot,\n  type ExtensionOptionsReason,\n  type ExtensionOptionsRefusal,\n  type ExtensionOptionsUpdate,\n  type ConfiguredExtensionPlan,\n  type ExtensionOptionsPlanResult,\n  type ExtensionOptionsConfiguration,\n  type ConfiguredExtensionSession,\n} from \"./extension-options.js\";\nexport {\n  BindingCapabilityError,\n  negotiateBindingCapabilities,\n  matchNegotiatedFactory,\n  type DeclaredBindingMethod,\n  type DeclaredTransportLimit,\n  type BindingTransportLimits,\n  type DeclaredLocalHistory,\n  type BindingCapabilityOffer,\n  type BindingCapabilityRequirements,\n  type BindingCapabilityDeclaration,\n  type DeclaredBindingPlan,\n  type BindingCapabilityDiagnostic,\n  type BindingNegotiation,\n  type BindingFactoryMatch,\n  type BindingCapabilityPhase,\n  type BindingCapabilityOpenDiagnostic,\n} from \"./binding-capabilities.js\";";
const ownedTypeImport = "import type { LocalHistoryCapability, LocalHistoryRequest, BindingLocalHistoryReply } from \"./history.js\";\n\nimport { SDK_SESSION_CONTRACT, SDK_LOCAL_HISTORY_VERSION, BindingCapabilityError, matchedFactoryOpen,\n  type DeclaredBindingPlan, type BindingCapabilityDeclaration, type BindingCapabilityPhase,\n  type BindingCapabilityOpenDiagnostic } from \"./binding-capabilities.js\";\n\n";
const commandImport = "import { SessionLifecycleError, runCheckedSessionOperation,\n  type BindingContext, type EditingSession } from \"./session.js\";";
const changeImports = "import { SessionLifecycleError, captureProjectedBaseline, deliverProjectionNotice, registerSessionProjection, sessionHasFactory,\n  type BindingContext, type EditingSession } from \"./session.js\";\nimport { readCompactDelivery, readProjectionSnapshot,\n  type BindingCommandReply, type CommandBatch, type CommandPropertyValue, type CompactBlock, type CompactChangeSet,\n  type CompactMarkAdjustment, type CompactRecord, type MarkRunInput } from \"./commands.js\";";
const extensionImports = "import { SDK_SESSION_CONTRACT, openSession, SessionLifecycleError,\n  type BindingContext, type BindingFactory, type EditingSession, type SessionOpenRequest } from \"./session.js\";\nimport { submitBatch, type BindingCommandReply, type CommandBatch, type CommandOperation,\n  type CommandOptions, type CommandOutcome } from \"./commands.js\";";
const selectionImports = "import { type BindingContext } from \"./session.js\";\nimport { type CommandEndpoint, type CommandSelection, type CompactSelection, type MappedEndpoint } from \"./commands.js\";\nimport { type ChangeNotification, type ChangeStream, type ProjectionSnapshot } from \"./changes.js\";";
const historyImports = "import { SessionLifecycleError, runCheckedHistoryOperation,\n  type BindingContext, type EditingSession } from \"./session.js\";\nimport { readHistoryDiagnostic, readHistorySelection,\n  type CommandDiagnostic, type CommandOptions, type CompactSelection } from \"./commands.js\";\n\nimport { SDK_LOCAL_HISTORY_VERSION } from \"./binding-capabilities.js\";\n\n";
const resolverImports = "import { registerExtensions, type ExtensionBindingCapabilities, type ExtensionManifest,\n  type ExtensionRegistry, type RegistrationRefusalReason } from \"./extensions.js\";\nimport type { BindingFactory } from \"./session.js\";\nimport type { BindingCommandReply, CommandBatch } from \"./commands.js\";";
const optionsImports = "import { resolveExtensionPlan, type ExtensionPlan, type ExtensionPlanEntry, type ExtensionPlanDiagnostic } from \"./extension-resolution.js\";\nimport { openRegisteredSession, type ExtensionRegistry, type ExtensionBindingCapabilities } from \"./extensions.js\";\nimport type { BindingFactory, EditingSession, SessionOpenRequest } from \"./session.js\";\nimport type { CommandBatch, BindingCommandReply } from \"./commands.js\";";
const optionsValues = ["ExtensionOptionsError", "SDK_EXTENSION_OPTIONS_VERSION", "openConfiguredSession", "resolveExtensionOptions"];
const resolverValues = ["resolveExtensionPlan"];
const historyValues = ["SDK_LOCAL_HISTORY_VERSION", "endLocalTypingRun", "readLocalHistory", "replayLocalHistory"];
const selectionValues = ["SDK_SELECTION_READ_VERSION", "SelectionStateError", "observeSelection"];
const effectImports = "import type { ChangeStream, ProjectionSnapshot } from \"./changes.js\";\nimport type { BindingContext } from \"./session.js\";";
const ioImports = "import { openSession, SDK_SESSION_CONTRACT, SessionLifecycleError,\n  type BindingContext, type BindingFactory, type EditingSession } from \"./session.js\";\nimport { changeStreamHasFactory, type ChangeStream, type CompactDeliveryV1, type ProjectionSnapshot } from \"./changes.js\";\nimport { type BindingCommandReply, type CommandBatch } from \"./commands.js\";";
const ioValues = ["DocumentIOError", "PortableImportRefusal", "SDK_DOCUMENT_IO_VERSION", "createDocumentIO"];
const extensionValues = ["ExtensionLifecycleError", "SDK_EXTENSION_CONTRACT", "invokeRegisteredCommand", "openRegisteredSession", "registerExtensions", "resolveRegisteredRenderer"];
const publicValues = ["BindingCapabilityError", "DocumentIOError", "ExtensionLifecycleError", "ExtensionOptionsError", "PortableImportRefusal", "SDK_COMPACT_DELIVERY_VERSION", "SDK_DOCUMENT_IO_VERSION", "SDK_EXTENSION_CONTRACT", "SDK_EXTENSION_OPTIONS_VERSION", "SDK_LOCAL_HISTORY_VERSION", "SDK_SELECTION_READ_VERSION", "SDK_SESSION_CONTRACT", "SelectionStateError", "SessionLifecycleError", "attachChanges", "attachHostEffects", "createDocumentIO", "endLocalTypingRun", "invokeRegisteredCommand", "matchNegotiatedFactory", "negotiateBindingCapabilities", "observeSelection", "openConfiguredSession", "openNegotiatedSession", "openRegisteredSession", "openSession", "readBindingCapabilities", "readLocalHistory", "registerExtensions", "replayLocalHistory", "resolveExtensionOptions", "resolveExtensionPlan", "resolveRegisteredRenderer", "submitBatch", "submitCommand"];
const capabilityValues = ["BindingCapabilityError", "SDK_LOCAL_HISTORY_VERSION", "SDK_SESSION_CONTRACT", "matchNegotiatedFactory", "matchedFactoryOpen", "negotiateBindingCapabilities"];
const ownedValues = [
  "SDK_SESSION_CONTRACT", "SessionLifecycleError", "captureProjectedBaseline", "captureSessionBaseline",
  "deliverProjectionNotice", "openNegotiatedSession", "openSession", "readBindingCapabilities", "registerSessionProjection", "runCheckedHistoryOperation", "runCheckedSessionOperation", "runSessionOperation", "sessionHasFactory", "subscribeSessionBinding",
];

function fail(code: string): never {
  throw new Error(`headless:${code}`);
}

function readRegular(path: string, code: string): string {
  try {
    if (!lstatSync(path).isFile()) fail(code);
    return new TextDecoder("utf-8", { fatal: true }).decode(readFileSync(path));
  } catch {
    return fail(code);
  }
}

function checkJson(path: string, expected: unknown, code: string): void {
  try {
    const source = readRegular(path, code);
    // Compare the complete admitted JSON token sequence (whitespace outside
    // strings excepted). No duplicate properties, aliases, or ambiguous
    // manifest/compiler fields may disappear through JSON.parse.
    const compact = source.replace(/"(?:\\.|[^"\\])*"|\s+/g, token => token.startsWith('"') ? token : "");
    if (!isDeepStrictEqual(JSON.parse(source), expected)
      || compact !== JSON.stringify(expected)) fail(code);
  } catch {
    fail(code);
  }
}

export function verifyHeadless(root: string): void {
  const src = join(root, "src");
  try {
    if (!lstatSync(root).isDirectory() || !lstatSync(src).isDirectory()
      || !isDeepStrictEqual(readdirSync(src).sort(), ["binding-capabilities.ts", "changes.ts", "commands.ts", "document-io.ts", "effects.ts", "extension-options.ts", "extension-resolution.ts", "extensions.ts", "history.ts", "index.ts", "selection.ts", "session.ts"])) fail("sources");
  } catch {
    fail("sources");
  }
  checkJson(join(root, "package.json"), manifest, "manifest");
  checkJson(join(root, "tsconfig.json"), compiler, "compiler");
  const source = readRegular(join(src, "index.ts"), "sources");
  const capabilities = readRegular(join(src, "binding-capabilities.ts"), "sources");
  const owned = readRegular(join(src, "session.ts"), "sources");
  const history = readRegular(join(src, "history.ts"), "sources");
  const commands = readRegular(join(src, "commands.ts"), "sources");
  const changes = readRegular(join(src, "changes.ts"), "sources");
  const extensions = readRegular(join(src, "extensions.ts"), "sources");
  const resolver = readRegular(join(src, "extension-resolution.ts"), "sources");
  const options = readRegular(join(src, "extension-options.ts"), "sources");
  const selection = readRegular(join(src, "selection.ts"), "sources");
  const effects = readRegular(join(src, "effects.ts"), "sources");
  const io = readRegular(join(src, "document-io.ts"), "sources");
  let scan: ReturnType<Bun.Transpiler["scan"]>;
  let ownedScan: ReturnType<Bun.Transpiler["scan"]>;
  let capabilityScan: ReturnType<Bun.Transpiler["scan"]>;
  let commandsScan: ReturnType<Bun.Transpiler["scan"]>;
  let changesScan: ReturnType<Bun.Transpiler["scan"]>;
  let extensionScan: ReturnType<Bun.Transpiler["scan"]>;
  let selectionScan: ReturnType<Bun.Transpiler["scan"]>;
  let effectScan: ReturnType<Bun.Transpiler["scan"]>;
  let ioScan: ReturnType<Bun.Transpiler["scan"]>;
  let historyScan: ReturnType<Bun.Transpiler["scan"]>;
  let resolverScan: ReturnType<Bun.Transpiler["scan"]>;
  let optionsScan: ReturnType<Bun.Transpiler["scan"]>;
  try {
    const transpiler = new Bun.Transpiler({ loader: "ts" });
    scan = transpiler.scan(source);
    ownedScan = transpiler.scan(owned);
    capabilityScan = transpiler.scan(capabilities);
    commandsScan = transpiler.scan(commands);
    changesScan = transpiler.scan(changes);
    extensionScan = transpiler.scan(extensions);
    selectionScan = transpiler.scan(selection);
    effectScan = transpiler.scan(effects);
    ioScan = transpiler.scan(io);
    historyScan = transpiler.scan(history);
    resolverScan = transpiler.scan(resolver);
    optionsScan = transpiler.scan(options);
  } catch {
    return fail("source-parse");
  }
  if (!isDeepStrictEqual(scan.imports, [{ kind: "import-statement", path: "./session.js" }, { kind: "import-statement", path: "./commands.js" }, { kind: "import-statement", path: "./changes.js" }, { kind: "import-statement", path: "./extensions.js" }, { kind: "import-statement", path: "./selection.js" }, { kind: "import-statement", path: "./effects.js" }, { kind: "import-statement", path: "./document-io.js" }, { kind: "import-statement", path: "./history.js" }, { kind: "import-statement", path: "./extension-resolution.js" }, { kind: "import-statement", path: "./extension-options.js" }, { kind: "import-statement", path: "./binding-capabilities.js" }])
    || !isDeepStrictEqual(optionsScan.imports, [{ kind: "import-statement", path: "./extension-resolution.js" }, { kind: "import-statement", path: "./extensions.js" }])
    || !isDeepStrictEqual(resolverScan.imports, [{ kind: "import-statement", path: "./extensions.js" }])
    || capabilityScan.imports.length !== 0
    || !isDeepStrictEqual(ownedScan.imports, [{ kind: "import-statement", path: "./binding-capabilities.js" }])
    || !isDeepStrictEqual(historyScan.imports, [{ kind: "import-statement", path: "./session.js" }, { kind: "import-statement", path: "./commands.js" }, { kind: "import-statement", path: "./binding-capabilities.js" }])
    || !isDeepStrictEqual(commandsScan.imports, [{ kind: "import-statement", path: "./session.js" }])
    || !isDeepStrictEqual(changesScan.imports, [{ kind: "import-statement", path: "./session.js" }, { kind: "import-statement", path: "./commands.js" }])
    || selectionScan.imports.length !== 0
    || effectScan.imports.length !== 0
    || !isDeepStrictEqual(ioScan.imports, [{ kind: "import-statement", path: "./session.js" }, { kind: "import-statement", path: "./changes.js" }])
    || !isDeepStrictEqual(extensionScan.imports, [{ kind: "import-statement", path: "./session.js" }, { kind: "import-statement", path: "./commands.js" }])) fail("source-import");
  if (source.trim() !== publicEntry || !isDeepStrictEqual(scan.exports.sort(), publicValues))
    fail("source-shape");
  // The owned module admits no dependency syntax at all, including erased
  // declarations, ambient references, dynamic loaders, or escaped tokens.
  // The ES-only strict library compiler is an independent positive check.
  const forbidden = /\b(?:import|require|from|eval|Function|globalThis|window|document|navigator|fetch|WebSocket|process|Bun|Deno|Buffer)\b|\\u|<reference\b/;
  // One literal is the accepted portable-codec identity, not the browser
  // global. Require its exact known-policy clause and a single occurrence;
  // the conservative token fence remains unchanged everywhere else.
  const extensionBody = extensions.slice(extensionImports.length);
  const codecIdentity = '"solace.document"';
  const codecClause = 'result.portable.format!=="solace.document" || result.portable.formatVersion!==1 ||';
  const codecIdentityOnly = extensionBody.split(codecIdentity).length === 2
    && extensionBody.includes(codecClause);
  // Portable exchange accepts these exact two semantic literal clauses only.
  // A repeated occurrence (even in a comment/string) or broadened clause
  // cannot disable the existing conservative token fence.
  const ioBody = io.slice(ioImports.length);
  const ioVersion = '"sdk-document-io-v1"';
  const ioFormat = '"solace.document"';
  const ioIdentityOnly = ioBody.split(ioVersion).length === 2
    && ioBody.includes('export const SDK_DOCUMENT_IO_VERSION = "sdk-document-io-v1" as const;')
    && ioBody.split(ioFormat).length === 2
    && ioBody.includes('const PORTABLE_FORMAT = "solace.document" as const;');

  // One dependency-free capability owner contains both exact version literals.
  // The lifecycle/history bodies reexport the same constants, never another copy.
  const sessionVersion = '"sdk-session-v1"';
  const historyVersion = '"sdk-local-history-v1"';
  const historyBody = history.slice(historyImports.length);
  const ownedBody = owned.slice(ownedTypeImport.length);
  const versionOnly = capabilities.split(sessionVersion).length === 2
    && capabilities.includes('export const SDK_SESSION_CONTRACT = "sdk-session-v1" as const;')
    && capabilities.split(historyVersion).length === 2
    && capabilities.includes('export const SDK_LOCAL_HISTORY_VERSION = "sdk-local-history-v1" as const;')
    && !historyBody.includes(sessionVersion) && !historyBody.includes(historyVersion)
    && !ownedBody.includes(sessionVersion) && !ownedBody.includes(historyVersion)
    && historyBody.includes('export { SDK_LOCAL_HISTORY_VERSION };')
    && ownedBody.includes('export { SDK_SESSION_CONTRACT };')
    && ownedBody.includes('version.value !== SDK_LOCAL_HISTORY_VERSION');
  // These three exact finite semantic policy literals are not ambient globals.
  // A missing, duplicate, reordered-to-another-clause or changed literal is
  // refused; the same conservative token fence applies to every remaining byte.
  const capabilityLiterals = [
    ['"document-text-bytes"', '  "document-text-bytes":67108864,'],
    ['"document-property-bytes"', '  "document-property-bytes":16777216,'],
    ['"solace.document"', 'const KNOWN_PORTABLE=Object.freeze({format:"solace.document",formatVersion:1,encoding:"utf8-json",requiredFeatures:EMPTY,optionalFeatures:EMPTY} as const);'],
  ] as const;
  const capabilityPolicyOnly = capabilityLiterals.every(([token, clause]) =>
    capabilities.split(token).length === 2 && capabilities.includes(clause));
  const capabilityBody = capabilityLiterals.reduce((body, [token]) => body.replace(token, '""'), capabilities);
  if (!owned.startsWith(ownedTypeImport) || forbidden.test(ownedBody) || !versionOnly
    || !capabilityPolicyOnly || forbidden.test(capabilityBody)
    || !isDeepStrictEqual(capabilityScan.exports.sort(), capabilityValues)
    || !options.startsWith(optionsImports) || forbidden.test(options.slice(optionsImports.length))
    || !isDeepStrictEqual(optionsScan.exports.sort(), optionsValues)
    || !resolver.startsWith(resolverImports) || forbidden.test(resolver.slice(resolverImports.length))
    || !isDeepStrictEqual(resolverScan.exports.sort(), resolverValues)
    || !history.startsWith(historyImports) || forbidden.test(historyBody)
    || !isDeepStrictEqual(historyScan.exports.sort(), historyValues)
    || !isDeepStrictEqual(ownedScan.exports.sort(), ownedValues)
    || !commands.startsWith(commandImport) || forbidden.test(commands.slice(commandImport.length))
    || !isDeepStrictEqual(commandsScan.exports.sort(), ["readCompactChanges", "readCompactDelivery", "readHistoryDiagnostic", "readHistorySelection", "readProjectionSnapshot", "submitBatch", "submitCommand"])
    || !changes.startsWith(changeImports) || forbidden.test(changes.slice(changeImports.length))
    || !isDeepStrictEqual(changesScan.exports.sort(), ["SDK_COMPACT_DELIVERY_VERSION", "attachChanges", "changeStreamHasFactory"])
    || !extensions.startsWith(extensionImports) || !codecIdentityOnly
    || forbidden.test(extensionBody.replace(codecIdentity, '""'))
    || !isDeepStrictEqual(extensionScan.exports.sort(), extensionValues)
    || !selection.startsWith(selectionImports) || forbidden.test(selection.slice(selectionImports.length))
    || !isDeepStrictEqual(selectionScan.exports.sort(), selectionValues)
    || !effects.startsWith(effectImports) || forbidden.test(effects.slice(effectImports.length))
    || !isDeepStrictEqual(effectScan.exports.sort(), ["attachHostEffects"])
    || !io.startsWith(ioImports) || !ioIdentityOnly
    || forbidden.test(ioBody.replace(ioVersion, '""').replace(ioFormat, '""'))
    || !isDeepStrictEqual(ioScan.exports.sort(), ioValues)) fail("source-shape");
}

if (import.meta.main) {
  try {
    verifyHeadless(fileURLToPath(new URL("../", import.meta.url)));
    console.log("SDK headless boundary: private dependency-free entry, lifecycle, commands, change stream, extension, selection, host effects, document exchange and local history modules");
  } catch (error) {
    console.error(error instanceof Error ? error.message : "headless:invalid");
    process.exitCode = 1;
  }
}
