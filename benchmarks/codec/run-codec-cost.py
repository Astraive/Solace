#!/usr/bin/env python3
"""CODEC-010 reset-process native codec measurement; no interactive edit timing."""
import argparse
import hashlib
import itertools
import json
import math
import os
from pathlib import Path
import random
import resource
import runpy
import subprocess
import time

PROFILES = ("plain", "rich")
SIZES = (1000, 10000, 50000)
STAGES = ("encode", "decode")
MODES = ("cold", "warm")
SEED = 20261228
REPETITIONS = 30
TIMEOUT_SECONDS = 45
PINS = "benchmarks/codec/fixture-pins-v1.json"
WITNESS_FIELDS = (
    "profile", "size", "stage", "mode", "fixture_sha256", "output_sha256",
    "portable_bytes", "text_bytes", "mark_runs", "elapsed_ns",
    "rss_before_kib", "rss_after_kib", "hwm_kib", "verdict",
)
NUMERIC_WITNESS = ("size", "portable_bytes", "text_bytes", "mark_runs", "elapsed_ns",
                   "rss_before_kib", "rss_after_kib", "hwm_kib")
METRICS = ("elapsed_ns", "rss_before_kib", "rss_after_kib", "hwm_kib")


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha(path):
    return sha_bytes(Path(path).read_bytes())


def load_pins(root):
    pins = json.loads((root / PINS).read_text())
    if pins["schemaVersion"] != 1 or len(pins["fixtures"]) != 6:
        raise ValueError("unexpected fixture bank")
    for name, digest in pins["sourcePins"].items():
        if sha(root / name) != digest:
            raise ValueError("accepted input source pin mismatch")
    if {(f["profile"], f["size"]) for f in pins["fixtures"]} != set(itertools.product(PROFILES, SIZES)):
        raise ValueError("unexpected fixture cell identity")
    return pins


def fixture_for(pins, profile, size):
    matches = [f for f in pins["fixtures"] if f["profile"] == profile and f["size"] == size]
    if len(matches) != 1:
        raise ValueError("unregistered fixture")
    return matches[0]


def golden_bytes(root, case):
    # This is not a generic JCS implementation. The known recipe uses fixed
    # ASCII keys, ordinary safe integers, exact Unicode strings and known marks.
    path = root / "scripts/generate-s0-benchmark-inputs.py"
    gen = runpy.run_path(str(path))
    plan = gen["make"](case["size"], case["profile"])
    proof = gen["dump"](plan)
    if (len(proof), sha_bytes(proof), plan["stats"], plan["fixtureId"], plan["fixtureRevision"], plan["seed"]) != (
        case["planBytes"], case["planSha256"], case["stats"], case["id"], case["revision"], case["seed"]
    ):
        raise ValueError("original semantic fixture mismatch")
    rows = []
    for original in plan["blocks"]:
        row = {key: value for key, value in original.items() if key != "expectedMarks"}
        if "text" in original:
            row["markRuns"] = original["expectedMarks"]
        rows.append(row)
    envelope = {
        "format": "solace.document", "formatVersion": 1, "encoding": "utf8-json",
        "schema": {"id": "solace.review-core", "version": 1},
        "validationProfile": "core-validation-v1",
        "segmentationProfile": "uax29-17.0.0-default-egc", "documentId": plan["documentIdentity"],
        "requiredFeatures": [], "optionalFeatures": [], "rootChildIds": plan["rootChildIds"],
        "blocks": rows,
    }
    data = json.dumps(envelope, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":"), allow_nan=False).encode("utf8")
    count = sum(len(row.get("markRuns", [])) for row in rows)
    if (len(data), sha_bytes(data), count) != (
        case["portableBytes"], case["portableSha256"], case["markRuns"]
    ):
        raise ValueError("independent portable oracle mismatch")
    return data


def cell(row):
    return (row["profile"], row["size"], row["stage"], row["mode"])


def schedule(repetitions):
    if repetitions not in (1, REPETITIONS):
        raise ValueError("only predeclared full or smoke sample count")
    rows = [
        {"profile": p, "size": n, "stage": s, "mode": m, "sample": i}
        for p, n, s, m in itertools.product(PROFILES, SIZES, STAGES, MODES)
        for i in range(1, repetitions + 1)
    ]
    random.Random(SEED).shuffle(rows)
    return [{**r, "attempt": i} for i, r in enumerate(rows, 1)]


def invalid_reason(row, expected, pins):
    if any(row.get(k) != v for k, v in expected.items()):
        return "schedule-mismatch"
    fixture = fixture_for(pins, expected["profile"], expected["size"])
    if type(row.get("exit_code")) is not int or row["exit_code"] != 0 or row.get("failure") is not None:
        return "process-failed"
    if row.get("verdict") != "Pass":
        return "semantic-check-failed"
    if any(row.get(k) != fixture[v] for k, v in (
        ("fixture_sha256", "portableSha256"), ("output_sha256", "portableSha256"),
        ("portable_bytes", "portableBytes"), ("text_bytes", "textBytes"), ("mark_runs", "markRuns")
    )):
        return "fixture-or-roundtrip-mismatch"
    for name in (*NUMERIC_WITNESS, "start_unix_ns", "wall_ns"):
        value = row.get(name)
        if type(value) is not int or value < (0 if name in ("text_bytes", "mark_runs") else 1):
            return "missing-or-invalid-metric"
    if row["elapsed_ns"] > row["wall_ns"]:
        return "stage-exceeds-process-wall"
    if row["hwm_kib"] < max(row["rss_before_kib"], row["rss_after_kib"]):
        return "inconsistent-linux-memory-observation"
    return None


def nearest_rank(values, percent):
    if not values:
        return None
    return sorted(values)[math.ceil(percent * len(values)) - 1]


def throughput_mib_s(size, ns):
    return size * 1_000_000_000 / (1024 * 1024 * ns)


def metrics(values):
    return {"count": len(values), "min": min(values, default=None),
            "p50": nearest_rank(values, .50), "p95": nearest_rank(values, .95),
            "max": max(values, default=None)}


def summarize(rows, planned, pins, repetitions):
    expected = {r["attempt"]: r for r in planned}
    if len(expected) != len(planned):
        raise ValueError("duplicate planned attempt")
    observed = {}
    for row in rows:
        i = row.get("attempt")
        if type(i) is not int or i not in expected or i in observed:
            raise ValueError("unexpected/duplicate actual attempt")
        observed[i] = row
    groups = {}
    for attempt, spec in expected.items():
        g = groups.setdefault(cell(spec), {"scheduled": 0, "valid_rows": []})
        g["scheduled"] += 1
        row = observed.get(attempt)
        if row is not None and invalid_reason(row, spec, pins) is None:
            g["valid_rows"].append(row)
    output = []
    for (p, n, s, m), group in sorted(groups.items()):
        valid = group["valid_rows"]
        complete = len(valid) == group["scheduled"] == repetitions
        fixture = fixture_for(pins, p, n)
        output.append({
            "profile": p, "size": n, "stage": s, "mode": m,
            "portableBytes": fixture["portableBytes"], "scheduled": group["scheduled"],
            "valid": len(valid), "invalidOrMissing": group["scheduled"] - len(valid),
            "status": ("Smoke" if repetitions == 1 else "Pass") if complete else "Incomplete",
            # Only individually eligible observations. An incomplete cell
            # cannot claim a complete result regardless of these statistics.
            "metrics": {**{k: metrics([r[k] for r in valid]) for k in METRICS},
                        "throughput_mib_s": metrics([
                            throughput_mib_s(r["portable_bytes"], r["elapsed_ns"]) for r in valid
                        ])},
        })
    return output


def read(path):
    try:
        return Path(path).read_text().strip()
    except OSError:
        return "unavailable"


def command(*args):
    return subprocess.check_output(args, text=True).strip()


def resolve_artifact(build_log):
    # Actual compiler-artifact message, not a filename glob or alternate artifact.
    candidates = []
    for line in build_log.read_text().splitlines():
        record = json.loads(line)
        target = record.get("target", {})
        if (record.get("reason") == "compiler-artifact" and target.get("name") == "codec_cost"
                and "bench" in target.get("kind", []) and record.get("executable")):
            if not record.get("profile", {}).get("opt_level") in ("2", "3", "s", "z"):
                raise ValueError("not an optimized benchmark artifact")
            candidates.append(Path(record["executable"]).resolve(strict=True))
    if len(candidates) != 1 or not candidates[0].is_file():
        raise ValueError("unique actual compiler artifact required")
    return candidates[0]


def identity(root, binary, build_log, repeats):
    files = [
        "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "crates/solace-codec/Cargo.toml",
        "crates/solace-codec/benches/codec_cost.rs", "crates/solace-codec/benches/codec_cost/fixture.rs",
        "crates/solace-codec/src/encode.rs", "crates/solace-codec/src/decode.rs",
        "benchmarks/codec/run-codec-cost.py", "benchmarks/codec/test-run-codec-cost.py",
        PINS, "scripts/generate-s0-benchmark-inputs.py",
        "benchmarks/fixtures/s0-workload-reference-v1.json", "benchmarks/fixtures/workload-seeds.json",
        "docs/quality/performance-protocol.md",
    ]
    cpu = next((s.split(":", 1)[1].strip() for s in read("/proc/cpuinfo").splitlines()
                if s.startswith("model name") and ":" in s), "unavailable")
    mem = next((s.split(":", 1)[1].strip() for s in read("/proc/meminfo").splitlines()
                if s.startswith("MemTotal:")), "unavailable")
    if os.uname().machine != "x86_64" or os.uname().sysname != "Linux":
        raise ValueError("native Linux x86_64 scope required")
    limit = resource.getrlimit(resource.RLIMIT_AS)
    return {
        "schemaVersion": 1, "scope": "native-codec-only single optimized artifact",
        "sourceRevision": command("git", "rev-parse", "HEAD"), "sourceTree": command("git", "rev-parse", "HEAD^{tree}"),
        "clean": not bool(command("git", "status", "--porcelain")),
        "sourcePins": {p: sha(root / p) for p in files},
        "artifact": {"bytes": binary.stat().st_size, "sha256": sha(binary),
                     "compilerMessagesSha256": sha(build_log)},
        "toolchain": {"rustc": command("rustc", "-Vv"), "cargo": command("cargo", "-V")},
        "target": {"system": os.uname().sysname, "kernel": os.uname().release, "machine": os.uname().machine,
                   "cpuModel": cpu, "cpuCount": os.cpu_count(), "cpuAffinity": len(os.sched_getaffinity(0)),
                   "memoryTotal": mem, "cgroupCpuMax": read("/sys/fs/cgroup/cpu.max"),
                   "cgroupMemoryMax": read("/sys/fs/cgroup/memory.max"),
                   "addressSpaceLimit": list(limit),
                   "caveat": "shared Linux cloud, thermal/frequency/power/background load uncontrolled"},
        "procedure": {"seed": SEED, "repetitionsPerCell": repeats, "cells": 24,
                      "attempts": 24 * repeats, "timeoutSeconds": TIMEOUT_SECONDS,
                      "order": "seeded shuffled fixed schedule; sequential fresh process per observation; no replacement",
                      "cold": "first selected actual codec call after untimed fixture setup; OS page cache not flushed",
                      "warm": "one identical discarded checked call, fresh identical setup, then first timed call on reset",
                      "timer": "actual codec encode or decode including its integrated preflight/validation/admission only",
                      "memory": "Linux process VmRSS before/after while output retained; VmHWM coarse whole-process high-water, includes fixture, oracle, runtime and warmup; not codec allocation",
                      "percentiles": "nearest rank p50/p95; per-attempt MiB/s from exact portable bytes / stage ns",
                      "smoke": repeats == 1},
    }


def sample(binary, spec, fixture_path, pins):
    start = time.time_ns()
    began = time.monotonic_ns()
    r = {**spec, "start_unix_ns": start, "exit_code": 125, "failure": None, "verdict": "Fail"}
    # Preserve output fingerprints for both passing and failed attempts;
    # unknown error text/path is not published in sanitized receipts.
    try:
        result = subprocess.run(
            [str(binary), spec["profile"], str(spec["size"]), spec["stage"], spec["mode"], str(fixture_path)],
            capture_output=True, timeout=TIMEOUT_SECONDS, check=False,
        )
        r["exit_code"] = result.returncode
        r["stdout_sha256"] = sha_bytes(result.stdout)
        r["stderr_sha256"] = sha_bytes(result.stderr)
        r["stdout_bytes"] = len(result.stdout)
        r["stderr_bytes"] = len(result.stderr)
        if result.returncode:
            r["failure"] = "nonzero-child"
        else:
            try:
                parts = result.stdout.decode("ascii").rstrip("\n").split("\t")
                if len(parts) != len(WITNESS_FIELDS) or result.stdout.count(b"\n") != 1 or result.stderr:
                    raise ValueError("noncanonical child witness")
                witness = dict(zip(WITNESS_FIELDS, parts, strict=True))
                for k in NUMERIC_WITNESS:
                    if not witness[k].isdigit():
                        raise ValueError("invalid numeric witness")
                    witness[k] = int(witness[k])
                if any(witness[k] != spec[k] for k in ("profile", "size", "stage", "mode")):
                    raise ValueError("wrong child case")
                r.update(witness)
            except (ValueError, UnicodeError):
                r["failure"] = "invalid-child-witness"
    except subprocess.TimeoutExpired as error:
        r["exit_code"] = 124
        r["failure"] = "timeout"
        r["stdout_sha256"] = sha_bytes(error.stdout or b"")
        r["stderr_sha256"] = sha_bytes(error.stderr or b"")
        r["stdout_bytes"] = len(error.stdout or b"")
        r["stderr_bytes"] = len(error.stderr or b"")
    except OSError:
        r["failure"] = "unavailable-executable"
    r["wall_ns"] = time.monotonic_ns() - began
    reason = invalid_reason(r, spec, pins)
    r["admission"] = "Pass" if reason is None else reason
    return r


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False, allow_nan=False) + "\n")


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--build-log", type=Path, required=True, help="actual locked optimized cargo bench compiler JSON")
    p.add_argument("--output", type=Path, required=True, help="fresh directory outside source checkout")
    p.add_argument("--smoke", action="store_true")
    args = p.parse_args()
    if not __debug__:
        p.error("optimized Python evidence validation not admitted")
    root = Path.cwd().resolve()
    build_log = args.build_log.resolve(strict=True)
    binary = resolve_artifact(build_log)
    out = args.output.resolve()
    if out.exists() or out.is_relative_to(root):
        p.error("fresh external output directory required")
    reps = 1 if args.smoke else REPETITIONS
    capture = identity(root, binary, build_log, reps)
    if not capture["clean"]:
        p.error("measurement source must be clean")
    pins = load_pins(root)
    out.mkdir(parents=True)
    fixture_dir = out / "fixtures"
    fixture_dir.mkdir()
    for f in pins["fixtures"]:
        (fixture_dir / (f["id"] + ".json")).write_bytes(golden_bytes(root, f))
    planned = schedule(reps)
    write_json(out / "identity.json", capture)
    write_json(out / "schedule.json", planned)
    raw = []
    with (out / "observations.jsonl").open("x") as stream:
        for spec in planned:
            f = fixture_for(pins, spec["profile"], spec["size"])
            row = sample(binary, spec, fixture_dir / (f["id"] + ".json"), pins)
            raw.append(row)
            stream.write(json.dumps(row, separators=(",", ":"), allow_nan=False) + "\n")
            stream.flush()
            if spec["attempt"] % 24 == 0:
                print(f"completed {spec['attempt']}/{len(planned)} attempts", flush=True)
    summary = summarize(raw, planned, pins, reps)
    verify = identity(root, binary, build_log, reps)
    # Recheck all source, artifact and fixture bytes before accepting results.
    stable = verify["clean"] and all(verify[k] == capture[k] for k in (
        "sourceRevision", "sourceTree", "sourcePins", "artifact", "toolchain"
    )) and all(sha(fixture_dir / (f["id"] + ".json")) == f["portableSha256"] for f in pins["fixtures"])
    completed = stable and all(x["status"] == ("Smoke" if args.smoke else "Pass") for x in summary)
    write_json(out / "summary.json", summary)
    write_json(out / "result.json", {"status": ("Smoke" if args.smoke else "Pass") if completed else "Incomplete",
              "sourceArtifactFixturePinsUnchanged": stable, "attempts": len(raw),
              "valid": sum(x["valid"] for x in summary), "cells": len(summary),
              "identitySha256": sha(out / "identity.json"), "scheduleSha256": sha(out / "schedule.json"),
              "observationsSha256": sha(out / "observations.jsonl"), "summarySha256": sha(out / "summary.json")})
    return 0 if completed else 1


if __name__ == "__main__":
    raise SystemExit(main())

