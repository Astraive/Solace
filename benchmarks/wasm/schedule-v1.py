#!/usr/bin/env python3
"""Immutable WASM-011 paired schedule, registered before measurement."""
from collections import Counter
import hashlib
import itertools
import json
from pathlib import Path

SEED = 20261228
REPETITIONS = 30
SIZES = (1000, 10000, 50000)
SCENARIOS = ("cold-open", "warm-open", "edit", "snapshot")
PIN = Path(__file__).with_name("schedule-v1.json")


def rank(domain, pair_id):
    return hashlib.sha256(f"solace-wasm011-v1|{SEED}|{domain}|{pair_id}".encode("ascii")).hexdigest(), pair_id


def schedule():
    rows = []
    for size, scenario in itertools.product(SIZES, SCENARIOS):
        cell = [{
            "pairId": f"rich-{size}-{scenario}-{index:02d}",
            "size": size, "scenario": scenario, "pairIndex": index,
        } for index in range(1, REPETITIONS + 1)]
        cell.sort(key=lambda row: rank("order", row["pairId"]))
        for index, row in enumerate(cell):
            order = ["native", "browser"] if index < REPETITIONS // 2 else ["browser", "native"]
            rows.append({**row, "order": order, "attemptIds": [f"{row['pairId']}-{t}" for t in order]})
    rows.sort(key=lambda row: rank("sequence", row["pairId"]))
    return {
        "schemaVersion": 1, "seed": SEED, "repetitionsPerCell": REPETITIONS,
        "scenarios": list(SCENARIOS), "sizes": list(SIZES),
        "pairs": [{"sequence": n, **row} for n, row in enumerate(rows, 1)],
    }


def main():
    if not __debug__:
        raise RuntimeError("optimized-python-refused")
    expected = schedule()
    pinned = json.loads(PIN.read_text())
    if pinned != expected:
        raise ValueError("frozen schedule does not match fixed ranking")
    pairs = pinned["pairs"]
    counts = Counter((r["size"], r["scenario"], tuple(r["order"])) for r in pairs)
    if len(pairs) != 360 or len({r["pairId"] for r in pairs}) != 360 or len(
        {attempt for r in pairs for attempt in r["attemptIds"]}
    ) != 720 or len(counts) != 24 or set(counts.values()) != {15}:
        raise ValueError("invalid paired schedule balance or identity")
    print("PASS: frozen 360-pair / 720-attempt schedule; 12 cells, 15/15 arm order per cell.")
    print("No product run or performance measurement.")


if __name__ == "__main__":
    main()
