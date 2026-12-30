"""Bounded local source and fixture checks shared by the two standalone examples."""
import hashlib
import json
from pathlib import Path
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
FILES = {"seed": "example.solace.json", "command": "insert-nested.bin",
         "expected": "expected-edited.solace.json", "unsupported": "unsupported-version.solace.json"}
PRODUCT_PATHS = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "bun.lock", "package.json",
                 "scripts/toolchain-pins-v1.json", "crates/solace-core", "crates/solace-codec",
                 "crates/solace-wasm", "scripts/build-wasm-bootstrap.py",
                 "scripts/verify-wasm-bootstrap-artifacts.py")
PROCEDURE_FILES = ("fixture-pins-v1.json", "admit-fixtures.ts", "common.py", "main.rs",
                   "run-native.py", "browser.mjs", "run-browser.py")


class Refusal(ValueError):
    """Missing or incorrect prerequisite, not a product observation."""


def require(condition, reason):
    if not condition:
        raise Refusal(reason)


def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def read_bounded(path, limit):
    require(path.is_file() and not path.is_symlink(), "missing-regular-input")
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    require(len(data) <= limit, "input-size-bound")
    return data


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, stderr=subprocess.PIPE)


def current_source(product):
    require(git("rev-parse", "--show-toplevel").decode().strip() == str(ROOT), "wrong-source-root")
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-example-source")
    head = git("rev-parse", "HEAD").decode().strip()
    tree = git("rev-parse", "HEAD^{tree}").decode().strip()
    require(git("rev-parse", product["revision"] + "^{tree}").decode().strip() == product["tree"],
            "wrong-product-tree")
    git("merge-base", "--is-ancestor", product["revision"], head)
    require(not git("diff", "--name-only", product["revision"], head, "--", *PRODUCT_PATHS),
            "product-or-toolchain-input-changed")
    return {"consumerRevision": head, "consumerTree": tree, "productSource": product,
            "rootPins": {name: pin(read_bounded(ROOT / name, 65536))
                         for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "bun.lock", "package.json")},
            "procedurePins": {name: pin(read_bounded(HERE / name, 131072))
                              for name in PROCEDURE_FILES if (HERE / name).is_file()}}


def admitted_inputs():
    raw = read_bounded(HERE / "fixture-pins-v1.json", 32768)
    declared = json.loads(raw)
    require(declared["fixtureId"] == "codec011-standalone-known-exchange" and
            declared["fixtureRevision"] == 1 and len(declared["originals"]) == 4 and
            {row["label"] for row in declared["originals"]} == set(FILES), "fixture-inventory")
    values = {}
    for row in declared["originals"]:
        name = FILES[row["label"]]
        require(row["path"] == "examples/portable-exchange/" + name and
                type(row["bytes"]) is int and 0 < row["bytes"] <= 1024, "fixture-extent")
        original = row["originalPath"]
        require(original in {"tests/fixtures/wasm/parity-v1/portable-A.json",
                             "tests/fixtures/wasm/parity-v1/insert-nested.bin",
                             "tests/editor/wasm010-parity/portable-b.json",
                             "tests/fixtures/codec/round-trip-v1/known/unsupported-version-input.json"},
                "fixture-origin")
        wanted = {k: row[k] for k in ("bytes", "sha256")}
        data = read_bounded(HERE / name, row["bytes"])
        require(pin(data) == wanted and
                git("show", declared["productSource"]["revision"] + ":" + original) == data,
                "fixture-digest-or-original-mismatch")
        values[row["label"]] = data
    return declared, values, pin(raw)


def fresh_receipt_dir(path, forbidden=()):
    out = path.resolve()
    require(not path.exists() and not out.is_relative_to(ROOT) and
            all(not out.is_relative_to(p.resolve()) and not p.resolve().is_relative_to(out)
                for p in forbidden), "fresh-external-receipt-directory")
    out.mkdir(parents=False)
    return out


def write_receipt(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False, allow_nan=False) + "\n")
