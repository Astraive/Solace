"""Local qualification package helpers; no distributable product entry or runtime claim."""
from __future__ import annotations
import hashlib
import base64
import importlib.util
import json
from pathlib import Path, PurePosixPath
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[3]
SPEC = importlib.util.spec_from_file_location("artifact_verifier", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
V = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(V)
PRODUCER_REVISION = "e43d980d8a05007ebe9092ec4a4c1a9841c0880d"
PRODUCER_TREE = "1d190aaaf2e913e652cccf28f121e245867916a2"
SCOPE = "wasm007-explicit-exchange-v1"
PACKAGE_NAME = "solace-wasm-local-fixture"
ARTIFACTS = {
    "solace-bootstrap.mjs", "solace-bootstrap.d.mts", "artifact-manifest.json",
    "generated/solace_wasm.js", "generated/solace_wasm.d.ts",
    "generated/solace_wasm_bg.wasm", "generated/solace_wasm_bg.wasm.d.ts",
}
META = {
    "name": PACKAGE_NAME, "version": "0.0.0", "private": True, "type": "module",
    "exports": {".": {"types": "./dist/solace-bootstrap.d.mts", "import": "./dist/solace-bootstrap.mjs"}},
    "files": ["dist"],
}
WASM_FILE = "dist/generated/solace_wasm_bg.wasm"
MAX_PACKAGE_BYTES = 16 * 1024 * 1024
CONSUMER_PATHS = {
    "tests/browser/wasm/packaged-consumer-support.py",
    "tests/browser/wasm/test-packaged-consumer.py",
    "tests/browser/wasm/run-packaged-consumer-browser.py",
    "tests/browser/wasm/packaged-consumer-fixture.mjs",
    "tests/browser/wasm/packaged-consumer.test.ts",
    "tests/browser/wasm/packaged-consumer-resolver.mjs",
    "tests/browser/wasm/packaged-consumer-types.ts",
    "tests/fixtures/wasm/packaged-consumer-v1/fixture-v1.json",
    "tests/fixtures/wasm/packaged-consumer-v1/qualification-v1.json",
    "docs/guides/packaged-wasm-consumer.md",
}


class Refusal(ValueError):
    """Finite local qualification refusal, not a native/bridge diagnostic."""


def require(condition, code):
    if not condition:
        raise Refusal(code)


def pin(raw: bytes) -> dict:
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def read_exact(path: Path, maximum: int) -> bytes:
    require(not path.is_symlink() and path.is_file() and path.stat().st_size <= maximum, "package-path")
    with path.open("rb") as stream:
        raw = stream.read(maximum + 1)
    require(len(raw) <= maximum, "package-extent")
    return raw


def parents(files):
    return {
        str(p) for f in files for p in PurePosixPath(f).parents if p != PurePosixPath(".")
    }


def expected_package(artifacts: dict[str, bytes]) -> dict[str, bytes]:
    require(set(artifacts) == ARTIFACTS and all(isinstance(v, bytes) and v for v in artifacts.values()),
            "package-artifact-inventory")
    require(sum(map(len, artifacts.values())) <= MAX_PACKAGE_BYTES, "package-extent")
    return {"package.json": (json.dumps(META, indent=2) + "\n").encode(),
            **{"dist/" + name: raw for name, raw in artifacts.items()}}


def expected_installed(files: dict[str, bytes], tar: bytes) -> dict[str, bytes]:
    # Bun 1.5 writes the exact tarball SRI to a regular .bun-tag at install
    # time. It is not an archive member or a served package artifact.
    require(".bun-tag" not in files and isinstance(tar, bytes) and tar, "installer-metadata")
    return {**files, ".bun-tag": b"sha512-" + base64.b64encode(hashlib.sha512(tar).digest())}

def stage_package(root: Path, files: dict[str, bytes]) -> None:
    require(not root.exists() and not root.is_symlink(), "fresh-package-directory")
    # All relative file names come only from the fixed internal inventory.
    require(set(files) == {"package.json"} | {"dist/" + name for name in ARTIFACTS}, "package-file-inventory")
    root.mkdir()
    for rel, raw in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(raw)
    verify_tree(root, files)


def verify_tree(root: Path, expected: dict[str, bytes]) -> dict:
    require(root.is_dir() and not root.is_symlink(), "package-path")
    observed = {}
    directories = set()
    for path in root.rglob("*"):
        require(not path.is_symlink() and path.resolve().is_relative_to(root.resolve()), "package-path")
        rel = path.relative_to(root).as_posix()
        if path.is_dir():
            directories.add(rel)
            continue
        require(path.is_file(), "package-path")
        require(rel in expected, "package-file-inventory")
        raw = read_exact(path, len(expected[rel]))
        require(raw == expected[rel], "package-file-identity")
        observed[rel] = pin(raw)
    require(set(observed) == set(expected) and directories == parents(expected), "package-file-inventory")
    return observed


def verify_tarball(path: Path, expected: dict[str, bytes]) -> dict:
    read_exact(path, MAX_PACKAGE_BYTES)
    observed = {}
    seen = set()
    dirs = {"package"} | {"package/" + name for name in parents(expected)}
    try:
        with tarfile.open(path, "r:gz") as archive:
            for entry in archive:
                name = entry.name
                require(name not in seen, "tar-member-inventory")
                seen.add(name)
                if entry.isdir():
                    require(name in dirs and entry.size == 0, "tar-member-inventory")
                    continue
                require(entry.isreg() and name.startswith("package/") and name[8:] in expected, "tar-member-inventory")
                relative = name[8:]
                require(entry.size == len(expected[relative]), "tar-member-identity")
                stream = archive.extractfile(entry)
                require(stream is not None, "tar-member-identity")
                raw = stream.read(entry.size + 1)
                require(raw == expected[relative], "tar-member-identity")
                observed[relative] = pin(raw)
    except (tarfile.TarError, OSError):
        raise Refusal("invalid-package-tar") from None
    require(set(observed) == set(expected), "tar-member-inventory")
    return observed


def git(root: Path, *args: str) -> str:
    try:
        return subprocess.check_output(["git", *args], cwd=root, text=True, stderr=subprocess.DEVNULL).strip()
    except (OSError, subprocess.CalledProcessError):
        raise Refusal("source-unavailable") from None


def source_state(root: Path) -> dict:
    require(Path(git(root, "rev-parse", "--show-toplevel")).resolve() == root.resolve() and
            not git(root, "status", "--porcelain=v1", "--untracked-files=all"), "dirty-or-wrong-source")
    return {"sourceRevision": git(root, "rev-parse", "HEAD"), "sourceTree": git(root, "rev-parse", "HEAD^{tree}"),
            "cargoLockSha256": pin(read_exact(root / "Cargo.lock", 131072))["sha256"],
            "bunLockSha256": pin(read_exact(root / "bun.lock", 131072))["sha256"],
            "rustToolchainConfigSha256": pin(read_exact(root / "rust-toolchain.toml", 8192))["sha256"]}


def admit_changes(paths: list[str]) -> None:
    require(all(path in CONSUMER_PATHS for path in paths), "producer-source-changed")


def admitted_sources(producer: Path, consumer: Path) -> tuple[dict, dict]:
    actual = source_state(producer)
    later = source_state(consumer)
    require(actual["sourceRevision"] == PRODUCER_REVISION and actual["sourceTree"] == PRODUCER_TREE,
            "producer-source-identity")
    require(git(consumer, "rev-parse", PRODUCER_REVISION + "^{tree}") == PRODUCER_TREE and
            git(consumer, "merge-base", "--is-ancestor", PRODUCER_REVISION, later["sourceRevision"]) == "",
            "consumer-source-identity")
    admit_changes(git(consumer, "diff", "--name-only", PRODUCER_REVISION, later["sourceRevision"]).splitlines())
    require(all(actual[k] == later[k] for k in ("cargoLockSha256", "bunLockSha256", "rustToolchainConfigSha256")),
            "producer-lock-changed")
    return actual, later


def verified_artifact(build: Path, source: dict) -> tuple[dict, dict, dict[str, bytes]]:
    approved_path = build / "approved-build-candidate.json"
    dist = build / "dist"
    plan = V.plan_for_scope(SCOPE)
    proof = V.verify(dist, approved_path, plan)
    approved_raw = V.bounded_file(approved_path, V.MAX_METADATA * 2)
    approved = V.exact_json(approved_raw, V.MAX_METADATA * 2)
    manifest = approved["manifest"]
    require(proof["status"] == "Pass" and all(manifest["buildInputs"][k] == value for k, value in source.items()),
            "artifact-source-identity")
    artifacts = {r["path"]: V.bounded_file(V.safe_file(dist, r["path"]), r["sizeBytes"]) for r in manifest["artifacts"]}
    artifacts["artifact-manifest.json"] = V.bounded_file(V.safe_file(dist, "artifact-manifest.json"), approved["manifestSizeBytes"])
    require(set(artifacts) == ARTIFACTS, "package-artifact-inventory")
    template = read_exact(ROOT / "crates/solace-wasm/browser/bootstrap.mjs", 262144).decode()
    require(all(template.count(token) == 1 for token in ("__SOLACE_BUILD_PAIR__", "__SOLACE_SOURCE_REVISION__", "__SOLACE_HANDLE_PROFILE__")),
            "wrapper-source-identity")
    wrapper = template.replace("__SOLACE_BUILD_PAIR__", proof["buildPairId"]).replace(
        "__SOLACE_SOURCE_REVISION__", source["sourceRevision"]).replace("__SOLACE_HANDLE_PROFILE__", "exchange").encode()
    require(artifacts["solace-bootstrap.mjs"] == wrapper and artifacts["solace-bootstrap.d.mts"] ==
            read_exact(ROOT / "crates/solace-wasm/browser/exchange.d.mts", 131072), "wrapper-source-identity")
    for rel in ("generated/solace_wasm.js", "generated/solace_wasm.d.ts"):
        require(not any(symbol in artifacts[rel] for symbol in (b"run_sealed_parity_fixture_v1",
            b"solace_parity_fixture_build_metadata", b"solace_boundary_cost_measurements_v1",
            b"solace_boundary_cost_registry", b"solace_boundary_cost_build_metadata")), "artifact-feature-scope")
    producer_raw = read_exact(build / "browser-build-receipt.json", 131072)
    producer = json.loads(producer_raw)
    require(producer["status"] == "Pass" and producer["browserRuntimeStatus"] == "Not run" and
            producer["sourceRevision"] == source["sourceRevision"] and producer["sourceTree"] == source["sourceTree"] and
            producer["buildPairId"] == proof["buildPairId"] and producer["manifestSha256"] == proof["manifestSha256"] and
            producer["expectedRecordSha256"] == pin(approved_raw)["sha256"], "producer-artifact-identity")
    rows = producer["artifacts"]
    require(len(rows) == 8 and len({r["path"] for r in rows}) == 8 and
            {r["kind"] for r in rows} == {r["kind"] for r in manifest["artifacts"]} | {"artifact-manifest", "raw-rust-wasm"},
            "producer-artifact-inventory")
    expected_rows = {r["kind"]: "dist/" + r["path"] for r in manifest["artifacts"]}
    expected_rows.update({"artifact-manifest": "dist/artifact-manifest.json", "raw-rust-wasm": "producer/raw-solace-wasm.wasm"})
    require({r["kind"]: r["path"] for r in rows} == expected_rows, "producer-artifact-path")
    require(len(producer["steps"]) == 2 and {r["log"] for r in producer["steps"]} == {"cargo-build.log", "wasm-bindgen.log"},
            "producer-step-inventory")
    for step in producer["steps"]:
        log = read_exact(build / step["log"], 4 * 1024 * 1024)
        require(step["exitCode"] == 0 and pin(log)["sha256"] == step["logSha256"], "producer-step-identity")
    for row in rows:
        rel = row["path"]
        path = build / rel
        require(not path.is_symlink() and path.resolve().is_relative_to(build.resolve()), "producer-artifact-path")
        raw = read_exact(path, min(row["sizeBytes"], MAX_PACKAGE_BYTES))
        require(pin(raw) == {"bytes": row["sizeBytes"], "sha256": row["sha256"]}, "producer-artifact-identity")
        if rel.startswith("dist/"):
            require(artifacts.get(rel[5:]) == raw, "producer-artifact-identity")
    return approved, {**source, "scope": SCOPE, "buildPairId": proof["buildPairId"],
        "manifestSha256": proof["manifestSha256"], "approvedRecordSha256": pin(approved_raw)["sha256"],
        "producerReceipt": pin(producer_raw), "producerArtifactRows": rows}, artifacts
