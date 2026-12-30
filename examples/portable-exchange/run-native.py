"""Run a fresh standalone Rust source consumer with no account or Solace server."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tomllib

from common import (HERE, ROOT, Refusal, admitted_inputs, current_source, fresh_receipt_dir,
                    pin, read_bounded, require, write_receipt)

UNICODE = ("unicode-segmentation", "1.13.3")
WARNING = "This walkthrough supports v1; keep the original file. Unsupported version; no new document opened."


def step(command, label, out, env, project):
    try:
        actual = subprocess.run(command, cwd=project, env=env, capture_output=True, timeout=180)
        stdout, stderr, code = actual.stdout, actual.stderr, actual.returncode
        timed_out = False
    except subprocess.TimeoutExpired as exc:
        stdout, stderr, code = exc.stdout or b"", exc.stderr or b"", None
        timed_out = True
    (out / (label + ".stdout")).write_bytes(stdout)
    (out / (label + ".stderr")).write_bytes(stderr)
    return {"exitCode": code, "timedOut": timed_out, "stdout": pin(stdout), "stderr": pin(stderr)}


def locked_consumer(project, root_lock):
    new = read_bounded(project / "Cargo.lock", 65536)
    rows = tomllib.loads(new.decode())["package"]
    require(len(rows) == 4 and {r["name"] for r in rows} ==
            {"codec011-standalone", "solace-codec", "solace-core", UNICODE[0]}, "consumer-lock-closure")
    external = [r for r in rows if "source" in r]
    expected = next(r for r in root_lock["package"] if (r["name"], r["version"]) == UNICODE)
    require(external == [expected], "consumer-lock-runtime-dependency")
    local = {r["name"]: r for r in rows if "source" not in r}
    require(local["codec011-standalone"]["dependencies"] == ["solace-codec", "solace-core"] and
            local["solace-codec"]["dependencies"] == ["solace-core"] and
            local["solace-core"]["dependencies"] == [UNICODE[0]] and
            all(r["version"] == "0.0.0" for r in local.values()), "consumer-lock-path-closure")
    return new, expected, rows


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for flag in ("rust-bin-dir", "cargo-cache-dir", "receipt-dir"):
        p.add_argument("--" + flag, required=True, type=Path)
    a = p.parse_args()
    out = fresh_receipt_dir(a.receipt_dir, (a.cargo_cache_dir, a.rust_bin_dir))
    receipt = {"schema": "solace.codec011-native-standalone.v1", "actualStatus": "Not run",
               "scope": "Original fixed known-only synthetic standalone local-source Rust consumer; not packaged SDK or release.",
               "steps": []}
    status, result = "Not run", 4
    try:
        require(__debug__, "optimized-python-refused")
        declared, inputs, manifest = admitted_inputs()
        before = current_source(declared["productSource"])
        receipt.update(source=before, fixtureManifest=manifest,
                       inputPins={k: pin(v) for k, v in inputs.items()})
        toolpins = json.loads(read_bounded(ROOT / "scripts/toolchain-pins-v1.json", 65536))
        tool = a.rust_bin_dir.resolve()
        tool_id = {}
        for name in ("cargo", "rustc", "rustdoc"):
            path = tool / name
            data = read_bounded(path, 100 * 1024 * 1024)
            require(pin(data)["sha256"] == toolpins["rust"]["binarySha256"][name], "wrong-pinned-rust-tool")
            tool_id[name] = pin(data)
        receipt["toolBinaries"] = tool_id
        receipt["toolchain"] = toolpins["rust"]["version"]
        project = out / "consumer"
        project.mkdir()
        (project / "src").mkdir()
        shutil.copyfile(HERE / "main.rs", project / "src/main.rs")
        # Untracked, external consumer lock; the only runtime registry package
        # must equal the selected Solace root lock. No workspace membership.
        (project / "Cargo.toml").write_text(
            '[package]\nname = "codec011-standalone"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n'
            '[workspace]\n[dependencies]\nsolace-core = { path = ' +
            json.dumps(str(ROOT / "crates/solace-core")) + ' }\nsolace-codec = { path = ' +
            json.dumps(str(ROOT / "crates/solace-codec")) + ' }\n')
        root_lock = tomllib.loads(read_bounded(ROOT / "Cargo.lock", 65536).decode())
        locked = next(r for r in root_lock["package"] if (r["name"], r["version"]) == UNICODE)
        shared = a.cargo_cache_dir.resolve() / "registry"
        caches = list((shared / "cache").glob("*/unicode-segmentation-1.13.3.crate"))
        require(len(caches) == 1 and pin(read_bounded(caches[0], 1048576))["sha256"] ==
                locked["checksum"], "missing-or-wrong-locked-archive")
        cargo_home = out / "cargo-home"
        (cargo_home / "registry").mkdir(parents=True)
        require((shared / "index").is_dir() and not any(p.is_symlink() for p in (shared / "index").rglob("*")),
                "unavailable-or-unsafe-cache-index")
        shutil.copytree(shared / "index", cargo_home / "registry/index")
        cache = cargo_home / "registry/cache" / caches[0].parent.name
        cache.mkdir(parents=True)
        shutil.copyfile(caches[0], cache / caches[0].name)
        archive_pin = pin(read_bounded(cache / caches[0].name, 1048576))
        receipt["runtimeArchive"] = {"name": UNICODE[0], "version": UNICODE[1], **archive_pin}
        target = out / "target"
        env = {"HOME": str(cargo_home), "CARGO_HOME": str(cargo_home), "CARGO_TARGET_DIR": str(target),
               "CARGO_NET_OFFLINE": "true", "RUSTC": str(tool / "rustc"), "RUSTDOC": str(tool / "rustdoc"),
               "PATH": str(tool) + ":/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TZ": "UTC"}
        receipt["environment"] = "fresh external HOME/CARGO_HOME and target, pinned executables, offline, no inherited overrides"
        lock_step = step([str(tool / "cargo"), "generate-lockfile", "--offline"], "external-lock", out, env, project)
        receipt["steps"].append({"procedure": "cargo generate-lockfile --offline (external project only)", **lock_step})
        require(lock_step["exitCode"] == 0 and not lock_step["timedOut"], "external-lock-resolution-refused")
        consumer_lock, _, packages = locked_consumer(project, root_lock)
        receipt["externalConsumerLock"] = {"identity": pin(consumer_lock), "packages": packages}
        output = out / "export"
        output.mkdir()
        status, result = "Fail", 1
        run = step([str(tool / "cargo"), "run", "--locked", "--offline", "--target",
                    "x86_64-unknown-linux-gnu", "--", str(HERE), str(output)],
                   "native-example", out, env, project)
        receipt["steps"].append({"procedure": "cargo run --locked --offline --target x86_64-unknown-linux-gnu -- <fixtures> <fresh-export>", **run})
        require(run["exitCode"] == 0 and not run["timedOut"], "native-consumer-failed")
        actual = json.loads(read_bounded(out / "native-example.stdout", 16384))
        want = declared["expected"]
        require((actual["initialRevision"], actual["editedRevision"], actual["freshRevision"]) ==
                (want["baseRevision"], want["editedRevision"], want["freshRevision"]) and
                actual["distinctFreshLineage"] is True and actual["actualOrderedInserts"] == 2 and
                actual["caret"] == want["selection"], "native-observation")
        require(actual["priorHistoryPreserved"] is True and actual["sourcePreserved"] is True and
                actual["unsupportedPreserved"] is True and actual["freshUndoGroups"] ==
                actual["freshRedoGroups"] == 0 and actual["warning"] == WARNING and
                actual["unsupported"] == {**want["unsupported"], "newSessionOpened": False},
                "native-preview-and-preservation")
        exports = {name: read_bounded(output / name, 1024) for name in
                   ("edited.solace.json", "reimported.solace.json")}
        require(all(data == inputs["expected"] for data in exports.values()), "canonical-output-mismatch")
        require(actual["editedBytes"] == actual["reimportedBytes"] == len(inputs["expected"]),
                "native-observed-export-extent")
        executable = target / "x86_64-unknown-linux-gnu/debug/codec011-standalone"
        require(executable.is_file(), "missing-actual-native-executable")
        receipt["actualExecutable"] = pin(read_bounded(executable, 128 * 1024 * 1024))
        after = current_source(declared["productSource"])
        require(after == before and admitted_inputs()[1] == inputs and
                read_bounded(project / "Cargo.lock", 65536) == consumer_lock and
                pin(read_bounded(cache / caches[0].name, 1048576)) == archive_pin,
                "source-or-lock-changed")
        receipt.update(actualObservation=actual, actualExports={name: pin(data) for name, data in exports.items()},
                       sourceAndInputsUnchanged=True, externalConsumerLockUnchanged=True, accountOrServerRequired=False)
        status, result = "Pass", 0
    except (Refusal, OSError, ValueError, StopIteration, KeyError, subprocess.CalledProcessError) as err:
        receipt["failureCode"] = str(err) if isinstance(err, Refusal) else "prerequisite-or-observation-unavailable"
    receipt["actualStatus"] = status
    write_receipt(out / "native-receipt.json", receipt)
    if status == "Pass":
        print(json.dumps(receipt["actualObservation"], indent=2))
    else:
        print(status, receipt.get("failureCode", "unavailable"))
    return result


if __name__ == "__main__":
    raise SystemExit(main())
