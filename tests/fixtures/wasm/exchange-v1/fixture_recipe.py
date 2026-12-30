"""Independent original synthetic exchange oracle; no codec/product called."""
import hashlib
import json
import runpy
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
U16 = lambda n: struct.pack("<H", n)
U32 = lambda n: struct.pack("<I", n)
U64 = lambda n: struct.pack("<Q", n)


def ident(s):
    raw = s.encode()
    return U16(len(raw)) + raw


def text(s):
    raw = s.encode()
    return U32(len(raw)) + raw


def frame(magic, body):
    return magic + U16(1) + U16(0) + U32(12 + len(body)) + body


def context(doc, stamp, rev):
    return (U64(stamp) + ident(doc) + ident("solace.review-core") + U32(1)
            + ident("core-validation-v1") + ident("uax29-17.0.0-default-egc") + U64(rev))


def canonical(d):
    return json.dumps(d, ensure_ascii=False, separators=(",", ":"), sort_keys=True).encode()


def projection(d, stamp=1, revision=0):
    """Independent SPS1 literal field walk over original expected JSON."""
    by_id = {b["blockId"]: b for b in d["blocks"]}
    order = []
    def visit(i):
        b = by_id[i]
        order.append(b)
        for child in b["childIds"]:
            visit(child)
    for root in d["rootChildIds"]:
        visit(root)
    assert len(order) == len(by_id) == len(d["blocks"])
    out = bytearray(context(d["documentId"], stamp, revision))
    out += U32(len(d["rootChildIds"])) + b"".join(map(ident, d["rootChildIds"]))
    out += U32(len(order))
    for b in order:
        out += ident(b["blockId"]) + bytes(({"group": 0, "paragraph": 1, "heading": 2}[b["type"]], b["properties"].get("level", 0)))
        out += U32(len(b["childIds"])) + b"".join(map(ident, b["childIds"]))
        out += text(b.get("text", "")) + U32(len(b.get("markRuns", [])))
        for run in b.get("markRuns", []):
            out += U32(run["startByte"]) + U32(run["endByte"]) + bytes((sum({"bold": 1, "emphasis": 2}[m] for m in run["marks"]),))
    return frame(b"SPS1", out)


def dense_projection():
    out = bytearray(context("doc-patch-cap", 1, 1)) + U32(2) + ident("pA") + ident("pB") + U32(2)
    for name, n, runs in (("pA", 1048576, 1048576), ("pB", 1048553, 582524)):
        out += ident(name) + b"\x01\x00" + U32(0) + U32(n) + b"a" * n + U32(runs)
        for i in range(runs):
            out += struct.pack("<IIB", i, i + 1, 1 + i % 2)
    return frame(b"SPS1", out)


def generate():
    compact = runpy.run_path(str(ROOT / "tests/fixtures/wasm/compact-v1/fixture_recipe.py"))
    old = compact["generate"]()
    inputs = {k: old[k] for k in ("small-before.json", "small-after.json", "small-second.json",
                 "small-first.bin", "small-second.bin", "dense-empty.json")}
    third = compact["command"]("doc-patch-01k", 2, "p000500", 28, "#")
    fourth = compact["command"]("doc-patch-01k", 3, "p000500", 29, "@")
    inputs.update({"small-third.bin": third, "small-fourth.bin": fourth})
    r2 = json.loads(old["small-second.json"])
    r3 = json.loads(old["small-second.json"])
    r3["blocks"][499]["text"] += "#"
    r4 = json.loads(canonical(r3))
    r4["blocks"][499]["text"] += "@"
    nested = json.loads((ROOT / "tests/fixtures/codec/round-trip-v1/known/nested-canonical.json").read_bytes())
    multi = json.loads(canonical(nested))
    multi["documentId"] = "qa-exchange1"
    multi["rootChildIds"] = [f"p{i:06}" for i in range(1, 20001)]
    multi["blocks"] = [compact["paragraph"](i, "abcdefghijklmnopqrstuvwxyz") for i in multi["rootChildIds"]]
    inputs["multi.json"] = canonical(multi)
    expected = {"nested-r0.sps1": projection(nested), "nested-fresh-r0.sps1": projection(nested, 2),
                "small-r2.sps1": projection(r2, 1, 2), "small-r3.sps1": projection(r3, 1, 3),
                "small-r4.sps1": projection(r4, 1, 4), "small-r3.json": canonical(r3),
                "small-r4.json": canonical(r4), "multi-r0.sps1": projection(multi),
                "dense-r1.sps1": dense_projection()}
    return inputs, expected
