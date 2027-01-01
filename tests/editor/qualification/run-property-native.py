"""QA-025 fixed original synthetic native stage A (no browser or package)."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[3]
HERE = ROOT / "tests/editor/qualification"
BASE = "1bdc44b8ee23d401962b9cb2790ea96627b984c9"
BANK_BASE = "f05cff26d74585ec1bc57f9607399b33cc2e315a"
CORPUS_SHA = "3f8513ebfdc3319ad8a697bf5ff321071815717444e8863b456fb0e016f6097e"
OWNED = {
    "packages/test-kit/src/property-trace.ts",
    "packages/test-kit/test/property-trace.test.ts",
    "tests/editor/qualification/property-corpus.json",
    "tests/editor/qualification/property-registry-v1.json",
    "tests/editor/qualification/property-native.rs",
    "tests/editor/qualification/property-native-runner.ts",
    "tests/editor/qualification/run-property-native.py",
}
FIXED = {"Cargo.toml", "Cargo.lock", "bun.lock", "package.json", "scripts/toolchain-pins-v1.json"}
UNICODE = "unicode-segmentation"
TARGET = "x86_64-unknown-linux-gnu"


class Refusal(Exception):
    """Finite local qualification refusal, not a runtime authority response."""


def require(condition, code):
    if not condition:
        raise Refusal(code)


def pin(raw):
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def regular(path, maximum):
    require(path.is_file() and not path.is_symlink() and path.resolve() == path,
            "not-exact-regular-path")
    size = path.stat().st_size
    require(size <= maximum, "input-extent")
    with path.open("rb") as stream:
        raw = stream.read(maximum + 1)
    require(len(raw) == size, "input-changed")
    return raw


def git(*args):
    return subprocess.check_output(["git", "-C", str(ROOT), *args], timeout=30)


def source_state(expected):
    head = git("rev-parse", "HEAD").decode().strip()
    require(head == expected, "wrong-measured-source")
    require(git("status", "--porcelain") == b"", "dirty-measured-source")
    changed = set(git("diff", "--name-only", BASE, head).decode().splitlines())
    require(changed == OWNED, "source-scope-mismatch")
    require(git("merge-base", BASE, head).decode().strip() == BASE, "wrong-accepted-basis")
    bank_raw = regular(HERE / "property-corpus.json", 65_536)
    require(pin(bank_raw)["sha256"] == CORPUS_SHA, "wrong-original-oracle")
    bank = json.loads(bank_raw)
    require(bank["basis"]["revision"] == BANK_BASE and bank["status"] == "Not run", "wrong-oracle-basis")
    for name, want in bank["basis"]["pins"].items():
        require(pin(git("show", f"{BANK_BASE}:{name}")) == want and
                pin(regular(ROOT / name, 4 * 1024 * 1024)) == want,
                "oracle-basis-source-drift")
    accepted_paths = git("ls-files", "crates/solace-core", "crates/solace-codec", "packages/test-kit")
    names = set(accepted_paths.decode().splitlines()) | FIXED | OWNED
    records = {}
    for name in sorted(names):
        raw = regular(ROOT / name, 32 * 1024 * 1024)
        require(raw == git("show", f"{head}:{name}"), "working-git-byte-drift")
        if name not in OWNED:
            require(raw == git("show", f"{BASE}:{name}"), "accepted-source-changed")
        records[name] = pin(raw)
    return {"revision": head, "tree": git("rev-parse", "HEAD^{tree}").decode().strip(),
            "acceptedBasis": BASE, "oracleBasis": BANK_BASE, "pins": records,
            "clean": True, "changedPaths": sorted(changed)}


def step(command, label, out, env, cwd, timeout=180):
    try:
        result = subprocess.run(command, cwd=cwd, env=env, capture_output=True, timeout=timeout)
        stdout, stderr, code, timed_out = result.stdout, result.stderr, result.returncode, False
    except subprocess.TimeoutExpired as error:
        stdout, stderr, code, timed_out = error.stdout or b"", error.stderr or b"", None, True
    for suffix, data in (("stdout", stdout), ("stderr", stderr)):
        with (out / f"{label}.{suffix}").open("xb") as stream:
            stream.write(data)
    return {"label": label, "exit": code, "timedOut": timed_out,
            "stdout": pin(stdout), "stderr": pin(stderr)}


def locked_consumer(path, root_lock):
    raw = regular(path, 65_536)
    rows = tomllib.loads(raw.decode())["package"]
    require(len(rows) == 4 and {r["name"] for r in rows} ==
            {"qa025-native-property", "solace-core", "solace-codec", UNICODE}, "consumer-lock-closure")
    expected = next(r for r in root_lock["package"] if r["name"] == UNICODE and r["version"] == "1.13.3")
    require([r for r in rows if "source" in r] == [expected], "consumer-runtime-lock-drift")
    local = {r["name"]: r for r in rows if "source" not in r}
    require(local["qa025-native-property"]["dependencies"] == ["solace-codec", "solace-core"] and
            local["solace-codec"]["dependencies"] == ["solace-core"] and
            local["solace-core"]["dependencies"] == [UNICODE] and
            all(r["version"] == "0.0.0" for r in local.values()), "consumer-path-closure")
    return raw, rows, expected


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("rust-bin-dir", "cargo-cache-dir", "bun", "bun-cache-dir", "receipt-dir"):
        parser.add_argument("--" + flag, required=True, type=Path)
    parser.add_argument("--expected-source", required=True)
    args = parser.parse_args()
    out = args.receipt_dir.absolute()
    require(out == out.resolve() and not out.is_relative_to(ROOT), "fresh-external-output-required")
    for path in (args.cargo_cache_dir, args.rust_bin_dir, args.bun_cache_dir, args.bun):
        target = path.resolve()
        require(not out.is_relative_to(target) and not target.is_relative_to(out), "output-overlaps-tool-or-cache")
    out.mkdir()
    receipt = {"schema": "qa025-native-stage-a-procedure-v1", "status": "Not run",
               "scope": "Original eight-seed private native replay through actual accepted source APIs. Browser Not run.",
               "steps": []}
    terminal, exit_code = "Not run", 4
    try:
        require(__debug__, "optimized-python-refused")
        before = source_state(args.expected_source)
        receipt["sourceBefore"] = before
        tools = json.loads(regular(ROOT / "scripts/toolchain-pins-v1.json", 65_536))
        rust = args.rust_bin_dir.resolve()
        bun = args.bun.resolve()
        pins = {name: pin(regular(rust / name, 128 * 1024 * 1024)) for name in ("cargo", "rustc", "rustdoc")}
        for name, actual in pins.items():
            require(actual["sha256"] == tools["rust"]["binarySha256"][name], "wrong-rust-binary")
        pins["bun"] = pin(regular(bun, 256 * 1024 * 1024))
        require(pins["bun"]["sha256"] == tools["bun"]["binarySha256"], "wrong-bun-binary")
        receipt["toolPins"] = pins
        receipt["toolVersions"] = {"rust": tools["rust"]["version"], "bun": tools["bun"]["version"]}
        root_lock = tomllib.loads(regular(ROOT / "Cargo.lock", 65_536).decode())
        locked = next(r for r in root_lock["package"] if r["name"] == UNICODE and r["version"] == "1.13.3")
        parent = args.cargo_cache_dir.resolve() / "registry"
        archives = list((parent / "cache").glob("*/unicode-segmentation-1.13.3.crate"))
        require(len(archives) == 1, "exact-runtime-archive-unavailable")
        archive_raw = regular(archives[0], 1_048_576)
        require(pin(archive_raw)["sha256"] == locked["checksum"], "native-archive-digest")
        index = parent / "index"
        require(index.is_dir() and not index.is_symlink() and not any(p.is_symlink() for p in index.rglob("*")),
                "unsafe-or-absent-registry-index")
        cargo_home = out / "cargo-home"
        (cargo_home / "registry").mkdir(parents=True)
        shutil.copytree(index, cargo_home / "registry/index")
        cache = cargo_home / "registry/cache" / archives[0].parent.name
        cache.mkdir(parents=True)
        archive_copy = cache / archives[0].name
        archive_copy.write_bytes(archive_raw)
        receipt["runtimeArchive"] = {"name": UNICODE, "version": "1.13.3", **pin(archive_raw)}

        project = out / "consumer"
        (project / "src").mkdir(parents=True)
        code = regular(HERE / "property-native.rs", 65_536)
        (project / "src/main.rs").write_bytes(code)
        (project / "Cargo.toml").write_text(
            '[package]\nname = "qa025-native-property"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n'
            '[workspace]\n[dependencies]\nsolace-core = { path = ' +
            json.dumps(str(ROOT / "crates/solace-core")) + ' }\nsolace-codec = { path = ' +
            json.dumps(str(ROOT / "crates/solace-codec")) + ' }\n', encoding="utf-8")
        project_source = pin(code)
        target = out / "target"
        env = {"HOME": str(cargo_home), "CARGO_HOME": str(cargo_home), "CARGO_TARGET_DIR": str(target),
               "CARGO_NET_OFFLINE": "true", "RUSTC": str(rust / "rustc"), "RUSTDOC": str(rust / "rustdoc"),
               "PATH": str(rust) + ":/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TZ": "UTC"}
        receipt["environment"] = "fresh external local Cargo project/home/target, exact approved Unicode archive, offline; pinned native and Bun tools"
        resolved = step([str(rust / "cargo"), "generate-lockfile", "--offline"], "external-lock", out,env,project)
        receipt["steps"].append(resolved)
        require(resolved["exit"] == 0 and not resolved["timedOut"], "external-lock-refused")
        external_lock, rows, _ = locked_consumer(project / "Cargo.lock", root_lock)
        receipt["externalLock"] = {"identity": pin(external_lock), "packages": rows}
        terminal,exit_code = "Fail",1
        built = step([str(rust / "cargo"),"build","--locked","--offline","--target",TARGET],
                     "native-build",out,env,project)
        receipt["steps"].append(built)
        require(built["exit"] == 0 and not built["timedOut"], "native-compile-failed")
        binary = target / TARGET / "debug/qa025-native-property"
        receipt["nativeBinary"] = pin(regular(binary,128 * 1024 * 1024))
        require(pin(regular(project / "src/main.rs",65_536)) == project_source, "external-driver-changed")
        home = out / "bun-home"
        home.mkdir()
        runenv = {"HOME":str(home),"PATH":str(bun.parent)+":/usr/bin:/bin","BUN_INSTALL_CACHE_DIR":str(args.bun_cache_dir.resolve()),
                  "LANG":"C.UTF-8","LC_ALL":"C.UTF-8","TZ":"UTC"}
        run = step([str(bun),str(HERE / "property-native-runner.ts"),str(binary),str(out / "native-cases")],
                   "native-runner",out,runenv,ROOT,120)
        receipt["steps"].append(run)
        run_receipt = regular(out / "native-cases/receipt.json",1024 * 1024)
        receipt["actualNativeReceipt"] = pin(run_receipt)
        observed = json.loads(run_receipt)
        receipt["actualNativeStatus"] = observed["status"]
        require(run["exit"] == 0 and not run["timedOut"] and observed["status"] == "Pass",
                "native-property-observation-failed")
        require(len(observed["cases"]) == 8 and observed["shrink"]["result"]["minimalGroups"] == ["append"],
                "native-corpus-or-shrink-missing")
        after = source_state(args.expected_source)
        require(before == after and regular(project / "Cargo.lock",65_536) == external_lock and
                regular(archive_copy,1_048_576) == archive_raw and pin(regular(binary,128 * 1024 * 1024)) == receipt["nativeBinary"],
                "source-lock-or-artifact-drift")
        receipt["sourceAfter"] = after
        terminal,exit_code = "Pass",0
    except (Refusal,OSError,ValueError,StopIteration,KeyError,subprocess.CalledProcessError) as error:
        receipt["failureCode"] = str(error) if isinstance(error,Refusal) else "prerequisite-or-observation-unavailable"
    receipt["status"] = terminal
    with (out / "procedure-receipt.json").open("x",encoding="utf-8") as file:
        json.dump(receipt,file,indent=2,ensure_ascii=False)
        file.write("\n")
    print(terminal,receipt.get("failureCode","native-original-stage-a"))
    return exit_code


if __name__ == "__main__":
    raise SystemExit(main())
