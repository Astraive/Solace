"""Fixed original QA-025 common ordinary SDP1 inputs, not a public encoder.

Use the exact accepted low-level original synthetic WASM010 fixture recipe,
never an engine output, browser observation, external document or history.
"""
import hashlib
import importlib.util
import json
from pathlib import Path
import sys

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ORIGINAL_SHA = "3f8513ebfdc3319ad8a697bf5ff321071815717444e8863b456fb0e016f6097e"
RECIPE_SHA = "75ced73148807cae3494c81d678c4c8ba626fd5cfa1bbfff0e58b9791be8d93c"
SEEDS = (1, 2654435769, 608135816, 3735928559, 2, 4, 16909060, 1831565813)


def read_exact(path, size, digest):
    if path.is_symlink() or not path.is_file() or path.resolve() != path or path.stat().st_size != size:
        raise ValueError("fixed-input-identity")
    with path.open("rb") as stream:
        raw = stream.read(size + 1)
    if len(raw) != size or hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError("fixed-input-digest")
    return raw


def original_bank():
    return json.loads(read_exact(HERE / "property-corpus.json", 26544, ORIGINAL_SHA))


def recipe_module():
    path = ROOT / "tests/fixtures/wasm/parity-v1/input_recipe.py"
    read_exact(path, 4061, RECIPE_SHA)
    spec = importlib.util.spec_from_file_location("qa025_exact_original_parity_recipe", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def frames_for(seed, *, reduced=False):
    if type(seed) is not int or seed not in SEEDS:
        raise ValueError("unregistered-property-seed")
    if type(reduced) is not bool or reduced and seed != 1:
        raise ValueError("unregistered-reduced-seed")
    inputs = original_bank()
    if tuple(row["seed"] for row in inputs["cases"]) != SEEDS:
        raise ValueError("original-seed-order")
    c = next(row for row in inputs["cases"] if row["seed"] == seed)
    r = recipe_module()
    doc = f"qa025-native-{seed}"

    # The prior recipe command pins another synthetic document identity;
    # use its unchanged primitive body constructors with this finite new
    # known document scope and predeclared revision (not runtime rebinding).
    def exact_frame(revision, selection, operations):
        body = (r.u64(1) + r.ident(doc) + r.ident("solace.review-core") + r.u32(1) +
                r.ident("core-validation-v1") + r.ident("uax29-17.0.0-default-egc") +
                r.u64(revision) + b"\x00" + selection + r.u16(len(operations)) + b"".join(operations))
        frame = b"SDP1" + r.u16(1) + r.u16(0) + r.u32(12 + len(body)) + body
        if len(frame) > 2048:
            raise ValueError("finite-frame-budget")
        return frame

    end = c["p1Length"][0]
    bad = c["p1InvalidByte"]
    append = (r.replace("P1", end, end, c["suffix"]), r.mark("P1", 0, 1, "bold"))
    caret = r.caret("P1", end)
    if reduced:
        return {"append-mark": exact_frame(0, caret, append)}
    keep = r.replace("P2", 0, 1, "K")
    return {
        "insert-group-and-paragraph": exact_frame(0, b"\x00", (
            r.insert("G1", 1, "G3", True), r.insert("G3", 0, "P3", False, c["p3"]))),
        "move-group": exact_frame(1, b"\x00", (r.move("G3", "G2", 1),)),
        "append-mark": exact_frame(2, caret, append),
        "reject-late-invalid-scalar": exact_frame(3, b"\x00", (keep, r.replace("P1", bad, bad, "X"))),
        "reject-late-duplicate-id": exact_frame(3, b"\x00", (keep, r.insert("G1", 1, "P2", False, "duplicate"))),
        "reject-stale-original-context": exact_frame(0, b"\x00", (keep,)),
    }
