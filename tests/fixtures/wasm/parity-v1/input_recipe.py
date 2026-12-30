"""Fixed original CORE026 semantic action transfer. No engine or oracle execution."""
import hashlib
import json
import struct
from pathlib import Path

HERE = Path(__file__).resolve().parent
u16 = lambda n: struct.pack("<H", n)
u32 = lambda n: struct.pack("<I", n)
u64 = lambda n: struct.pack("<Q", n)
i64 = lambda n: struct.pack("<q", n)


def ident(s):
    b = s.encode("utf-8")
    return u16(len(b)) + b


def text(s):
    b = s.encode("utf-8")
    return u32(len(b)) + b


def parent(s):
    return b"\x01" + ident(s) if s else b"\x00"


def endpoint(block, at, after):
    return ident(block) + b"\x00" + i64(at) + bytes((after,))


def caret(block, at):
    return b"\x01" + endpoint(block, at, True)


def backward(at):
    return b"\x02" + endpoint("P3", at, False) + endpoint("P3", 0, True)


def operation(tag, body):
    return bytes((tag,)) + u32(len(body)) + body


def insert(p, at, name, group, value=""):
    return operation(1, parent(p) + u32(at) + ident(name) + bytes((0 if group else 1, 0)) + text(value) + u32(0))


def move(name, p, at):
    return operation(3, parent(name) + parent(p) + u32(at))


def replace(name, start, end, value):
    return operation(4, ident(name) + i64(start) + i64(end) + text(value))


def mark(name, start, end, value):
    return operation(5, ident(name) + i64(start) + i64(end) + ident(value) + b"\x00")


def command(rev, selection, ops=(), stamp=1):
    body = (u64(stamp) + ident("doc-native-mixed") + ident("solace.review-core") + u32(1)
            + ident("core-validation-v1") + ident("uax29-17.0.0-default-egc") + u64(rev)
            + b"\x00" + selection + u16(len(ops)) + b"".join(ops))
    return b"SDP1" + u16(1) + u16(0) + u32(12 + len(body)) + body


def generate():
    duplicate = insert("G1", 1, "P2", False, "keep")
    return {
        "initial-selection.bin": command(0, caret("P1", 5)),
        "fresh-import-selection.bin": command(0, b"\x00", stamp=2),
        "insert-nested.bin": command(0, caret("P1", 5), (insert("G1", 1, "G3", True), insert("G3", 0, "P3", False, "solar ink"))),
        "select-backward.bin": command(1, backward(9)),
        "move-subtree.bin": command(1, backward(9), (move("G3", "G2", 0),)),
        "replace-and-format.bin": command(2, backward(9), (replace("P3", 6, 9, "wind"), mark("P3", 6, 10, "bold"), mark("P3", 0, 10, "emphasis"))),
        "failed-staged-duplicate.bin": command(3, backward(10), (replace("P3", 0, 5, "lunar"), duplicate)),
        "rejected-cycle.bin": command(3, backward(10), (move("G2", "G3", 1),)),
        "reject-stale.bin": command(2, caret("P1", 5), (replace("P1", 5, 5, "!"),)),
        "legal-noop.bin": command(3, backward(10), (mark("P3", 6, 10, "bold"),)),
        "redo-retained-refusal.bin": command(6, caret("P1", 5), (duplicate,)),
        "delete-anchored.bin": command(9, backward(10), (operation(2, parent("G3")),)),
        "nochange-retains-redo.bin": command(11, backward(10), (mark("P3", 0, 10, "emphasis"),)),
        "divergent-property.bin": command(11, backward(10), (operation(6, ident("H1") + u32(1) + b"\x00" + ident("level") + b"\x03" + i64(3)),)),
    }


if __name__ == "__main__":
    manifest = {"fixtureId": "wasm010-core026-portable-history", "fixtureRevision": 1,
                "scope": "Original synthetic CORE026 action transport only; native/browser observations separate.",
                "files": []}
    accepted = "tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"
    source = (HERE.parents[3] / accepted).read_bytes()
    manifest["acceptedSource"] = [{"path": accepted, "bytes": len(source), "sha256": hashlib.sha256(source).hexdigest()}]
    files = {"portable-A.json": (HERE / "portable-A.json").read_bytes(), **generate()}
    for name, data in files.items():
        path = HERE / name
        if name != "portable-A.json":
            path.write_bytes(data)
        manifest["files"].append({"path": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()})
    (HERE / "inputs-v1.json").write_text(json.dumps(manifest, indent=2) + "\n")
