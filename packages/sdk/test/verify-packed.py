#!/usr/bin/env python3
"""Build and exercise the private SDK change stream entry in a fresh external consumer.

This verifies scoped recording-binding lifecycle and projection, not a
registry release, real engine binding or browser runtime.
"""
from __future__ import annotations

import argparse
import importlib.util
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[3]
SDK = ROOT / "packages/sdk"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
EXPECTED_ENTRIES = {
    "package/package.json": "package.json",
    "package/dist/index.js": "dist/index.js",
    "package/dist/index.d.ts": "dist/index.d.ts",
    "package/dist/session.d.ts": "dist/session.d.ts",
    "package/dist/commands.d.ts": "dist/commands.d.ts",
    "package/dist/changes.d.ts": "dist/changes.d.ts",
}


def require(condition: bool, reason: str) -> None:
    if not condition:
        raise RuntimeError(reason)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bun", required=True, type=Path)
    parser.add_argument("--node", required=True, type=Path)
    parser.add_argument("--bun-cache", required=True, type=Path)
    parser.add_argument("--receipt-dir", required=True, type=Path)
    args = parser.parse_args()
    helper_path = ROOT / "scripts/run-scoped-preflight.py"
    spec = importlib.util.spec_from_file_location("scoped_preflight", helper_path)
    require(spec is not None and spec.loader is not None, "cache-helper")
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    out = args.receipt_dir.resolve()
    require(out != ROOT and ROOT not in out.parents and not out.exists(), "fresh-external-receipt-dir")
    require(not (ROOT / "node_modules").exists() and not (SDK / "dist").exists(), "fresh-checkout")
    bun = args.bun.resolve(strict=True)
    node = args.node.resolve(strict=True)
    require(helper.hfile(bun) == BUN_SHA, "bun-binary-pin")
    out.mkdir()
    home = out / "home"
    home.mkdir()
    cache = out / "root-cache"
    cache_identity = helper.copy_bun_cache(args.bun_cache, cache)
    env = {
        "PATH": f"{bun.parent}:{node.parent}:/usr/bin:/bin",
        "HOME": str(home), "XDG_CONFIG_HOME": str(home),
        "BUN_INSTALL_CACHE_DIR": str(cache), "CI": "1", "NO_COLOR": "1",
        "GIT_CONFIG_NOSYSTEM": "1", "GIT_CONFIG_GLOBAL": "/dev/null",
    }
    source = helper.clean_state(ROOT, env)
    steps = []

    def run(label: str, executable: Path, argv: list[str], cwd: Path,
            expected: int = 0, child_env: dict[str, str] = env) -> bytes:
        result = subprocess.run([str(executable), *argv], cwd=cwd, env=child_env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, timeout=120)
        log = out / f"{label}.log"
        log.write_bytes(result.stdout)
        steps.append({
            "id": label, "command": [executable.name, *(
                part.replace(str(out), "<receipt-dir>") for part in argv)],
            "exitCode": result.returncode, "expectedExitCode": expected,
            "log": log.name, "logBytes": log.stat().st_size, "logSha256": helper.hfile(log),
        })
        require(result.returncode == expected, f"{label}-exit")
        return result.stdout

    bun_revision = run("bun-revision", bun, ["--revision"], ROOT).decode().strip()
    require(bun_revision == "1.5.0+9749a871a", "bun-revision")
    node_version = run("node-version", node, ["--version"], ROOT).decode().strip()
    run("frozen-install", bun, ["install", "--frozen-lockfile", "--ignore-scripts", "--prefer-offline"], ROOT)
    run("root-check", bun, ["run", "check"], ROOT)
    run("sdk-test", bun, ["run", "test"], SDK)
    run("root-bootstrap", bun, ["run", "test:bootstrap"], ROOT)
    pack = out / "pack"
    pack.mkdir()
    run("pack", bun, ["pm", "pack", "--destination", str(pack)], SDK)
    archive = pack / "solace-sdk-0.0.0.tgz"
    require(sorted(p.name for p in pack.iterdir()) == [archive.name], "unexpected-pack-output")
    artifacts = []
    with tarfile.open(archive, "r:gz") as tar:
        members = tar.getmembers()
        require(len(members) == len(EXPECTED_ENTRIES)
                and {m.name for m in members} == set(EXPECTED_ENTRIES), "pack-inventory")
        for member in sorted(members, key=lambda m: m.name):
            require(member.isfile(), "pack-nonregular")
            stream = tar.extractfile(member)
            require(stream is not None, "pack-read")
            content = stream.read()
            relative = EXPECTED_ENTRIES[member.name]
            require(content == (SDK / relative).read_bytes(), "pack-builtin-mismatch")
            artifacts.append({"path": relative, "sizeBytes": len(content), "sha256": helper.hbytes(content)})

    # A genuinely separate package manager install of the one local tarball:
    # no source aliases, workspace links, registry packages or root lock edits.
    consumer = out / "consumer"
    consumer.mkdir()
    helper.write(consumer / "package.json", {"name": "solace-sdk-local-consumer", "private": True,
                 "type": "module", "dependencies": {"solace-sdk": "file:../pack/solace-sdk-0.0.0.tgz"}})
    consumer_cache = out / "consumer-cache"
    consumer_cache.mkdir()
    consumer_env = {**env, "BUN_INSTALL_CACHE_DIR": str(consumer_cache)}
    run("consumer-install", bun, ["install", "--ignore-scripts", "--prefer-offline"], consumer, child_env=consumer_env)
    installed = consumer / "node_modules/solace-sdk"
    require(installed.is_dir() and not installed.is_symlink(), "consumer-not-local-installed-package")
    # Bun 1.5's installer adds a private .bun-tag bookkeeping file, not a
    # tar member or SDK output. Keep its identity separate from package bytes.
    tag = installed / ".bun-tag"
    require(tag.is_file() and not tag.is_symlink(), "installer-tag")
    require(not any(p.is_symlink() or not (p.is_file() or p.is_dir()) for p in installed.rglob("*"))
            and sorted(p.relative_to(installed).as_posix() for p in installed.rglob("*") if p.is_file())
            == sorted([*EXPECTED_ENTRIES.values(), ".bun-tag"]), "installed-file-inventory")
    installer_metadata = {"name": ".bun-tag", "sizeBytes": tag.stat().st_size, "sha256": helper.hfile(tag)}
    for entry in artifacts:
        file = installed / entry["path"]
        require(file.is_file() and not file.is_symlink()
                and file.stat().st_size == entry["sizeBytes"]
                and helper.hfile(file) == entry["sha256"], "installed-artifact-mismatch")

    consumer_test = """import { strict as assert } from "node:assert";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import * as sdk from "solace-sdk";
assert.deepEqual(Object.keys(sdk).sort(), ["SDK_COMPACT_DELIVERY_VERSION", "SDK_SESSION_CONTRACT", "SessionLifecycleError", "attachChanges", "openSession", "submitBatch", "submitCommand"]);
assert.equal(sdk.SDK_SESSION_CONTRACT, "sdk-session-v1");
assert.equal(typeof sdk.submitBatch, "function");
assert.equal(typeof sdk.submitCommand, "function");
let released = 0, detached = 0, authorityCalls = 0, captureCalls = 0, notify;
const factory = {
  contract: sdk.SDK_SESSION_CONTRACT, profile: "packed-recording-stream-v1",
  open(req) {
    assert.equal(req.kind, "create");
    const context = Object.freeze({documentId:req.documentId,lineageId:"packed-lineage",revision:"0"});
    return {
      identity: context,
      capture() { captureCalls++; return {context,value:{rootChildIds:["G"],
        blocks:[{id:"G",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:[]}]}}; },
      invoke() { authorityCalls++; throw Error("no public operation"); },
      subscribe(listener) { notify=listener; return () => { detached++; notify=undefined; }; },
      release() { released++; }
    };
  }
};
const session = await sdk.openSession(factory, {kind:"create",documentId:"packed-doc",input:null});
assert.deepEqual(Object.keys(session).sort(), ["dispose","lastAdmittedContext","openContext","profile","state"]);
assert.deepEqual(session.openContext,{documentId:"packed-doc",lineageId:"packed-lineage",revision:"0"});
assert.equal(session.state,"open-needs-snapshot");
assert.equal(session.lastAdmittedContext,null);
assert.equal(sdk.SDK_COMPACT_DELIVERY_VERSION,"sdk-compact-v1");
const stream=await sdk.attachChanges(session);
const events=[];
const unsubscribe=stream.subscribe(e=>events.push(e.kind));
assert.equal(stream.context.revision,"0");
const prior=stream.view;
const delivery={context:{...session.openContext,revision:"next"},value:{version:sdk.SDK_COMPACT_DELIVERY_VERSION,baseRevision:"0",
  changes:{rootListChanged:false,affectedIds:["P","G"],records:[{kind:"Insert",id:"P",parent:"G",index:0,
  block:{type:"paragraph",headingLevel:0,text:"ink",markRuns:[]}}],selection:{kind:"unrequested"}}}};
notify(delivery);notify(delivery);
assert.equal(stream.context.revision,"next");
assert.deepEqual(stream.view.rootChildIds,["G"]);
assert.deepEqual(stream.view.blocks.map(b=>b.id),["G","P"]);
assert.deepEqual(prior.blocks[0].childIds,[]);
assert.deepEqual(events,["snapshot","delta"]);
unsubscribe();
assert.equal(captureCalls,1);
const done = session.dispose();
assert.equal(session.dispose(),done);
await done;
assert.equal(session.state,"disposed");
assert.equal(stream.state,"disposed");
assert.equal(stream.view,null);
assert.equal(released,1);
assert.equal(detached,1);
assert.equal(authorityCalls,0);
assert.equal(typeof globalThis.document, "undefined");
assert.equal(typeof globalThis.window, "undefined");
assert.equal(fileURLToPath(import.meta.resolve("solace-sdk")),
             join(process.cwd(), "node_modules/solace-sdk/dist/index.js"));
console.log(JSON.stringify({contract:sdk.SDK_SESSION_CONTRACT,domFree:true,
  resolved:"node_modules/solace-sdk/dist/index.js",runtime:process.versions.bun?"bun":"node",
  disposed:session.state,releaseCount:released,detachCount:detached,authorityCalls,captureCalls,events}));
"""
    (consumer / "consumer.mjs").write_text(consumer_test)
    observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-consumer", executable, ["consumer.mjs"], consumer, child_env=consumer_env))
        require(body == {"contract": "sdk-session-v1", "domFree": True,
                "resolved": "node_modules/solace-sdk/dist/index.js", "runtime": name,
                "disposed": "disposed", "releaseCount": 1, "detachCount": 1, "authorityCalls": 0,
                "captureCalls": 1, "events": ["snapshot", "delta"]}, "consumer-observation")
        observed[name] = body

    types = """import { SDK_SESSION_CONTRACT, openSession, type SdkSessionContract,
  submitBatch, submitCommand, attachChanges, type BindingFactory, type EditingSession,
  type ProjectionSnapshot, type CompactDeliveryV1, type ChangeStream, type ChangeNotification,
  type CommandBatch, type BindingCommandReply, type CommandOutcome } from "solace-sdk";
const contract: SdkSessionContract = SDK_SESSION_CONTRACT;
const factory: BindingFactory<null, CommandBatch, BindingCommandReply, unknown, unknown> = {
  contract, profile: "typed-recording-lifecycle",
  open(request) {
    return {
      identity: {documentId: request.documentId, lineageId:"typed-lineage",revision:"0"},
      capture() { throw Error("not a public capture"); },
      invoke() { throw Error("not a public command"); },
      subscribe() { return () => {}; },
      release() {},
    };
  },
};
const opened: Promise<EditingSession<CommandBatch, BindingCommandReply, unknown, unknown>> =
  openSession(factory, {kind:"create",documentId:"typed-doc",input:null});
const probe = (session: Awaited<typeof opened>, batch: CommandBatch): Promise<CommandOutcome> =>
  submitBatch(session, batch);
const single = (session: Awaited<typeof opened>, context: CommandBatch["context"]): Promise<CommandOutcome> =>
  submitCommand(session, {context, operation:{kind:"insert",parent:{kind:"root"},index:0,id:"g",block:{type:"group"}},
    selection:{kind:"unrequested"},history:{kind:"command"}});
const observe = async (session: EditingSession<CommandBatch, BindingCommandReply, ProjectionSnapshot, CompactDeliveryV1>):
  Promise<ChangeStream> => {
  const stream = await attachChanges(session);
  const listener = (event: ChangeNotification): void => { if (event.kind === "delta") { const revision:string = event.baseRevision; void revision; } };
  const unsubscribe = stream.subscribe(listener); unsubscribe(); return stream;
};
"""
    (consumer / "positive.ts").write_text(types)
    (consumer / "negative.ts").write_text(types + 'const invalid: SdkSessionContract = "wrong-contract";\n')
    (consumer / "private-negative.ts").write_text('import { runSessionOperation, runCheckedSessionOperation, captureProjectedBaseline, registerSessionProjection, readCompactDelivery } from "solace-sdk";\n')
    strict = {"target": "ESNext", "module": "Preserve", "moduleResolution": "bundler",
              "lib": ["ESNext"], "types": [], "strict": True, "noEmit": True,
              "noUncheckedIndexedAccess": True, "skipLibCheck": False}
    for case in ("positive", "negative", "private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("type-positive", bun, ["check", "--no-script", "-p", "positive.json"], consumer, child_env=consumer_env)
    diagnostic = run("type-negative", bun, ["check", "--no-script", "-p", "negative.json"], consumer,
                     expected=1, child_env=consumer_env).decode()
    require("TS2322" in diagnostic and "wrong-contract" in diagnostic and "sdk-session-v1" in diagnostic,
            "type-negative-diagnostic")
    private_diagnostic = run("private-type-negative", bun,
        ["check", "--no-script", "-p", "private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode()
    private_lines = private_diagnostic.splitlines()
    for code, name in (("TS2305", "runSessionOperation"), ("TS2305", "runCheckedSessionOperation"),
                       ("TS2305", "captureProjectedBaseline"), ("TS2305", "registerSessionProjection"),
                       ("TS2724", "readCompactDelivery")):
        require(sum(f"error {code}:" in line and f"'{name}'" in line for line in private_lines) == 1,
                "private-operation-type-negative-diagnostic")

    # No UI dependency install or attempted publication. The same actual
    # prepack/build checker refuses the deliberately forbidden source before
    # emitting JS, declaration or tarball.
    rejected = out / "forbidden-sdk"
    rejected.mkdir()
    for name in ("package.json", "tsconfig.json"):
        shutil.copy2(SDK / name, rejected / name)
    for name in ("src", "scripts"):
        shutil.copytree(SDK / name, rejected / name)
    entry = rejected / "src/index.ts"
    entry.write_text('import { createElement } from "react";\n' + entry.read_text())
    negative_pack = out / "forbidden-pack"
    negative_pack.mkdir()
    refusal = run("forbidden-presentation-pack", bun,
                  ["pm", "pack", "--destination", str(negative_pack)], rejected,
                  expected=1, child_env=consumer_env)
    require(b"headless:source-import" in refusal and not list(negative_pack.iterdir())
            and not (rejected / "dist").exists(), "presentation-refusal-before-artifact")

    require(helper.clean_state(ROOT, env) == source, "source-or-lock-modified")
    procedure = [str(Path(__file__).relative_to(ROOT)), str(helper_path.relative_to(ROOT)),
                 "packages/sdk/scripts/check-headless.ts", "packages/sdk/test/headless.test.ts",
                 "packages/sdk/src/index.ts", "packages/sdk/src/session.ts", "packages/sdk/test/session.test.ts",
                 "packages/sdk/src/commands.ts", "packages/sdk/test/commands.test.ts",
                 "packages/sdk/src/changes.ts", "packages/sdk/test/changes.test.ts", "packages/sdk/test/stream-trace.test.ts",
                 "tests/fixtures/sdk/changes-v1/recording-stream-v1.json",
                 "scripts/check-bun-workspace.ts", "tests/workspace/bun-bootstrap.test.ts"]
    helper.write(out / "receipt.json", {
        "schema": "solace.sdk-change-stream-entry-receipt.v1",
        "scope": "Private local tarball, isolated DOM-free Node/Bun ESM public lifecycle, command and recording change stream declarations; independent literal recording trace in package tests",
        "status": "Pass", "source": source, "sourceUnchanged": True,
        "host": {"system": platform.system(), "machine": platform.machine()},
        "tools": {"bun": {"revision": bun_revision, "sha256": helper.hfile(bun)},
                  "node": {"version": node_version, "sha256": helper.hfile(node)}},
        "cache": cache_identity, "steps": steps,
        "archive": {"name": archive.name, "sizeBytes": archive.stat().st_size, "sha256": helper.hfile(archive)},
        "artifacts": artifacts, "installedArtifactsMatch": True, "installerMetadata": installer_metadata,
        "consumers": observed,
        "typeNegative": "TS2322 wrong-contract is not assignable to sdk-session-v1",
        "privateOperationTypeNegative": "TS2305 (four raw operation/projected capture/register imports), TS2724 (readCompactDelivery); all five absent",
        "presentationRefusal": {"code": "headless:source-import", "archiveCount": 0, "distPresent": False},
        "procedure": {name: helper.hfile(ROOT / name) for name in procedure},
        "browserRuntime": "Not run", "registryPublication": "Not run",
        "sessionLifecycle": "Pass: scoped recording binding only",
        "realEngineBindingInPackedConsumer": "Not run", "checkedCommandSurface": "Pass",
        "projection": "Pass: scoped recording binding only; real engine binding/browser Not run",
    })
    print("SDK packed public lifecycle, recording change stream and boundary checks: Pass")


if __name__ == "__main__":
    main()
