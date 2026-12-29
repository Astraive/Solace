#!/usr/bin/env python3
"""Compare observed native CORE025 witness against independent literal views."""
import argparse
import hashlib
import json
import re
from pathlib import Path


def unique_pairs(pairs):
    record = {}
    for key, value in pairs:
        if key in record:
            raise ValueError(f"duplicate decoded key: {key}")
        record[key] = value
    return record


def reject_nonfinite(value):
    raise ValueError(f"nonfinite JSON constant: {value}")


def parse(text):
    return json.loads(
        text, object_pairs_hook=unique_pairs, parse_constant=reject_nonfinite
    )


def digest(view):
    canonical = json.dumps(
        view, sort_keys=True, separators=(",", ":"), ensure_ascii=False
    ).encode("utf-8")
    return hashlib.sha256(canonical).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("trace", type=Path, help="actual native Cargo test --nocapture log")
    args = parser.parse_args()
    repo = Path(__file__).resolve().parent.parent
    fixture = parse(
        (repo / "tests/fixtures/core/snapshot-recovery-reference-v1.json").read_text(
            encoding="utf-8"
        )
    )
    if fixture["fixtureId"] != "core-snapshot-recovery-reference" or fixture["fixtureRevision"] != 1:
        raise ValueError("unsupported fixture identity or revision")
    source = repo / fixture["sourceContract"]["path"]
    if hashlib.sha256(source.read_bytes()).hexdigest() != fixture["sourceContract"]["sha256"]:
        raise ValueError("source contract drift; independently review fixture again")
    expected = fixture["views"]
    if set(expected) != {"base12", "accepted13", "authoritative14", "rejected14", "next15"}:
        raise ValueError("incorrect expected witness set")
    log = args.trace.read_text(encoding="utf-8")
    results = re.findall(r"^test result: ok\. ([1-9][0-9]*) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;", log, re.MULTILINE)
    if "FAILED" in log or "error:" in log or not results or int(results[0]) != 4:
        raise ValueError("incomplete or unsuccessful native recovery test run")
    seen = {}
    for line in log.splitlines():
        # The Rust harness may prefix a test name before the first trace.
        if "CORE025 " not in line:
            continue
        name, payload = line.split("CORE025 ", 1)[1].split(" ", 1)
        if name not in expected or name in seen:
            raise ValueError(f"unknown or duplicate witness: {name}")
        seen[name] = parse(payload)
    if seen.keys() != expected.keys():
        raise ValueError("missing actual recovery witness")
    for name, oracle in expected.items():
        if digest(oracle["projection"]) != oracle["sha256"]:
            raise ValueError(f"literal expected digest mismatch: {name}")
        if seen[name] != oracle["projection"] or digest(seen[name]) != oracle["sha256"]:
            raise ValueError(f"actual recovery trace mismatch: {name}")
        print(f"{name} {oracle['sha256']}")
    print(f"{len(seen)}/{len(expected)} actual native recovery witnesses match")


if __name__ == "__main__":
    main()
