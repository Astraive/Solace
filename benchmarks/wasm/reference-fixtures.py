#!/usr/bin/env python3
"""Materialize and verify the fixed original WASM-011 rich input recipe.

This is an independent desk oracle for a named subset, not a portable codec,
product projection writer, edit reducer, actual replay or performance probe.
No expected values are learned from an engine/browser output.
"""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import struct

ROOT = Path(__file__).resolve().parents[2]
PINS = Path(__file__).with_name("fixture-pins-v1.json")
COUNTS = (1000, 10000, 50000)
CHUNK = 1048576
SCHEMA = "solace.review-core"
VALIDATION = "core-validation-v1"
SEGMENTATION = "uax29-17.0.0-default-egc"
BASE = "94617214076777e227b282d3a77c9b1db8cd4314"
TREE = "5b58e9837b2c5bf3f31cf295e9b00fb1743800ab"
SOURCE_PATHS = (
    "scripts/generate-s0-benchmark-inputs.py",
    "benchmarks/codec/fixture-pins-v1.json",
    "benchmarks/fixtures/s0-workload-reference-v1.json",
    "benchmarks/fixtures/workload-seeds.json",
    "crates/solace-wasm/src/bridge_exchange.rs",
    "crates/solace-wasm/src/bridge_patches.rs",
    "crates/solace-wasm/src/dispatch.rs",
    "tests/fixtures/wasm/parity-v1/input_recipe.py",
    "tests/fixtures/wasm/parity-v1/evidence/qualification-v1.json",
)
# Independently pinned accepted #118 portable and earlier preflight SPS1
# values, before any timed engine execution. Additional wire and chunk pins
# are frozen in fixture-pins-v1.json; no write/update-manifest mode.
PREFLIGHT = {
    1000: (207298, "1c7d576dcc06982f86b56c5610b13cbb586b4b100be7840be9a3014034cec373",
           124145, "4ac44d32cff2865c0382cf4e71ecad14d0ca35608ef816a4c468dc5f5c0a2928",
           "01c1e10ad6a18df4afdfd8f62f234c62e8f3615a5b1df3d00f7285c9f71629ec",
           "2b8047ea448ebee699355ef9056220966cbbf04bff2e93129656214547c1fa4c",
           "p000484", 14),
    10000: (1502199, "e4d7b99e42370e321da5c469dbb1f2033aea9c28653bb35bb33dd72b36120809",
            660861, "b80f1c64254026efac63e1a74430359b24881a0ef6920ec3aef976489b32b76a",
            "aff6c0114cb223ec84171b90688dbca786b3e299cfe45b32d32c8be06c70a5a7",
            "7e613c78f8a1f257f0301852cb837cc21b11cf72ab8a32546508a20877880bfe",
            "p004984", 26),
    50000: (7257299, "af609d4736a066544e7e544e0713b1b80f4b83cb76b300f78f919f85ed8ee231",
            3046309, "e3843674ee17d8ef84ad911169e341c9c07c6d4df4f76ea9494533b4617d65c2",
            "c73941921fa10206c4c8c0c5c07cf5ee370e6fbbaeb40f92011dc7015a9d4ea8",
            "fae27d9d727fe6be53f8c9c575a942a90c117e4ef78ea61fbf6a187e5f9e221d",
            "p024984", 26),
}


def check(value, name):
    if not value:
        raise ValueError(name)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def pin(data):
    return {"bytes": len(data), "sha256": sha(data)}


def chunk_pin(data):
    return {**pin(data), "chunks": [
        {"offset": start, **pin(data[start:start + CHUNK])}
        for start in range(0, len(data), CHUNK)
    ]}


def small_pin(data):
    return {**pin(data), "hex": data.hex()}


def u16(n):
    return struct.pack("<H", n)


def u32(n):
    return struct.pack("<I", n)


def u64(n):
    return struct.pack("<Q", n)


def i64(n):
    return struct.pack("<q", n)


def identity(value):
    raw = value.encode("utf-8")
    return u16(len(raw)) + raw


def string(value):
    raw = value.encode("utf-8")
    return u32(len(raw)) + raw


def frame(magic, body):
    return magic + u16(1) + u16(0) + u32(12 + len(body)) + body


def context(doc, revision):
    return (u64(1) + identity(doc) + identity(SCHEMA) + u32(1) +
            identity(VALIDATION) + identity(SEGMENTATION) + u64(revision))


def portable(plan):
    rows = []
    for original in plan["blocks"]:
        row = {key: value for key, value in original.items() if key != "expectedMarks"}
        if "text" in original:
            row["markRuns"] = original["expectedMarks"]
        rows.append(row)
    return {
        "format": "solace.document", "formatVersion": 1, "encoding": "utf8-json",
        "schema": {"id": SCHEMA, "version": 1}, "validationProfile": VALIDATION,
        "segmentationProfile": SEGMENTATION, "documentId": plan["documentIdentity"],
        "requiredFeatures": [], "optionalFeatures": [],
        "rootChildIds": plan["rootChildIds"], "blocks": rows,
    }


def canonical(value):
    # Named fixed recipe: ASCII keys/order, safe known integers and UTF-8
    # strings. This is not a general canonical JSON encoder for arbitrary input.
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":"), allow_nan=False).encode("utf-8")


def projection(model, revision):
    body = (context(model["documentId"], revision) + u32(len(model["rootChildIds"])) +
            b"".join(identity(x) for x in model["rootChildIds"]) + u32(len(model["blocks"])))
    rows = []
    for block in model["blocks"]:
        kind = {"group": 0, "paragraph": 1, "heading": 2}[block["type"]]
        row = (identity(block["blockId"]) + bytes((kind, block["properties"].get("level", 0))) +
               u32(len(block["childIds"])) + b"".join(identity(x) for x in block["childIds"]) +
               string(block.get("text", "")) + u32(len(block.get("markRuns", []))))
        for mark in block.get("markRuns", []):
            bits = sum({"bold": 1, "emphasis": 2}[name] for name in mark["marks"])
            row += u32(mark["startByte"]) + u32(mark["endByte"]) + bytes((bits,))
        rows.append(row)
    return frame(b"SPS1", body + b"".join(rows))


def derive(size, plan, original):
    reference = PREFLIGHT[size]
    raw_plan = original["dump"](plan)
    bank = json.loads((ROOT / "benchmarks/codec/fixture-pins-v1.json").read_text())
    case, = [item for item in bank["fixtures"] if item["profile"] == "rich" and item["size"] == size]
    check(pin(raw_plan) == {"bytes": case["planBytes"], "sha256": case["planSha256"]}, "S0 plan")
    check(plan["stats"] == case["stats"] and plan["seed"] == case["seed"] and
          plan["fixtureId"] == case["id"] and plan["fixtureRevision"] == case["revision"], "S0 identity")
    model = portable(plan)
    initial = canonical(model)
    snap = projection(model, 0)
    check((len(initial), sha(initial), len(snap), sha(snap)) == reference[:4], "initial preflight pin")
    check(pin(initial) == {"bytes": case["portableBytes"], "sha256": case["portableSha256"]}, "#118 gold")
    anchor, at = reference[6:8]
    edit = plan["referenceFirstEdit"]
    block, = [x for x in model["blocks"] if x["blockId"] == anchor]
    check(edit["blockId"] == anchor and edit["sourceCaret"] == {"byteOffset": at, "affinity": "after"} and
          edit["insertText"] == "!" and block["text"].isascii() and len(block["text"]) == at and
          block["type"] == "paragraph" and block["markRuns"] == [], "fixed ASCII edit")
    check(sum(len(x.get("markRuns", [])) for x in model["blocks"]) == case["markRuns"], "mark count")
    # Only this single independently authored literal edit, not a generic reducer.
    block["text"] += "!"
    check(block["text"] == edit["expectedText"], "expected edited row")
    edited = canonical(model)
    snap_edited = projection(model, 1)
    check((len(edited), sha(edited), len(snap_edited), sha(snap_edited)) ==
          (reference[0] + 1, reference[4], reference[2] + 1, reference[5]), "edited preflight pin")
    doc = model["documentId"]
    req = b"\x00\x01" + identity(anchor) + b"\x00" + i64(at) + b"\x01" + u16(1)
    op = identity(anchor) + i64(at) + i64(at) + string("!")
    command = frame(b"SDP1", context(doc, 0) + req + b"\x04" + u32(len(op)) + op)
    # All ASCII boundaries coincide; no mark adjustment or EGC snap.
    mapped = at + 1
    selection = b"\x01" + identity(anchor) + u32(mapped) * 3 + b"\x01\x00" + u32(mapped)
    record = identity(anchor) + u32(at) * 2 + string("!") + u32(0)
    response = frame(b"SCP1", b"\x01" + context(doc, 0) + u64(1) + b"\x00" + u32(1) +
                     identity(anchor) + selection + u32(1) + b"\x04" + u32(len(record)) + record)
    name = f"portable-rich-{size}.json"
    command_name = f"edit-rich-{size}.bin"
    fixture = {
        "size": size, "fixtureId": plan["fixtureId"], "fixtureRevision": plan["fixtureRevision"],
        "seed": plan["seed"], "documentId": doc, "baseRevision": 0, "successorRevision": 1, "stamp": 1,
        "plan": pin(raw_plan), "stats": case["stats"], "markRuns": case["markRuns"],
        "edit": {"blockId": anchor, "sourceByteOffset": at, "resultByteOffset": mapped, "insertText": "!",
                 "expectedText": block["text"],
                 "selection": {"utf8Byte": mapped, "utf16CodeUnit": mapped, "graphemeOrdinal": mapped,
                               "affinity": "after", "adjusted": False, "lastMechanicalByte": mapped}},
        "initialPortable": {**chunk_pin(initial), "file": name},
        "editedPortable": chunk_pin(edited),
        "initialSnapshot": chunk_pin(snap), "editedSnapshot": chunk_pin(snap_edited),
        "command": {**small_pin(command), "file": command_name},
        "response": small_pin(response), "selection": small_pin(selection),
        "preview": {"outcome": "validated-compatible", "coverage": "complete", "sourceByteLength": len(initial),
                    "digestStatus": "not-computed", "findingCount": 0, "hostAdmission": "known-pending",
                    "diagnostic": None, "reportLimit": None},
    }
    return fixture, {
        name: initial, command_name: command,
        f"portable-edited-rich-{size}.json": edited,
        f"snapshot-initial-rich-{size}.bin": snap,
        f"snapshot-edited-rich-{size}.bin": snap_edited,
        f"response-rich-{size}.bin": response,
    }


def manifest_and_inputs():
    gen = runpy.run_path(str(ROOT / SOURCE_PATHS[0]))
    rows, files = [], {}
    for size in COUNTS:
        row, pair = derive(size, gen["make"](size, "rich"), gen)
        rows.append(row)
        files.update(pair)
    manifest = {
        "schemaVersion": 1,
        "scope": "Original synthetic S0 rich input recipe and independent fixed WASM-011 wire/semantic oracle; not runtime or performance evidence",
        "acceptedSourceRevision": BASE, "acceptedSourceTree": TREE,
        "sourcePins": {name: pin((ROOT / name).read_bytes()) for name in SOURCE_PATHS},
        "recipe": {"path": "benchmarks/wasm/reference-fixtures.py", **pin(Path(__file__).read_bytes())},
        "wire": {"productScope": "wasm007-explicit-exchange-v1", "productAbi": 5,
                 "contract": "wasm007-bounded-snapshot-exchange-v1", "chunkBytes": CHUNK},
        "fixtures": rows,
    }
    return manifest, files


def main():
    if not __debug__:
        raise RuntimeError("optimized-python-refused")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="fresh absent directory, six inputs and twelve expected output files")
    args = parser.parse_args()
    actual, files = manifest_and_inputs()
    check(actual == json.loads(PINS.read_text()), "frozen oracle manifest mismatch")
    if args.output is not None:
        args.output.mkdir(parents=False, exist_ok=False)
        for name, data in files.items():
            with (args.output / name).open("xb") as target:
                target.write(data)
    for row in actual["fixtures"]:
        print(row["fixtureId"], row["initialPortable"]["sha256"], row["initialSnapshot"]["sha256"],
              row["command"]["sha256"], row["response"]["sha256"])
    print("PASS: independent exact frozen input/oracle bytes. Product/runtime/performance: Not run.")


if __name__ == "__main__":
    main()
