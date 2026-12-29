#!/usr/bin/env python3
"""Replay the pinned CORE027 native corpus against one actual built test binary.

The predeclared watchdog is a verification bound, not a performance SLO.
A timeout, trap, missing witness or partial run is Fail/incomplete.
"""
import argparse
import csv
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import resource
import signal
import subprocess
import sys
import time


ROOT = Path(__file__).resolve().parent.parent
PROTOCOL = "tests/fixtures/core/core027/protocol-v1.json"
TEST = "crates/solace-core/tests/malformed_input.rs"
CASE_TEST = "deterministic_seed_bank_case"
EXPECTED_HOST = "x86_64-unknown-linux-gnu"
EXPECTED_RUST = "1.101.0"
PER_CASE = 120
TOTAL = 600


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def command(args, **kwargs):
    return subprocess.run(args, cwd=ROOT, check=True, **kwargs)


def protocol_inputs():
    protocol = json.loads((ROOT / PROTOCOL).read_text(encoding="utf-8"))
    watchdog = protocol["watchdog"]
    if watchdog["perAlreadyBuiltCaseSeconds"] != PER_CASE or watchdog["entireFixedCorpusSeconds"] != TOTAL:
        raise ValueError("watchdog identity changed; independently re-review")
    bank = protocol["seedBank"]
    path = ROOT / bank["file"]
    generator = ROOT / bank["generator"]
    if (path.stat().st_size != bank["bytes"] or sha(path) != bank["sha256"]
            or sha(generator) != bank["generatorSha256"]):
        raise ValueError("seed fixture identity mismatch")
    actual = command([sys.executable, str(generator)], stdout=subprocess.PIPE, timeout=5).stdout
    if actual != path.read_bytes():
        raise ValueError("seed generator replay mismatch")
    with path.open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    if len(rows) != bank["rows"] or len(rows) != 75 or len({row["case_id"] for row in rows}) != 75:
        raise ValueError("unexpected fixed corpus membership")
    controls = protocol["extraControls"]
    if controls != {
        "precommitted_retirement_and_unknown_controls": "retirement-and-recovery",
        "operation_count_valid_exact_boundary": "operations-at-bound",
        "supplied_payload_valid_exact_boundary": "payload-at-bound",
    }:
        raise ValueError("extra control inventory changed")
    inherited = protocol["inheritedControls"]
    if protocol["totalIndividualProcesses"] != 81 or len(inherited) != 3:
        raise ValueError("inherited exact-bound regression inventory changed")
    intended = {
        ("tree_validation", "combined_maximum_depth_and_count_are_inclusive_and_canonical"),
        ("tree_validation", "count_and_depth_one_above_maximum_are_refused"),
        ("transactions", "prospective_count_depth_and_document_text_refuse_late_without_partial_publication"),
    }
    if {(item["target"], item["test"]) for item in inherited} != intended:
        raise ValueError("unknown inherited bounded control")
    for item in inherited:
        if item["source"] != f'crates/solace-core/tests/{item["target"]}.rs' or sha(ROOT / item["source"]) != item["sourceSha256"] or item["filteredOut"] != (9 if item["target"] == "tree_validation" else 8):
            raise ValueError("inherited exact-bound test source changed")
    for name, pin in protocol["acceptedSourcePins"].items():
        source = ROOT / name
        if source.stat().st_size != pin["bytes"] or sha(source) != pin["sha256"]:
            raise ValueError("accepted source contract drift")
    return protocol, rows, controls, inherited


def native_environment():
    """Non-identifying hardware/process limits; unavailable is not guessed."""
    def first_field(path, field):
        try:
            for line in Path(path).read_text(encoding="utf-8").splitlines():
                key, sep, value = line.partition(":")
                if sep and key.strip() == field:
                    return value.strip()
        except OSError:
            pass
        return "unavailable"

    def numeric_file(paths):
        for path in paths:
            try:
                value = path.read_text(encoding="ascii").strip()
            except (OSError, UnicodeError):
                continue
            if re.fullmatch(r"(?:max|[0-9]+)(?: [0-9]+)?", value):
                return value
        return "unavailable"

    root = Path("/sys/fs/cgroup")
    current = root
    try:
        for line in Path("/proc/self/cgroup").read_text(encoding="utf-8").splitlines():
            if line.startswith("0::"):
                current = root / line.split("::", 1)[1].lstrip("/")
                break
    except OSError:
        pass

    def rlimit(which):
        try:
            return ["unlimited" if n == resource.RLIM_INFINITY else n for n in resource.getrlimit(which)]
        except (OSError, ValueError):
            return "unavailable"

    return {
        "cpuModel": first_field("/proc/cpuinfo", "model name"),
        "visibleSystemMemory": first_field("/proc/meminfo", "MemTotal"),
        "cgroupMemoryMaxBytes": numeric_file([current / "memory.max", root / "memory" / "memory.limit_in_bytes"]),
        "cgroupCpuQuotaPeriod": numeric_file([current / "cpu.max"]),
        "cgroupV1CpuQuota": numeric_file([root / "cpu" / "cpu.cfs_quota_us"]),
        "cgroupV1CpuPeriod": numeric_file([root / "cpu" / "cpu.cfs_period_us"]),
        "processAddressSpaceRlimit": rlimit(resource.RLIMIT_AS),
        "processCpuSecondsRlimit": rlimit(resource.RLIMIT_CPU),
        "processDataRlimit": rlimit(resource.RLIMIT_DATA),
    }


def build_executable(profile, target):
    # Use Cargo's actual compiler-artifact executable, not guessed target
    # path/glob. Lock/offline applies to build and all replay invocations.
    args = [
        "cargo", "test", "-p", "solace-core", "--test", target,
        "--no-run", "--message-format=json", "--locked", "--offline",
    ]
    if profile == "release":
        args.append("--release")
    result = subprocess.run(args, cwd=ROOT, capture_output=True, text=True)
    if result.returncode:
        raise RuntimeError(f"native test compilation failed (exit {result.returncode})")
    artifacts = []
    for line in result.stdout.splitlines():
        event = json.loads(line)
        if (event.get("reason") == "compiler-artifact"
                and event.get("target", {}).get("name") == target
                and event.get("target", {}).get("kind") == ["test"]
                and event.get("executable")):
            artifacts.append(Path(event["executable"]))
    if len(artifacts) != 1 or not artifacts[0].is_file():
        raise RuntimeError("missing or ambiguous compiled native corpus executable")
    return artifacts[0]


def observed_test(executable, test, selected, timeout, filtered=3):
    if timeout <= 0:
        raise TimeoutError("entire fixed corpus exhausted its watchdog")
    env = os.environ.copy()
    env.pop("SOLACE_CORE027_CASE", None)
    if selected:
        env["SOLACE_CORE027_CASE"] = selected
    started = time.monotonic()
    with subprocess.Popen(
        [str(executable), "--exact", test, "--nocapture", "--test-threads=1"],
        cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, start_new_session=True,
    ) as child:
        try:
            output, _ = child.communicate(timeout=timeout)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(child.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            child.communicate()
            raise TimeoutError(f"native verification watchdog exceeded for {selected or test}") from None
    elapsed = time.monotonic() - started
    if child.returncode != 0 or elapsed > timeout:
        raise RuntimeError(f"native case failed/incomplete: {selected or test}, exit {child.returncode}")
    if "FAILED" in output or not re.search(
        rf"^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out;",
        output, re.MULTILINE,
    ):
        raise RuntimeError(f"missing exact one-test successful observation: {selected or test}")
    return output, elapsed


def run(profile, development=False):
    protocol, rows, controls, inherited = protocol_inputs()
    rust = command(["rustc", "-vV"], stdout=subprocess.PIPE, text=True).stdout
    cargo = command(["cargo", "--version"], stdout=subprocess.PIPE, text=True).stdout.strip()
    if not rust.startswith(f"rustc {EXPECTED_RUST} ") or f"host: {EXPECTED_HOST}\n" not in rust:
        raise RuntimeError("unexpected native Rust target or version")
    if not cargo.startswith(f"cargo {EXPECTED_RUST} "):
        raise RuntimeError("unexpected Cargo version")
    head = command(["git", "rev-parse", "HEAD"], stdout=subprocess.PIPE, text=True).stdout.strip()
    status_before = command(["git", "status", "--porcelain"], stdout=subprocess.PIPE).stdout
    dirty = bool(status_before)
    if dirty and not development:
        raise RuntimeError("formal native receipt requires a clean checkout (development-only flag available)")
    pinned_paths = [
        TEST, PROTOCOL, "scripts/run-native-malformed-corpus.py",
        ".github/workflows/native-malformed-corpus.yml", "Cargo.toml", "Cargo.lock",
        "rust-toolchain.toml", "crates/solace-core/Cargo.toml",
        protocol["seedBank"]["file"], protocol["seedBank"]["generator"],
    ] + [item["source"] for item in inherited] + list(protocol["acceptedSourcePins"])
    before = {name: sha(ROOT / name) for name in sorted(set(pinned_paths))}
    executable = build_executable(profile, "malformed_input")
    inherited_exes = {target: build_executable(profile, target) for target in sorted({item["target"] for item in inherited})}
    identity = {
        "sourceHead": head,
        "pinnedPreBuildSha256": before,
        "workingTreeDirty": dirty,
        "testSourceSha256": sha(ROOT / TEST),
        "runnerSha256": sha(Path(__file__).resolve()),
        "protocolSha256": sha(ROOT / PROTOCOL),
        "seedBankSha256": protocol["seedBank"]["sha256"],
        "generatorSha256": protocol["seedBank"]["generatorSha256"],
        "cargoLockSha256": sha(ROOT / "Cargo.lock"),
        "binarySha256": sha(executable),
        "inheritedBinarySha256": {target: sha(path) for target, path in inherited_exes.items()},
        "inheritedSourceSha256": {item["source"]: item["sourceSha256"] for item in inherited},
        "target": EXPECTED_HOST,
        "rustc": rust.splitlines()[0],
        "rustcVersionVerbose": rust.splitlines(),
        "pythonVersion": platform.python_version(),
        "operatingSystem": platform.system(),
        "kernelRelease": platform.release(),
        "machine": platform.machine(),
        "cargo": cargo,
        "profile": profile,
        "runnerImage": os.environ.get("ImageOS", "local native execution"),
        "runnerImageVersion": os.environ.get("ImageVersion", "not supplied"),
        "logicalCpuCount": os.cpu_count(),
        "nativeEnvironment": native_environment(),
        "watchdogSeconds": {"case": PER_CASE, "corpus": TOTAL},
    }
    results = []
    started = time.monotonic()
    def remaining():
        return min(PER_CASE, TOTAL - (time.monotonic() - started))
    for row in rows:
        case = row["case_id"]
        expected = "\t".join(row[key] for key in ("case_id", "seed_hex", "nonce", "class", "reason", "index", "limit", "maximum"))
        output, elapsed = observed_test(executable, CASE_TEST, case, remaining())
        witnesses = [line.split("CORE027\t", 1)[1] for line in output.splitlines() if "CORE027\t" in line]
        if witnesses != [expected]:
            raise RuntimeError(f"missing or incorrect actual typed corpus witness: {case}")
        results.append({"case": case, "seed": row["seed_hex"], "nonce": int(row["nonce"]), "template": row["template"], "class": row["class"], "reason": row["reason"],
                        "witness": "actual returned diagnostic or verified actual Changed predicate, compared to frozen expectation",
                        "operationIndex": row["index"], "limit": row["limit"],
                        "maximum": row["maximum"], "elapsedSeconds": elapsed, "verdict": "Pass"})
        print(f"{case}: Pass {elapsed:.6f}s", flush=True)
    for test, witness in controls.items():
        output, elapsed = observed_test(executable, test, None, remaining())
        lines = [line.split("CORE027-CONTROL ", 1)[1] for line in output.splitlines() if "CORE027-CONTROL " in line]
        if lines != [witness]:
            raise RuntimeError(f"missing or incorrect actual boundary witness: {test}")
        results.append({"case": witness, "elapsedSeconds": elapsed, "verdict": "Pass"})
        print(f"{witness}: Pass {elapsed:.6f}s", flush=True)
    for item in inherited:
        test = item["test"]
        output, elapsed = observed_test(inherited_exes[item["target"]], test, None, remaining(), item["filteredOut"])
        if not re.search(rf"^test {re.escape(test)} \.\.\. ok$", output, re.MULTILINE):
            raise RuntimeError(f"missing inherited actual success witness: {test}")
        results.append({"case": test, "source": item["source"], "elapsedSeconds": elapsed, "verdict": "Pass"})
        print(f"{test}: Pass {elapsed:.6f}s", flush=True)
    total = time.monotonic() - started
    if total > TOTAL or len(results) != protocol["totalIndividualProcesses"]:
        raise RuntimeError("fixed native corpus incomplete or exceeded total watchdog")
    if (
        command(["git", "rev-parse", "HEAD"], stdout=subprocess.PIPE, text=True).stdout.strip() != head
        or command(["git", "status", "--porcelain"], stdout=subprocess.PIPE).stdout != status_before
        or {name: sha(ROOT / name) for name in before} != before
    ):
        raise RuntimeError("source, input or lock changed during native verification")
    return {
        "identity": identity,
        "observed": results,
        "caseCount": len(results),
        "corpusElapsedSeconds": total,
        "maximumCaseElapsedSeconds": max(row["elapsedSeconds"] for row in results),
        "verdict": "Development observation" if development else "Pass",
        "scope": "Native verification watchdog only; compile excluded, no performance/other-target claim",
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", required=True, choices=["debug", "release"])
    parser.add_argument("--receipt", type=Path)
    parser.add_argument("--development", action="store_true", help="allow uncommitted source only for a labeled development observation")
    args = parser.parse_args()
    try:
        result = run(args.profile, args.development)
    except (OSError, ValueError, RuntimeError, TimeoutError, subprocess.SubprocessError) as error:
        print(f"Native corpus Fail/incomplete: {error}", file=sys.stderr)
        raise SystemExit(1) from None
    receipt = json.dumps(result, sort_keys=True, indent=2) + "\n"
    if args.receipt:
        args.receipt.write_text(receipt, encoding="utf-8")
    print(receipt)


if __name__ == "__main__":
    main()
