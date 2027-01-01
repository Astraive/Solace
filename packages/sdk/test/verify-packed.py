#!/usr/bin/env python3
"""Build and exercise the private SDK effects/selection/extension/change stream entry in a fresh external consumer.

This verifies scoped recording-binding lifecycle, projection, selection and opt-in effects, not a
registry release, real engine binding or browser runtime.
"""
from __future__ import annotations

import argparse
import base64
import hashlib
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
    "package/dist/extensions.d.ts": "dist/extensions.d.ts",
    "package/dist/selection.d.ts": "dist/selection.d.ts",
    "package/dist/effects.d.ts": "dist/effects.d.ts",
    "package/dist/document-io.d.ts": "dist/document-io.d.ts",
    "package/dist/history.d.ts": "dist/history.d.ts",
    "package/dist/extension-resolution.d.ts": "dist/extension-resolution.d.ts",
    "package/dist/extension-options.d.ts": "dist/extension-options.d.ts",
    "package/dist/binding-capabilities.d.ts": "dist/binding-capabilities.d.ts",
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
    # Original independent Stage B oracle and the separate path-safe
    # current accepted admission. Bind historical accepted Git pins in
    # the admitted tree and actual restacked Stage A bodies in HEAD.
    capability_fixture = ROOT / "tests/fixtures/sdk/binding-capabilities-entry-v1"
    capability_files = {
        "consumer-capabilities.mjs": "consumer-capabilities.mjs",
        "current-accepted-admission-v1.json": "capability-current-admission.json",
        "independent-expectation-v1.json": "capability-independent.json",
        "positive.ts": "capability-positive.ts",
        "type-negative.ts": "capability-negative.ts",
        "private-negative.ts": "capability-private-negative.ts",
    }
    capability_admission = json.loads((capability_fixture / "fixture-admission-v1.json").read_bytes())
    require(capability_admission["schema"] == "solace.sdk030-private-packed-observation-plan.v1"
            and set(capability_admission["files"]) == set(capability_files)
            and {f.name for f in capability_fixture.iterdir()} == set(capability_files) | {"fixture-admission-v1.json"},
            "capability-fixture-inventory")
    capability_data = {}
    for name, dest in capability_files.items():
        path = capability_fixture / name
        require(path.is_file() and not path.is_symlink(), "capability-fixture-regular")
        raw = path.read_bytes()
        require(capability_admission["files"][name] == {"bytes": len(raw), "sha256": helper.hbytes(raw)},
                "capability-fixture-pin")
        capability_data[dest] = raw
    capability_raw = capability_data["capability-independent.json"]
    current_raw = capability_data["capability-current-admission.json"]
    require(len(capability_raw) == 45346 and helper.hbytes(capability_raw) ==
            "876ac31f7901413d85630c61de0a55c64cc8de0a516abcf2c1fa85308d5c9223"
            and len(current_raw) == 23682 and helper.hbytes(current_raw) ==
            "ef6a132c2d1800fe52e8a218d0a32141e3574c5b96a77bd9b9d37d5baca60ab2",
            "capability-independent-admission")
    capability_bank = json.loads(capability_raw)
    current_admission = json.loads(current_raw)
    accepted = current_admission["accepted"]
    revision = accepted["revision"]
    require(revision == "e6e7c3f8295563d5dbd1129da2100f3c63fe05bc"
            and accepted["tree"] == "c9e2b3f78f99d892c7769715c73154401ea16ecf"
            and helper.command(["/usr/bin/git", "rev-parse", revision + "^{tree}"], ROOT, env).decode().strip() == accepted["tree"]
            and subprocess.run(["/usr/bin/git", "merge-base", "--is-ancestor", revision, source["sourceRevision"]],
                               cwd=ROOT, env=env, check=False).returncode == 0
            and current_admission["currentStageBOriginalBank"]["path"] ==
                "tests/fixtures/sdk/binding-capabilities-entry-v1/independent-expectation-v1.json",
            "capability-current-admission-source")
    def tree_pin(rev: str, name: str) -> tuple[str, str]:
        line = helper.command(["/usr/bin/git", "ls-tree", "-z", rev, "--", name], ROOT, env).decode()
        meta, path = line.removesuffix("\0").split("\t")
        mode, kind, blob = meta.split(" ")
        require(kind == "blob" and path == name, "capability-git-role")
        return mode, blob
    def git_body(rev: str, name: str) -> bytes:
        return helper.command(["/usr/bin/git", "show", rev + ":" + name], ROOT, env)
    require(len(accepted["pins"]) == 23, "capability-current-accepted-pin-count")
    for row in accepted["pins"]:
        raw = git_body(revision, row["path"])
        require(tree_pin(revision, row["path"]) == (row["mode"], row["blob"])
                and len(raw) == row["bytes"] and helper.hbytes(raw) == row["sha256"], "capability-current-accepted-pin")
    previous = current_admission["prior301ActualMeasured"]
    require(len(previous["packageProcedurePins"]) == 83 and len(previous["headlessProcedurePins"]) == 8
            and len(set(previous["packageProcedurePins"]) | set(previous["headlessProcedurePins"])) == 84,
            "capability-prior-procedure-pin-count")
    for name, digest in previous["packageProcedurePins"].items():
        require(helper.hbytes(git_body(revision, name)) == digest, "capability-prior-package-pin")
    for name, row in previous["headlessProcedurePins"].items():
        raw = git_body(revision, name)
        require(len(raw) == row["sizeBytes"] and helper.hbytes(raw) == row["sha256"], "capability-prior-headless-pin")
    stage_a_pins = current_admission["prior317StageA"]["historicalPins"]
    require(len(stage_a_pins) == 13, "capability-stage-a-restack-count")
    stage_a_comment_review = None
    for row in stage_a_pins:
        name = row["path"]
        current = git_body(source["sourceRevision"], name)
        current_mode, current_blob = tree_pin(source["sourceRevision"], name)
        require(current_mode == row["mode"] and (ROOT / name).read_bytes() == current,
                "capability-stage-a-restack-working-body")
        if name == "packages/sdk/src/session.ts":
            # The exact restored Stage A source comment matched the existing
            # conservative scanner's reserved word. Preserve the scanner and
            # the historical measured source; permit only this reviewed comment.
            require(row["blob"] == "74c39c8ebc5afa51bf5fadf7263f57739ac22f00"
                    and current_blob == "2f45cccfc51258364b6328e7f00181a0aecd4de5", "capability-stage-a-comment-git-pin")
            historical = helper.command(["/usr/bin/git", "cat-file", "blob", row["blob"]], ROOT, env)
            original_comment = b"// regain uncertain ownership from subsequently restored lexical data."
            current_comment = b"// regain uncertain ownership using subsequently restored lexical data."
            require(historical.count(original_comment) == 1
                    and current == historical.replace(original_comment, current_comment, 1)
                    and helper.hbytes(historical) == "6c4c1e86b8910d1f7a472a9078ce27659ac27f237dd7df6d0dfcbe7b4441176a"
                    and helper.hbytes(current) == "0db53d0af2a77c2622f4644b10175ef2f8ab184fc51c5a8b8927483971fe93ef", "capability-stage-a-comment-only")
            stage_a_comment_review = {"path": name, "mode": current_mode,
                "priorBlob": row["blob"], "priorBytes": len(historical), "priorSha256": helper.hbytes(historical),
                "currentBlob": current_blob, "currentBytes": len(current), "currentSha256": helper.hbytes(current),
                "scope": "Exact single comment wording replacement, no executable semantics or scanner change. Historical actual runtime remains attributed only to earlier source."}
        else:
            require(current_blob == row["blob"], "capability-stage-a-restack")
    require(stage_a_comment_review is not None, "capability-stage-a-comment-review")
    cap_expected = capability_bank["packageExpected"]
    require(cap_expected["roles"] == sorted(EXPECTED_ENTRIES.values())
            and cap_expected["regularRoleCount"] == 14 and cap_expected["valueCount"] == 35
            and cap_expected["typeCount"] == 146, "capability-exact-current-roles")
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

    # Seed one local tar-only lock, then install a separate fresh consumer
    # with its exact frozen lock and a separate empty cache (no workspace
    # aliases, dependency downloads, installer scripts or registry package).
    archive_pin = {"sizeBytes": archive.stat().st_size, "sha256": helper.hfile(archive)}
    tar_integrity = "sha512-" + base64.b64encode(hashlib.sha512(archive.read_bytes()).digest()).decode()
    consumer_json = (json.dumps({"name": "solace-sdk-local-consumer", "private": True,
        "type": "module", "dependencies": {"solace-sdk": "file:../pack/solace-sdk-0.0.0.tgz"}}, indent=2) + "\n").encode()
    consumer_installs = {}
    expected_lock = None
    for mode in ("seed", "frozen"):
        consumer = out / ("consumer-" + mode)
        consumer.mkdir()
        (consumer / "package.json").write_bytes(consumer_json)
        if expected_lock is not None:
            (consumer / "bun.lock").write_bytes(expected_lock)
        consumer_cache = out / ("cache-" + mode)
        consumer_cache.mkdir()
        consumer_env = {**env, "BUN_INSTALL_CACHE_DIR": str(consumer_cache)}
        args = ["install", "--offline", "--ignore-scripts", "--save-text-lockfile"]
        if mode == "frozen":
            args.append("--frozen-lockfile")
        run(mode + "-consumer-install", bun, args, consumer, child_env=consumer_env)
        lock = (consumer / "bun.lock").read_bytes()
        require(0 < len(lock) <= 8192 and (consumer / "package.json").read_bytes() == consumer_json
                and b"file:../pack/solace-sdk-0.0.0.tgz" in lock
                and tar_integrity.encode() in lock and b"workspace:" not in lock and b"https://" not in lock
                and b"http://" not in lock, "consumer-local-lock-scope")
        if expected_lock is None:
            expected_lock = lock
        else:
            require(lock == expected_lock, "frozen-consumer-lock-drift")
        modules = consumer / "node_modules"
        require(modules.is_dir() and not modules.is_symlink()
                and {p.name for p in modules.iterdir()} == {"solace-sdk"}, "consumer-dependency-inventory")
        installed = modules / "solace-sdk"
        require(installed.is_dir() and not installed.is_symlink(), "consumer-not-local-installed-package")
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
        consumer_installs[mode] = {"lock": {"sizeBytes": len(lock), "sha256": helper.hbytes(lock)},
                                   "artifactsMatch": True, "installerMetadata": installer_metadata}
    require(expected_lock is not None and consumer.name == "consumer-frozen"
            and helper.hfile(archive) == archive_pin["sha256"], "consumer-archive-identity")

    consumer_test = """import { strict as assert } from "node:assert";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import * as sdk from "solace-sdk";
assert.deepEqual(Object.keys(sdk).sort(), ["BindingCapabilityError", "DocumentIOError", "ExtensionLifecycleError", "ExtensionOptionsError", "PortableImportRefusal", "SDK_COMPACT_DELIVERY_VERSION", "SDK_DOCUMENT_IO_VERSION", "SDK_EXTENSION_CONTRACT", "SDK_EXTENSION_OPTIONS_VERSION", "SDK_LOCAL_HISTORY_VERSION", "SDK_SELECTION_READ_VERSION", "SDK_SESSION_CONTRACT", "SelectionStateError", "SessionLifecycleError", "attachChanges", "attachHostEffects", "createDocumentIO", "endLocalTypingRun", "invokeRegisteredCommand", "matchNegotiatedFactory", "negotiateBindingCapabilities", "observeSelection", "openConfiguredSession", "openNegotiatedSession", "openRegisteredSession", "openSession", "readBindingCapabilities", "readLocalHistory", "registerExtensions", "replayLocalHistory", "resolveExtensionOptions", "resolveExtensionPlan", "resolveRegisteredRenderer", "submitBatch", "submitCommand"]);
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
// Separate explicit extension registry and recorded authority. The installed
// public entry (not a workspace alias) composes the opt-in stream normally.
assert.equal(sdk.SDK_EXTENSION_CONTRACT,"sdk-extension-v1");
let extOpens=0,extCaptures=0,extProposals=0,extInvokes=0,extReleases=0,extDetaches=0,extNotify;
const extBase=Object.freeze({documentId:"extension-doc",lineageId:"packed-extension-lineage",revision:"0"});
const extNext=Object.freeze({...extBase,revision:"1"});
const extChanges={rootListChanged:false,affectedIds:["P","G"],records:[{kind:"Insert",id:"P",parent:"G",index:0,
  block:{type:"paragraph",headingLevel:0,text:"ink",markRuns:[]}}],selection:{kind:"unrequested"}};
const extDelivery={context:extNext,value:{version:sdk.SDK_COMPACT_DELIVERY_VERSION,baseRevision:"0",changes:extChanges}};
const extFactory={contract:sdk.SDK_SESSION_CONTRACT,profile:"packed-extension-stream-v1",open(req){
  extOpens++;assert.equal(req.documentId,extBase.documentId);
  return {identity:extBase,capture(){extCaptures++;return {context:extBase,value:{rootChildIds:["G"],blocks:[
    {id:"G",type:"group",headingLevel:0,text:"",markRuns:[],properties:[],childIds:[]}]}};},
    invoke(operation){extInvokes++;assert.deepEqual(operation.context,extBase);assert.equal(operation.command.operations[0].id,"P");
      extNotify(extDelivery);return {kind:"changed",context:extNext,baseRevision:"0",changes:extChanges};},
    subscribe(listener){extNotify=listener;return ()=>{extDetaches++;extNotify=undefined;};},release(){extReleases++;}};
}};
const scope={bindingProfile:extFactory.profile,schema:{id:"solace.review-core",version:1,validationProfile:"core-validation-v1",
  segmentationProfile:"uax29-17.0.0-default-egc"},portable:{format:"solace.document",formatVersion:1,encoding:"utf8-json"},
  requiredFeatures:[],optionalFeatures:[]};
const capabilities={scope,blocks:["group","paragraph"],operations:["insert"],codecDirections:[],presentation:[]};
const meta={revision:1,api:{major:1,minimumMinor:0,maximumMinor:0},
  origin:{kind:"custom",maintainer:"synthetic packed recording fixture",sourceSha256:"a".repeat(64)},
  compatibility:scope,renderers:[],codecs:[]};
const first={...meta,id:"fixture.structure",blocks:[{id:"fixture.structure.group",blockType:"group"}],
  commands:[{id:"fixture.structure.insert",operations:["insert"],propose(context,intent){
    assert.deepEqual(context,extBase);assert.equal(intent,"insert");extProposals++;
    return {operations:[{kind:"insert",parent:{kind:"block",id:"G"},index:0,id:"P",block:{type:"paragraph",text:"ink",markRuns:[]}}],
      selection:{kind:"unrequested"},history:{kind:"command"}};
  }}]};
const second={...meta,id:"fixture.text",blocks:[{id:"fixture.text.paragraph",blockType:"paragraph"}],commands:[]};
const duplicate=sdk.registerExtensions(extFactory,capabilities,[first,first]);
const wrongVersion=sdk.registerExtensions(extFactory,capabilities,[{...first,api:{major:2,minimumMinor:0,maximumMinor:0}}]);
assert.deepEqual(duplicate,{kind:"refused",reason:"duplicate-extension-id"});
assert.deepEqual(wrongVersion,{kind:"refused",reason:"incompatible-api-version"});
assert.deepEqual([extOpens,extProposals,extInvokes],[0,0,0]);
const admitted=sdk.registerExtensions(extFactory,capabilities,[first,second]);
assert.equal(admitted.kind,"registered");
assert.deepEqual(admitted.registry.extensions.map(x=>x.id),["fixture.structure","fixture.text"]);
const extSession=await sdk.openRegisteredSession(admitted.registry,{kind:"open",documentId:extBase.documentId,input:null});
const extStream=await sdk.attachChanges(extSession),extEvents=[];
const extUnsubscribe=extStream.subscribe(event=>{extEvents.push(event.kind);});
const outcome=await sdk.invokeRegisteredCommand(admitted.registry,extSession,"fixture.structure.insert",extBase,"insert");
assert.equal(outcome.kind,"changed");assert.equal(extStream.context.revision,"1");
assert.equal(extStream.view.blocks[1].text,"ink");
extNotify(extDelivery);
assert.deepEqual(extEvents,["snapshot","delta"]);
assert.deepEqual(await sdk.invokeRegisteredCommand(admitted.registry,extSession,"fixture.structure.insert",extBase,"insert"),
  {kind:"extension-refused",reason:"wrong-revision"});
extUnsubscribe();await extSession.dispose();await extSession.dispose();
assert.deepEqual([extOpens,extCaptures,extProposals,extInvokes,extReleases,extDetaches],[1,1,1,1,1,1]);
let privateSubpathRefused=false;
try { await import("solace-sdk/extensions"); } catch {privateSubpathRefused=true;}
assert.equal(privateSubpathRefused,true);
const extension={contract:sdk.SDK_EXTENSION_CONTRACT,order:admitted.registry.extensions.map(x=>x.id),
  refusals:[duplicate.reason,wrongVersion.reason],opens:extOpens,captures:extCaptures,proposals:extProposals,
  invokes:extInvokes,releases:extReleases,detaches:extDetaches,events:extEvents,privateSubpathRefused};
console.log(JSON.stringify({contract:sdk.SDK_SESSION_CONTRACT,domFree:true,
  resolved:"node_modules/solace-sdk/dist/index.js",runtime:process.versions.bun?"bun":"node",
  disposed:session.state,releaseCount:released,detachCount:detached,authorityCalls,captureCalls,events,extension}));
"""
    (consumer / "consumer.mjs").write_text(consumer_test)
    observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-consumer", executable, ["consumer.mjs"], consumer, child_env=consumer_env))
        require(body == {"contract": "sdk-session-v1", "domFree": True,
                "resolved": "node_modules/solace-sdk/dist/index.js", "runtime": name,
                "disposed": "disposed", "releaseCount": 1, "detachCount": 1, "authorityCalls": 0,
                "captureCalls": 1, "events": ["snapshot", "delta"],
                "extension": {"contract": "sdk-extension-v1", "order": ["fixture.structure", "fixture.text"],
                    "refusals": ["duplicate-extension-id", "incompatible-api-version"], "opens": 1,
                    "captures": 1, "proposals": 1, "invokes": 1, "releases": 1, "detaches": 1,
                    "events": ["snapshot", "delta"], "privateSubpathRefused": True}}, "consumer-observation")
        observed[name] = body

    types = """import { SDK_SESSION_CONTRACT, openSession, type SdkSessionContract,
  submitBatch, submitCommand, attachChanges, type BindingFactory, type EditingSession,
  type ProjectionSnapshot, type CompactDeliveryV1, type ChangeStream, type ChangeNotification,
  type CommandBatch, type BindingCommandReply, type CommandOutcome,
  SDK_EXTENSION_CONTRACT, registerExtensions, openRegisteredSession, invokeRegisteredCommand, resolveRegisteredRenderer,
  type ExtensionBindingCapabilities, type ExtensionManifest, type ExtensionRegistry, type ExtensionCommandOutcome,
  type RendererResolution } from "solace-sdk";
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
const extensionContract: typeof SDK_EXTENSION_CONTRACT = "sdk-extension-v1";
const register = (capabilities: ExtensionBindingCapabilities, manifests: readonly ExtensionManifest[]) =>
  registerExtensions(factory, capabilities, manifests);
const openExtension = (registry: ExtensionRegistry<null,unknown,unknown>) =>
  openRegisteredSession(registry,{kind:"open",documentId:"typed-doc",input:null});
const invokeExtension = (registry: ExtensionRegistry<null,unknown,unknown>, session: Awaited<typeof opened>,
  context: CommandBatch["context"]): Promise<ExtensionCommandOutcome> =>
  invokeRegisteredCommand(registry,session,"fixture.structure.insert",context,null);
const presentation = (registry: ExtensionRegistry<null,unknown,unknown>, owner: object): RendererResolution =>
  resolveRegisteredRenderer(registry,owner,"fixture.structure.present");
"""
    (consumer / "positive.ts").write_text(types)
    (consumer / "negative.ts").write_text(types + 'const invalid: SdkSessionContract = "wrong-contract";\nconst wrongExtension: typeof SDK_EXTENSION_CONTRACT = "sdk-extension-v2";\n')
    (consumer / "private-negative.ts").write_text('import { runSessionOperation, runCheckedSessionOperation, captureProjectedBaseline, registerSessionProjection, readCompactDelivery, registeredSessions } from "solace-sdk";\n')
    strict = {"target": "ESNext", "module": "Preserve", "moduleResolution": "bundler",
              "lib": ["ESNext"], "types": [], "strict": True, "noEmit": True,
              "noUncheckedIndexedAccess": True, "skipLibCheck": False}
    for case in ("positive", "negative", "private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("type-positive", bun, ["check", "--no-script", "-p", "positive.json"], consumer, child_env=consumer_env)
    diagnostic = run("type-negative", bun, ["check", "--no-script", "-p", "negative.json"], consumer,
                     expected=1, child_env=consumer_env).decode()
    require("TS2322" in diagnostic and "wrong-contract" in diagnostic and "sdk-session-v1" in diagnostic
            and "sdk-extension-v2" in diagnostic and "sdk-extension-v1" in diagnostic,
            "type-negative-diagnostic")
    private_diagnostic = run("private-type-negative", bun,
        ["check", "--no-script", "-p", "private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode()
    private_lines = private_diagnostic.splitlines()
    for code, name in (("TS2305", "runSessionOperation"), ("TS2305", "runCheckedSessionOperation"),
                       ("TS2305", "captureProjectedBaseline"), ("TS2305", "registerSessionProjection"),
                       ("TS2724", "readCompactDelivery"), ("TS2724", "registeredSessions")):
        require(sum(f"error {code}:" in line and f"'{name}'" in line for line in private_lines) == 1,
                "private-operation-type-negative-diagnostic")

    # Independent original selector fixture: copy its every admitted byte
    # into the same fresh frozen external consumer, without any source alias.
    selector_fixture = ROOT / "tests/fixtures/sdk/selection-v1"
    admission = json.loads((selector_fixture / "fixture-admission-v1.json").read_bytes())
    selector_files = {
        "consumer-selection.mjs": "consumer-selection.mjs",
        "expected-observation-v1.json": "selector-expected.json",
        "positive.ts": "selector-positive.ts",
        "type-negative.ts": "selector-negative.ts",
        "private-negative.ts": "selector-private-negative.ts",
    }
    require(set(admission["files"]) == set(selector_files)
            and admission["schema"] == "solace.sdk006-private-packed-observation-plan.v1"
            and {file.name for file in selector_fixture.iterdir()}
                == set(selector_files) | {"fixture-admission-v1.json"}, "selector-fixture-inventory")
    for name, target in selector_files.items():
        file = selector_fixture / name
        require(file.is_file() and not file.is_symlink(), "selector-fixture-regular")
        content = file.read_bytes()
        require(admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "selector-fixture-identity")
        (consumer / target).write_bytes(content)
    expected_selector = json.loads((consumer / "selector-expected.json").read_bytes())
    selector_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-selector-consumer", executable,
                              ["consumer-selection.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_selector, "runtime": name}, "selector-consumer-observation")
        selector_observed[name] = body
    for case in ("selector-positive", "selector-negative", "selector-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("selector-type-positive", bun, ["check", "--no-script", "-p", "selector-positive.json"],
        consumer, child_env=consumer_env)
    selector_negative = run("selector-type-negative", bun,
        ["check", "--no-script", "-p", "selector-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    require(sum("error TS2322:" in line and "sdk-selection-read-v2" in line
                and "sdk-selection-read-v1" in line for line in selector_negative) == 2
            and sum("error TS2345:" in line and "history" in line for line in selector_negative) == 1
            and sum("error TS" in line for line in selector_negative) == 3,
            "selector-negative-diagnostic")
    selector_private = run("selector-private-type-negative", bun,
        ["check", "--no-script", "-p", "selector-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for name in ("checkedReply", "checkedRequest", "requestedEndpoint"):
        require(sum("error TS2305:" in line and f"'{name}'" in line
                    for line in selector_private) == 1, "selector-private-negative-diagnostic")
    require(sum("error TS" in line for line in selector_private) == 3,
            "selector-private-negative-count")

    # Separate original host effects recording; exact independent expected
    # observations, no actual host I/O or engine initialization.
    effects_fixture = ROOT / "tests/fixtures/sdk/effects-v1"
    effects_admission = json.loads((effects_fixture / "fixture-admission-v1.json").read_bytes())
    effects_files = {
        "consumer-effects.mjs": "consumer-effects.mjs",
        "expected-observation-v1.json": "effects-expected.json",
        "positive.ts": "effects-positive.ts",
        "type-negative.ts": "effects-negative.ts",
        "private-negative.ts": "effects-private-negative.ts",
    }
    effects_originals = set(effects_files) | {"recording-effects-v1.json"}
    require(set(effects_admission["files"]) == effects_originals
            and effects_admission["schema"] == "solace.sdk008-private-packed-observation-plan.v1"
            and {file.name for file in effects_fixture.iterdir()}
                == effects_originals | {"fixture-admission-v1.json"}, "effects-fixture-inventory")
    for name in sorted(effects_originals):
        file = effects_fixture / name
        require(file.is_file() and not file.is_symlink(), "effects-fixture-regular")
        content = file.read_bytes()
        require(effects_admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "effects-fixture-identity")
        if name in effects_files:
            (consumer / effects_files[name]).write_bytes(content)
    expected_effects = json.loads((consumer / "effects-expected.json").read_bytes())
    effects_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-effects-consumer", executable,
                              ["consumer-effects.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_effects, "runtime": name}, "effects-consumer-observation")
        effects_observed[name] = body
    for case in ("effects-positive", "effects-negative", "effects-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("effects-type-positive", bun, ["check", "--no-script", "-p", "effects-positive.json"],
        consumer, child_env=consumer_env)
    effects_negative = run("effects-type-negative", bun,
        ["check", "--no-script", "-p", "effects-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for code, term in (("TS2339", "projection"), ("TS2540", "cancelled"), ("TS2322", "renderer")):
        require(sum(f"error {code}:" in line and term in line for line in effects_negative) == 1,
                "effects-type-negative-diagnostic")
    require(sum("error TS" in line for line in effects_negative) == 3, "effects-type-negative-count")
    effects_private = run("effects-private-type-negative", bun,
        ["check", "--no-script", "-p", "effects-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for name in ("Lane", "Notice", "Offer"):
        require(sum("error TS2305:" in line and f"'{name}'" in line for line in effects_private) == 1,
                "effects-private-negative-diagnostic")
    require(sum("error TS" in line for line in effects_private) == 3,
            "effects-private-negative-count")

    # Original finite document exchange recording: the actual local tar
    # consumer proves the public boundary, not a real codec or browser binding.
    io_fixture = ROOT / "tests/fixtures/sdk/document-io-entry-v1"
    io_admission = json.loads((io_fixture / "fixture-admission-v1.json").read_bytes())
    io_files = {
        "consumer-io.mjs": "consumer-io.mjs",
        "expected-observation-v1.json": "io-expected.json",
        "positive.ts": "io-positive.ts",
        "type-negative.ts": "io-negative.ts",
        "private-negative.ts": "io-private-negative.ts",
    }
    require(set(io_admission["files"]) == set(io_files)
            and io_admission["schema"] == "solace.sdk007-private-packed-observation-plan.v1"
            and {file.name for file in io_fixture.iterdir()} == set(io_files) | {"fixture-admission-v1.json"},
            "io-fixture-inventory")
    for name, dest in io_files.items():
        file = io_fixture / name
        require(file.is_file() and not file.is_symlink(), "io-fixture-regular")
        content = file.read_bytes()
        require(io_admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "io-fixture-identity")
        (consumer / dest).write_bytes(content)
    expected_io = json.loads((consumer / "io-expected.json").read_bytes())
    io_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-io-consumer", executable,
                              ["consumer-io.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_io, "runtime": name}, "io-consumer-observation")
        io_observed[name] = body
    for case in ("io-positive", "io-negative", "io-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("io-type-positive", bun, ["check", "--no-script", "-p", "io-positive.json"],
        consumer, child_env=consumer_env)
    io_negative = run("io-type-negative", bun,
        ["check", "--no-script", "-p", "io-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for code, term in (("TS2322", "sdk-document-io-v2"), ("TS2322", "Type '2'"), ("TS2741", "PendingPortableImport")):
        require(sum(f"error {code}:" in line and term in line for line in io_negative) == 1,
                "io-type-negative-diagnostic")
    require(sum("error TS" in line for line in io_negative) == 3, "io-type-negative-count")
    io_private = run("io-private-type-negative", bun,
        ["check", "--no-script", "-p", "io-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    io_private_codes = {}
    for name in ("Row", "Staged", "Refused", "sessionHasFactory", "changeStreamHasFactory"):
        matches = ["TS2305" for line in io_private
                   if "error TS2305:" in line and f"'{name}'" in line]
        require(len(matches) == 1, "io-private-negative-diagnostic")
        io_private_codes[name] = matches[0]
    require(sum("error TS" in line for line in io_private) == 5, "io-private-negative-count")

    # Independent original local history recording. The public installed
    # boundary must retain explicit snapshot-required recovery; no engine or
    # ABI initialization is performed by these separate Node/Bun consumers.
    history_fixture = ROOT / "tests/fixtures/sdk/local-history-entry-v1"
    history_admission = json.loads((history_fixture / "fixture-admission-v1.json").read_bytes())
    history_files = {
        "consumer-history.mjs": "consumer-history.mjs",
        "independent-expectation-v1.json": "history-independent.json",
        "positive.ts": "history-positive.ts",
        "type-negative.ts": "history-negative.ts",
        "private-negative.ts": "history-private-negative.ts",
    }
    require(set(history_admission["files"]) == set(history_files)
            and history_admission["schema"] == "solace.sdk011-private-packed-observation-plan.v1"
            and {file.name for file in history_fixture.iterdir()}
                == set(history_files) | {"fixture-admission-v1.json"}, "history-fixture-inventory")
    for name, dest in history_files.items():
        file = history_fixture / name
        require(file.is_file() and not file.is_symlink(), "history-fixture-regular")
        content = file.read_bytes()
        require(history_admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "history-fixture-identity")
        (consumer / dest).write_bytes(content)
    expected_history = json.loads((consumer / "history-independent.json").read_bytes())["expectedObservation"]
    history_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-history-consumer", executable,
                              ["consumer-history.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_history, "runtime": name}, "history-consumer-observation")
        history_observed[name] = body
    for case in ("history-positive", "history-negative", "history-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("history-type-positive", bun, ["check", "--no-script", "-p", "history-positive.json"],
        consumer, child_env=consumer_env)
    history_negative = run("history-type-negative", bun,
        ["check", "--no-script", "-p", "history-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for term in ("sdk-local-history-v2", "inverse", '"undo"'):
        require(sum("error TS2322:" in line and term in line for line in history_negative) == 1,
                "history-type-negative-diagnostic")
    require(sum("error TS" in line for line in history_negative) == 3, "history-type-negative-count")
    history_private = run("history-private-type-negative", bun,
        ["check", "--no-script", "-p", "history-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    history_private_codes = {}
    for name in ("runCheckedHistoryOperation", "readHistorySelection", "readHistoryDiagnostic"):
        matches = ["TS2305" for line in history_private
                   if "error TS2305:" in line and f"'{name}'" in line]
        require(len(matches) == 1, "history-private-negative-diagnostic")
        history_private_codes[name] = matches[0]
    require(sum("error TS" in line for line in history_private) == 3, "history-private-negative-count")

    # Independent installed finite graph fixture. Genuine root resolver and
    # registration/session APIs are exercised against a recording authority.
    # No engine, module installer, or generic version solver is supplied.
    # Copy the new fixture bytes once into the verified fresh frozen external
    # consumer before the two existing consumers read their additive supplements.
    for name, raw in capability_data.items():
        require(not (consumer / name).exists(), "capability-consumer-collision")
        (consumer / name).write_bytes(raw)
    resolver_fixture = ROOT / "tests/fixtures/sdk/extension-resolution-entry-v1"
    resolver_admission = json.loads((resolver_fixture / "fixture-admission-v1.json").read_bytes())
    resolver_files = {
        "consumer-resolution.mjs": "consumer-resolution.mjs",
        "current-root-surface-options-v1.json": "resolver-current-root-surface.json",
        "current-root-surface-capabilities-v1.json": "resolver-capability-root-surface.json",
        "independent-expectation-v1.json": "resolver-independent.json",
        "positive.ts": "resolver-positive.ts",
        "type-negative.ts": "resolver-negative.ts",
        "private-negative.ts": "resolver-private-negative.ts",
    }
    require(set(resolver_admission["files"]) == set(resolver_files)
            and resolver_admission["schema"] == "solace.sdk013-private-packed-observation-plan.v1"
            and {file.name for file in resolver_fixture.iterdir()} == set(resolver_files) | {"fixture-admission-v1.json"},
            "resolver-fixture-inventory")
    for name, dest in resolver_files.items():
        file = resolver_fixture / name
        require(file.is_file() and not file.is_symlink(), "resolver-fixture-regular")
        content = file.read_bytes()
        require(resolver_admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "resolver-fixture-identity")
        (consumer / dest).write_bytes(content)
    # Preserve the entire independently authored resolver semantic bank.
    # Current scope adds exactly the four named values, sixteen named types,
    # and one declaration; only the old entry's absolute totals change.
    resolver_raw = (consumer / "resolver-independent.json").read_bytes()
    expected_resolver = json.loads(resolver_raw)["expectedObservation"]
    resolver_surface = json.loads((consumer / "resolver-current-root-surface.json").read_bytes())
    require(len(resolver_raw) == 37680 and helper.hbytes(resolver_raw) ==
            "cac2ff3d3e5fb508aaef9f268b01b3a81429214776fef6d4ecd31996e56992eb"
            and resolver_surface["schema"] == "solace.sdk013-current-additive-options-root-surface.v1"
            and resolver_surface["originalIndependentBank"] == {"bytes": len(resolver_raw), "sha256": helper.hbytes(resolver_raw)}
            and resolver_surface["historicalEntry"] == expected_resolver["entry"]
            and resolver_surface["currentEntry"] == {**expected_resolver["entry"],
                "exactPublicRuntimeValues": 30, "exactPublicTypes": 132, "packageRoles": 13}
            and resolver_surface["addedValues"] == ['SDK_EXTENSION_OPTIONS_VERSION', 'ExtensionOptionsError', 'resolveExtensionOptions', 'openConfiguredSession']
            and resolver_surface["addedTypes"] == ['ExtensionOptionValue', 'ExtensionOptionEffect', 'ExtensionOptionRuntime', 'ExtensionOptionDefinition', 'ExtensionOptionDescriptor', 'ExtensionOptionOverride', 'ResolvedExtensionOption', 'ResolvedExtensionOptions', 'ExtensionOptionsSnapshot', 'ExtensionOptionsReason', 'ExtensionOptionsRefusal', 'ExtensionOptionsUpdate', 'ConfiguredExtensionPlan', 'ExtensionOptionsPlanResult', 'ExtensionOptionsConfiguration', 'ConfiguredExtensionSession']
            and resolver_surface["addedDeclaration"] == "dist/extension-options.d.ts",
            "resolver-current-root-surface")
    resolver_previous_raw = (consumer / "resolver-current-root-surface.json").read_bytes()
    require(len(resolver_previous_raw) == 1652 and helper.hbytes(resolver_previous_raw) ==
            "9b58ec046d2c4d49f3783e3063d5bbc4b675122f292252c55801979670362a55",
            "resolver-prior-options-surface-pin")
    resolver_capability = json.loads((consumer / "resolver-capability-root-surface.json").read_bytes())
    require(resolver_capability["schema"] == "solace.sdk013-current-additive-capabilities-root-surface.v1"
            and resolver_capability["originalIndependentBank"] == resolver_surface["originalIndependentBank"]
            and resolver_capability["priorOptionsSurface"] == {"bytes": len(resolver_previous_raw), "sha256": helper.hbytes(resolver_previous_raw)}
            and resolver_capability["currentCapabilityBank"] == {"bytes": len(capability_raw), "sha256": helper.hbytes(capability_raw)}
            and resolver_capability["priorEntry"] == resolver_surface["currentEntry"]
            and resolver_capability["currentEntry"] == {**resolver_surface["currentEntry"],
                "exactPublicRuntimeValues": 35, "exactPublicTypes": 146, "packageRoles": 14}
            and resolver_capability["addedValues"] == cap_expected["addedValueNames"]
            and resolver_capability["addedTypes"] == cap_expected["addedTypeNames"]
            and resolver_capability["addedDeclaration"] == "dist/binding-capabilities.d.ts",
            "resolver-current-capability-surface")
    expected_resolver = {**expected_resolver, "entry": resolver_capability["currentEntry"]}
    resolver_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-resolver-consumer", executable,
                              ["consumer-resolution.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_resolver, "runtime": name}, "resolver-consumer-observation")
        resolver_observed[name] = body
    for case in ("resolver-positive", "resolver-negative", "resolver-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("resolver-type-positive", bun, ["check", "--no-script", "-p", "resolver-positive.json"],
        consumer, child_env=consumer_env)
    resolver_negative = run("resolver-type-negative", bun,
        ["check", "--no-script", "-p", "resolver-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    for code, term in (("TS2322", "peer"), ("TS2339", "registry"), ("TS2339", "plan"), ("TS2540", "order")):
        require(sum(f"error {code}:" in line and term in line for line in resolver_negative) == 1,
                "resolver-type-negative-diagnostic")
    require(sum("error TS" in line for line in resolver_negative) == 4, "resolver-type-negative-count")
    resolver_private = run("resolver-private-type-negative", bun,
        ["check", "--no-script", "-p", "resolver-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    resolver_private_codes = {}
    for name in ("resolveCycles", "InvalidGraph", "positiveRevision"):
        matches = ["TS2305" for line in resolver_private
                   if "error TS2305:" in line and f"'{name}'" in line]
        require(len(matches) == 1, "resolver-private-negative-diagnostic")
        resolver_private_codes[name] = matches[0]
    require(sum("error TS" in line for line in resolver_private) == 3, "resolver-private-negative-count")


    # Independently pinned installed option fixture: genuine plans/session
    # owners, finite local metadata update, and fail-closed mixed refusals.
    # The recording has no engine or renderer implementation.
    options_fixture = ROOT / "tests/fixtures/sdk/extension-options-entry-v1"
    options_admission = json.loads((options_fixture / "fixture-admission-v1.json").read_bytes())
    options_files = {
        "consumer-options.mjs": "consumer-options.mjs",
        "current-root-surface-capabilities-v1.json": "options-capability-root-surface.json",
        "independent-expectation-v1.json": "options-independent.json",
        "positive.ts": "options-positive.ts",
        "type-negative.ts": "options-negative.ts",
        "private-negative.ts": "options-private-negative.ts",
    }
    require(set(options_admission["files"]) == set(options_files)
            and options_admission["schema"] == "solace.sdk014-private-packed-observation-plan.v1"
            and {file.name for file in options_fixture.iterdir()} == set(options_files) | {"fixture-admission-v1.json"},
            "options-fixture-inventory")
    for name, dest in options_files.items():
        file = options_fixture / name
        require(file.is_file() and not file.is_symlink(), "options-fixture-regular")
        content = file.read_bytes()
        require(options_admission["files"][name] == {"bytes": len(content), "sha256": helper.hbytes(content)},
                "options-fixture-identity")
        (consumer / dest).write_bytes(content)
    options_raw = (consumer / "options-independent.json").read_bytes()
    require(len(options_raw) == 29122 and helper.hbytes(options_raw) ==
            "937dd1aef5bfc2358f41a72f13857d339459552351504c91a35641ebdce52a09",
            "options-independent-bank")
    options_bank = json.loads(options_raw)
    options_package = options_bank["packageExpected"]
    expected_options = {**options_bank["expectedObservation"], "entry": {
        **{name: options_package[name] for name in ("regularRoleCount", "installedRegularRoleCount", "roles",
            "valueCount", "typeCount", "addedValueNames", "addedTypeNames", "privateSubpath")},
        "privateSubpathUnavailable": options_package["expectedPrivateSubpathUnavailable"],
        "forbiddenRootPrivateNamesAbsent": options_package["forbiddenRootPrivateNames"],
    }}
    options_capability = json.loads((consumer / "options-capability-root-surface.json").read_bytes())
    require(options_capability["schema"] == "solace.sdk014-current-additive-capabilities-root-surface.v1"
            and options_capability["originalIndependentBank"] == {"bytes": len(options_raw), "sha256": helper.hbytes(options_raw)}
            and options_capability["currentCapabilityBank"] == {"bytes": len(capability_raw), "sha256": helper.hbytes(capability_raw)}
            and options_capability["priorPackageExpected"] == options_package
            and options_capability["priorEntry"] == expected_options["entry"]
            and options_capability["currentEntry"] == {**expected_options["entry"],
                "regularRoleCount": 14, "installedRegularRoleCount": 14,
                "roles": sorted([*options_package["roles"], "dist/binding-capabilities.d.ts"]),
                "valueCount": 35, "typeCount": 146}
            and options_capability["addedValues"] == cap_expected["addedValueNames"]
            and options_capability["addedTypes"] == cap_expected["addedTypeNames"]
            and options_capability["addedDeclaration"] == "dist/binding-capabilities.d.ts",
            "options-current-capability-surface")
    expected_options = {**expected_options, "entry": options_capability["currentEntry"]}
    options_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-options-consumer", executable,
                              ["consumer-options.mjs"], consumer, child_env=consumer_env))
        require(body == {**expected_options, "runtime": name}, "options-consumer-observation")
        options_observed[name] = body
    for case in ("options-positive", "options-negative", "options-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("options-type-positive", bun, ["check", "--no-script", "-p", "options-positive.json"],
        consumer, child_env=consumer_env)
    options_negative = run("options-type-negative", bun,
        ["check", "--no-script", "-p", "options-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    require(sum("error TS2322:" in line for line in options_negative) == 5,
            "options-type-negative-value-count")
    for code, term in (("TS2540", "options"), ("TS2339", "plan")):
        require(sum(f"error {code}:" in line and term in line for line in options_negative) == 1,
                "options-type-negative-diagnostic")
    require(sum("error TS" in line for line in options_negative) == 7, "options-type-negative-count")
    options_private = run("options-private-type-negative", bun,
        ["check", "--no-script", "-p", "options-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    options_private_codes = {}
    for name in ("captureDefinitions", "captureOverrides", "owners", "OptionBase", "PlanOwner"):
        matches = ["TS2305" for line in options_private
                   if "error TS2305:" in line and f"'{name}'" in line]
        require(len(matches) == 1, "options-private-negative-diagnostic")
        options_private_codes[name] = matches[0]
    require(sum("error TS" in line for line in options_private) == 5, "options-private-negative-count")

    capability_observed = {}
    for name, executable in [("node", node), ("bun", bun)]:
        body = json.loads(run(f"{name}-capability-consumer", executable,
                              ["consumer-capabilities.mjs"], consumer, child_env=consumer_env))
        require(body == {**capability_bank["expectedObservation"], "runtime": name},
                "capability-consumer-observation")
        capability_observed[name] = body
    for case in ("capability-positive", "capability-negative", "capability-private-negative"):
        helper.write(consumer / f"{case}.json", {"compilerOptions": strict, "include": [f"{case}.ts"]})
    run("capability-type-positive", bun, ["check", "--no-script", "-p", "capability-positive.json"],
        consumer, child_env=consumer_env)
    capability_negative = run("capability-type-negative", bun,
        ["check", "--no-script", "-p", "capability-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    require(sum("error TS2322:" in line for line in capability_negative) == 4,
            "capability-type-negative-value-count")
    for code, term in (("TS2540", "declaredOnly"), ("TS2339", "plan")):
        require(sum(f"error {code}:" in line and term in line for line in capability_negative) == 1,
                "capability-type-negative-diagnostic")
    require(sum("error TS" in line for line in capability_negative) == 6, "capability-type-negative-count")
    capability_private = run("capability-private-type-negative", bun,
        ["check", "--no-script", "-p", "capability-private-negative.json"], consumer,
        expected=1, child_env=consumer_env).decode().splitlines()
    capability_private_codes = {}
    for name in ("matchedFactoryOpen", "genuinePlan", "currentNegotiatedScope", "owners", "Runtime"):
        # These two exact compiler diagnostics both mean the named export is absent.
        # Record which actual code the pinned compiler emitted for each name.
        matches = [code for line in capability_private for code in ("TS2305", "TS2724")
                   if f"error {code}:" in line and f"'{name}'" in line]
        require(len(matches) == 1, "capability-private-negative-diagnostic")
        capability_private_codes[name] = matches[0]
    require(sum("error TS" in line for line in capability_private) == 5, "capability-private-negative-count")

    # The SDK has no presentation dependency; no registry publication is attempted. The same actual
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

    require((consumer / "bun.lock").read_bytes() == expected_lock and helper.hfile(archive) == archive_pin["sha256"],
            "consumer-or-archive-lock-drift")
    require(helper.clean_state(ROOT, env) == source, "source-or-lock-modified")
    procedure = [str(Path(__file__).relative_to(ROOT)), str(helper_path.relative_to(ROOT)),
                 "packages/sdk/scripts/check-headless.ts", "packages/sdk/test/headless.test.ts",
                 "packages/sdk/scripts/check-built-entry.ts", "packages/sdk/test/built-entry.test.ts",
                 "packages/sdk/test/headless-import-probe.test.ts", "packages/sdk/test/headless-entry/probe-import.mjs",
                 "packages/sdk/test/headless-entry/run_headless_entry.py", "packages/sdk/test/headless-entry/test_runner.py",
                 "packages/sdk/src/index.ts", "packages/sdk/src/session.ts", "packages/sdk/test/session.test.ts",
                 "packages/sdk/src/commands.ts", "packages/sdk/test/commands.test.ts",
                 "packages/sdk/src/changes.ts", "packages/sdk/test/changes.test.ts", "packages/sdk/test/stream-trace.test.ts",
                 "packages/sdk/src/extensions.ts", "packages/sdk/test/extensions.test.ts", "packages/sdk/test/extension-stream.test.ts",
                 "tests/fixtures/sdk/changes-v1/recording-stream-v1.json",
                 "scripts/check-bun-workspace.ts", "tests/workspace/bun-bootstrap.test.ts",
                 "packages/sdk/src/selection.ts", "packages/sdk/test/selection.test.ts",
                 *[str((selector_fixture / name).relative_to(ROOT))
                   for name in sorted([*selector_files, "fixture-admission-v1.json"])],
                 "packages/sdk/src/effects.ts", "packages/sdk/test/effects.test.ts",
                 "packages/sdk/test/tsconfig.effects-source.json", "packages/sdk/test/tsconfig.effects.json",
                 *[str((effects_fixture / name).relative_to(ROOT))
                   for name in sorted(effects_originals | {"fixture-admission-v1.json"})],
                 "packages/sdk/src/document-io.ts", "packages/sdk/test/document-io.test.ts",
                 "packages/sdk/test/document-io-owner.test.ts",
                 "tests/fixtures/sdk/document-io-v1/independent-expectation-v1.json",
                 "tests/fixtures/sdk/document-io-v1/nested-after-edit.json",
                 "tests/fixtures/sdk/document-io-v1/owner-scope-expectations-v1.json",
                 *[str((io_fixture / name).relative_to(ROOT))
                   for name in sorted(set(io_files) | {"fixture-admission-v1.json"})],
                 "packages/sdk/src/history.ts", "packages/sdk/test/local-history.test.ts",
                 "tests/fixtures/sdk/local-history-v1/independent-expectation-v1.json",
                 *[str((history_fixture / name).relative_to(ROOT))
                   for name in sorted(set(history_files) | {"fixture-admission-v1.json"})],
                 "packages/sdk/src/extension-resolution.ts", "packages/sdk/test/extension-resolution.test.ts",
                 "tests/fixtures/sdk/extension-resolution-v1/expectations.json",
                 *[str((resolver_fixture / name).relative_to(ROOT))
                   for name in sorted(set(resolver_files) | {"fixture-admission-v1.json"})],
                 "packages/sdk/src/extension-options.ts", "packages/sdk/test/extension-options.test.ts",
                 "tests/fixtures/sdk/extension-options-v1/expectations.json",
                 *[str((options_fixture / name).relative_to(ROOT))
                   for name in sorted(set(options_files) | {"fixture-admission-v1.json"})],
                 "packages/sdk/test/binding-capabilities-entry.test.ts",
                 *[row["path"] for row in stage_a_pins],
                 *[str((capability_fixture / name).relative_to(ROOT))
                   for name in sorted(set(capability_files) | {"fixture-admission-v1.json"})]]
    helper.write(out / "receipt.json", {
        "schema": "solace.sdk-binding-capability-entry-receipt.v1",
        "scope": "Private local frozen tarball, isolated DOM-free Node/Bun ESM public lifecycle, command, change stream, extension, selection, effects, portable exchange, local history and finite extension resolution and scoped local extension options and negotiated capability recording only; no engine/browser or renderer execution",
        "status": "Pass", "source": source, "sourceUnchanged": True,
        "host": {"system": platform.system(), "machine": platform.machine()},
        "tools": {"bun": {"revision": bun_revision, "sha256": helper.hfile(bun)},
                  "node": {"version": node_version, "sha256": helper.hfile(node)}},
        "cache": cache_identity, "steps": steps,
        "archive": {"name": archive.name, **archive_pin, "sha512Integrity": tar_integrity},
        "consumerInstalls": consumer_installs, "frozenConsumerLockUnchanged": True,
        "artifacts": artifacts, "installedArtifactsMatch": True, "installerMetadata": installer_metadata,
        "consumers": observed, "selectorConsumers": selector_observed,
        "selectorFixtureAdmissionSha256": helper.hfile(selector_fixture / "fixture-admission-v1.json"),
        "selectorTypeNegative": "two TS2322 wrong selector contract and one TS2345 invalid history channel",
        "selectorPrivateTypeNegative": "TS2305 checkedReply, checkedRequest, requestedEndpoint",
        "effectsConsumers": effects_observed,
        "ioConsumers": io_observed,
        "ioFixtureAdmissionSha256": helper.hfile(io_fixture / "fixture-admission-v1.json"),
        "ioTypeNegative": "TS2322 wrong authority and target version, TS2741 missing opaque pendingBrand",
        "ioPrivateTypeNegative": io_private_codes,
        "documentIO": "Pass: explicit scoped recording capture/portable exchange only; real codec/browser proof separate",
        "capabilityConsumers": capability_observed,
        "capabilityFixtureAdmissionSha256": helper.hfile(capability_fixture / "fixture-admission-v1.json"),
        "capabilityIndependentBankSha256": helper.hbytes(capability_raw),
        "capabilityCurrentAdmission": {"bytes": len(current_raw), "sha256": helper.hbytes(current_raw),
            "privateOriginalBytes": 23687, "privateOriginalSha256": "58ffcc444f7e3ccf77cbe6b57c62f3d4ec8b16dee45262da2faf45f0a9f6e856",
            "derivative": "Only original bank locator mapped to tracked repository fixture path; all other source-role data unchanged",
            "revision": revision, "tree": accepted["tree"], "acceptedPins": 23, "previousUniqueProcedurePins": 84,
            "exactUnchangedStageAPins": 12, "reviewedStageACommentOnly": stage_a_comment_review},
        "capabilityTypeNegative": "TS2322 four invalid declared type values, TS2540 readonly declaration, TS2339 refused plan",
        "capabilityPrivateTypeNegative": capability_private_codes,
        "bindingCapabilities": "Pass: finite declared preflight and actual recording-only owner structure at open, explicit optional unavailable, observed scope refusal and no guessed release; no runtime engine, transport or provider semantic attestation",
        "optionsCapabilitySurfaceSupplementSha256": helper.hfile(options_fixture / "current-root-surface-capabilities-v1.json"),
        "resolverCapabilitySurfaceSupplementSha256": helper.hfile(resolver_fixture / "current-root-surface-capabilities-v1.json"),
        "optionsConsumers": options_observed,
        "optionsFixtureAdmissionSha256": helper.hfile(options_fixture / "fixture-admission-v1.json"),
        "optionsTypeNegative": "TS2322 five finite type mismatches, TS2540 readonly options, TS2339 refused plan",
        "optionsPrivateTypeNegative": options_private_codes,
        "extensionOptions": "Pass: finite genuine plan, distinct recording session owners, immutable local options and atomic refusals; no semantic schema migration or renderer execution",
        "resolverRootSurfaceSupplementSha256": helper.hfile(resolver_fixture / "current-root-surface-options-v1.json"),
        "resolverConsumers": resolver_observed,
        "resolverFixtureAdmissionSha256": helper.hfile(resolver_fixture / "fixture-admission-v1.json"),
        "resolverTypeNegative": "TS2322 invalid peer kind, TS2339 refused plan and registry, TS2540 readonly plan order",
        "resolverPrivateTypeNegative": resolver_private_codes,
        "extensionResolution": "Pass: finite explicit checked registration planning and recording session preservation, no installation or engine execution",
        "historyConsumers": history_observed,
        "historyFixtureAdmissionSha256": helper.hfile(history_fixture / "fixture-admission-v1.json"),
        "historyTypeNegative": "TS2322 wrong version, invalid replay direction and fabricated ordinary undo operation",
        "historyPrivateTypeNegative": history_private_codes,
        "localHistory": "Pass: installed explicitly supplied recording capability, authoritative result separated from snapshot-required recovery; absent older capability refused; real engine/browser proof separate",
        "effectsFixtureAdmissionSha256": helper.hfile(effects_fixture / "fixture-admission-v1.json"),
        "effectsTypeNegative": "TS2339 no telemetry projection, TS2540 readonly cancellation, TS2322 finite lane",
        "effectsPrivateTypeNegative": "TS2305 Lane, Notice, Offer",
        "effects": "Pass: opt-in latest-only synthetic installed host Promise ordering, advisory cancellation and stale completion suppression; no host service or elapsed-time performance",
        "typeNegative": "TS2322 wrong-contract and sdk-extension-v2 refuse exact public version contracts",
        "privateOperationTypeNegative": "TS2305 (four raw operation/projected capture/register imports), TS2724 (readCompactDelivery and registeredSessions); all six absent",
        "presentationRefusal": {"code": "headless:source-import", "archiveCount": 0, "distPresent": False},
        "procedure": {name: helper.hfile(ROOT / name) for name in procedure},
        "browserRuntime": "Not run", "registryPublication": "Not run",
        "sessionLifecycle": "Pass: scoped recording binding only",
        "realEngineBindingInPackedConsumer": "Not run", "checkedCommandSurface": "Pass",
        "projection": "Pass: scoped recording binding only; real engine binding/browser Not run",
        "extension": "Pass: installed public extension registration and checked recording command only; real ordinary browser proof separate",
        "selection": "Pass: installed read-only injected recording authority, backward multibyte range, anchor deletion and explicit observer disposal only",
    })
    print("SDK packed public lifecycle, recording change stream, extensions, selectors, effects, portable exchange, local history, resolver, scoped extension options, negotiated capability owners and boundary checks: Pass")


if __name__ == "__main__":
    main()
