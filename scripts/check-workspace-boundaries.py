#!/usr/bin/env python3
"""Check declared Solace member edges, never infer product support from omissions."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
POLICY_PATH = "docs/architecture/decisions/workspace-boundaries.md"
FIXTURE_PATH = "tests/workspace/boundary-fixtures.json"
TEST_KIT = "packages/test-kit"

# FND-001 + reviewed additive MCP-001 amendment. Cross-language artifact
# composition is separate from actual Cargo and JS dependency declarations.
PRODUCTION = {
    "crates/solace-core": set(),
    "crates/solace-codec": {"crates/solace-core"},
    "crates/solace-wasm": {"crates/solace-core", "crates/solace-codec"},
    "crates/solace-native": {"crates/solace-core", "crates/solace-codec"},
    "crates/solace-sync": {"crates/solace-core", "crates/solace-codec"},
    "crates/solace-storage": {"crates/solace-core", "crates/solace-codec"},
    "crates/solace-server": {"crates/solace-storage", "crates/solace-sync"},
    "packages/sdk": set(),
    "packages/dom": {"packages/sdk"},
    "packages/react": {"packages/dom"},
    "packages/editor": {
        "packages/react", "packages/extensions", "packages/ui", "packages/icons",
    },
    "packages/extensions": {"packages/sdk"},
    "packages/mobile": {"packages/sdk"},
    TEST_KIT: set(),
    "packages/ui": set(),
    "packages/icons": set(),
    "packages/mcp": set(),
    "apps/web": {"packages/editor", "packages/sdk", "packages/ui", "packages/icons"},
    "apps/desktop": {"packages/editor", "packages/sdk", "packages/ui", "packages/icons"},
    "apps/mobile": {"packages/mobile", "packages/sdk"},
    "apps/playground": {"packages/sdk", "packages/dom", "packages/react", "packages/editor"},
}
ARTIFACTS = {
    "apps/web": {"crates/solace-wasm"},
    "apps/desktop": {"crates/solace-wasm"},
    "apps/mobile": {"crates/solace-native"},
    "apps/playground": {"crates/solace-wasm"},
}
OPTIONAL_ONLY = {("crates/solace-server", "crates/solace-sync")}
RUST_NAMES = {p.split("/")[-1]: p for p in PRODUCTION if p.startswith("crates/")}
TS_PREFIXES = ("packages/", "apps/")


def violation(code, source="", target="", detail=""):
    return {"code": code, "source": source, "target": target, "detail": detail}


def edge(source, target, kind, origin, optional=False):
    return {
        "source": source, "target": target, "kind": kind,
        "origin": origin, "optional": optional,
    }


def read_json(path):
    def unique_fields(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError(f"duplicate JSON property: {key}")
            result[key] = value
        return result

    def invalid_constant(value):
        raise ValueError(f"invalid JSON constant: {value}")

    with path.open(encoding="utf-8") as file:
        value = json.load(file, object_pairs_hook=unique_fields, parse_constant=invalid_constant)
    if not isinstance(value, dict):
        raise ValueError("expected JSON object")
    return value


def relative(root, path):
    try:
        return path.resolve().relative_to(root.resolve()).as_posix()
    except (OSError, ValueError):
        return None


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def policy_errors(root):
    """Refuse stale machine rules when the reviewed ADR member table changes."""
    text = (root / POLICY_PATH).read_text(encoding="utf-8")
    rows, artifacts, optional = {}, {}, set()
    token = re.compile(r"`((?:crates|packages|apps)/[^`]+)`(?:\s*\(([^)]+)\))?")
    for line in text.splitlines():
        match = re.fullmatch(r"\|\s*`((?:crates|packages|apps)/[^`]+)`\s*\|[^|]*\|([^|]*)\|", line)
        if not match:
            continue
        member, dependencies = match.groups()
        if member in rows:
            return [violation("policy-drift", member, "", "Duplicate member in reviewed policy.")]
        rows[member] = set()
        if dependencies.strip() == "None":
            continue
        if token.sub("", dependencies).replace(",", "").strip():
            return [violation("policy-drift", member, "", "Unrecognized dependency policy cell.")]
        for target, qualifier in token.findall(dependencies):
            if qualifier in {"browser binding artifact", "WebView binding artifact", "native binding artifact"}:
                artifacts.setdefault(member, set()).add(target)
            elif qualifier in {"", "optional"}:
                rows[member].add(target)
                if qualifier == "optional":
                    optional.add((member, target))
            else:
                return [violation("policy-drift", member, target, "Unrecognized dependency qualifier.")]
    if rows != PRODUCTION or artifacts != ARTIFACTS or optional != OPTIONAL_ONLY:
        return [violation("policy-drift", "", "", "Reviewed ADR member, artifact or optional edge rules differ.")]
    return []


def check_graph(members, edges):
    """Validate the closed graph independently of package-manager resolution."""
    present = set(members)
    problems = []
    for member in sorted(present - PRODUCTION.keys()):
        problems.append(violation("unknown-member", member, "", "Not an approved planned member."))
    if len(members) != len(present):
        problems.append(violation("duplicate-member", "", "", "Repeated member identity."))

    adjacency = {p: set() for p in present | {"."}}
    for item in edges:
        source, target, kind = item["source"], item["target"], item["kind"]
        detail = item.get("origin", "dependency")
        if source not in adjacency or target not in adjacency:
            problems.append(violation("missing-member", source, target, detail))
            continue
        # Keep every declared internal edge in cycle analysis, including
        # optional/conditional and development-only links.
        adjacency[source].add(target)
        if kind == "artifact":
            if target not in ARTIFACTS.get(source, set()):
                problems.append(violation("forbidden-artifact", source, target, detail))
            continue
        if kind not in {"production", "dev"}:
            problems.append(violation("unknown-edge-kind", source, target, detail))
            continue
        if target == TEST_KIT and kind == "production":
            problems.append(violation("production-test-kit", source, target, detail))
            continue
        allowed_test_kit = (
            kind == "dev" and target == TEST_KIT
            and (source == "." or source.startswith(TS_PREFIXES))
            and source != TEST_KIT
        )
        if target not in PRODUCTION.get(source, set()) and not allowed_test_kit:
            problems.append(violation("forbidden-edge", source, target, detail))
            continue
        if kind == "production" and (source, target) in OPTIONAL_ONLY and not item.get("optional"):
            problems.append(violation("optional-required", source, target, detail))

    visited = set()
    active = []
    active_set = set()
    reported = set()

    def visit(node):
        if node in visited:
            return
        active.append(node)
        active_set.add(node)
        for other in sorted(adjacency[node]):
            if other in active_set:
                path = tuple(active[active.index(other):] + [other])
                if path not in reported:
                    reported.add(path)
                    problems.append(violation("cycle", "", "", " -> ".join(path)))
            elif other not in visited:
                visit(other)
        active.pop()
        active_set.remove(node)
        visited.add(node)

    for member in sorted(adjacency):
        visit(member)
    return problems


def load_rust(root):
    members, edges, problems, manifests = [], [], [], {}
    for name in ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml"):
        path = root / name
        if path.is_file() and not path.is_symlink():
            manifests[name] = digest(path)
    try:
        result = subprocess.run(
            ["cargo", "metadata", "--no-deps", "--format-version", "1", "--locked", "--offline"],
            cwd=root, text=True, capture_output=True, timeout=60,
        )
        if result.returncode:
            problems.append(violation("cargo-metadata-failed", "Cargo.toml", "",
                                      f"Pinned cargo metadata exited {result.returncode}; run it directly for diagnostics."))
            return {"members": members, "edges": edges, "violations": problems,
                    "manifests": manifests, "complete": False}
        data = json.loads(result.stdout)
        if Path(data["workspace_root"]).resolve() != root.resolve():
            raise ValueError("Cargo workspace root differs")
        packages = {p["id"]: p for p in data["packages"]}
        actual = {}
        for identifier in data["workspace_members"]:
            package = packages[identifier]
            path = Path(package["manifest_path"])
            source = relative(root, path.parent)
            if source is None or path.is_symlink():
                problems.append(violation("external-member", "Cargo.toml", package["name"],
                                          "Workspace member is outside canonical repository paths."))
                continue
            members.append(source)
            if RUST_NAMES.get(package["name"]) != source:
                problems.append(violation("crate-identity-mismatch", source, package["name"],
                                          "Cargo package name/path is not an approved crate identity."))
            manifests[f"{source}/Cargo.toml"] = digest(path)
            actual[source] = package
        for path in sorted((root / "crates").glob("*/Cargo.toml")):
            candidate = relative(root, path.parent)
            if candidate is None or path.is_symlink():
                problems.append(violation("external-member", "crates", "", "Untrusted crate manifest path."))
            elif candidate not in actual:
                problems.append(violation("unregistered-crate", candidate, "",
                                          "Manifest exists but is not an actual Cargo workspace member."))
                manifests[f"{candidate}/Cargo.toml"] = digest(path)
        for source, package in actual.items():
            for dependency in package.get("dependencies", []):
                name = dependency["name"]
                named_target = RUST_NAMES.get(name)
                local_path = dependency.get("path")
                if local_path:
                    target = relative(root, Path(local_path))
                    if target is None:
                        problems.append(violation("unreviewed-path-dependency", source, name,
                                                  "Cargo path dependency escapes the repository."))
                        continue
                    if target not in actual:
                        problems.append(violation("unregistered-dependency", source, target,
                                                  "Local path is not an actual Cargo member."))
                        continue
                    if target != named_target:
                        problems.append(violation("crate-identity-mismatch", source, target,
                                                  "Cargo dependency name/path disagree."))
                    kind = "dev" if dependency.get("kind") == "dev" else "production"
                    origin = (
                        f"Cargo {dependency.get('kind') or 'normal'} dependency "
                        f"{dependency.get('rename') or name}; target={dependency.get('target') or 'all'}"
                    )
                    edges.append(edge(source, target, kind, origin, bool(dependency.get("optional"))))
                elif named_target is not None:
                    problems.append(violation("nonlocal-internal-spec", source, named_target,
                                              "A Solace crate dependency must use its actual local member."))
        return {"members": sorted(members), "edges": edges, "violations": problems,
                "manifests": manifests, "complete": True}
    except (OSError, TimeoutError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError):
        problems.append(violation("cargo-metadata-failed", "Cargo.toml", "",
                                  "Cargo metadata unavailable, timed out or invalid; no verified graph."))
        return {"members": members, "edges": edges, "violations": problems,
                "manifests": manifests, "complete": False}


def named_alias(spec):
    match = re.fullmatch(r"(@[^/@]+/[^@]+|[^@/]+)(?:@.*)?", spec)
    return match.group(1) if match else None


def load_typescript(root):
    members, edges, problems, manifests = [], [], [], {}
    documents = {}
    names = {}
    manifest_paths = [(".", root / "package.json")]
    for folder in ("packages", "apps"):
        for path in sorted((root / folder).glob("*/package.json")):
            member = relative(root, path.parent)
            if member is None or path.is_symlink() or member != f"{folder}/{path.parent.name}":
                problems.append(violation("external-member", folder, "", "Untrusted package manifest path."))
            else:
                members.append(member)
                manifest_paths.append((member, path))
    for member, path in manifest_paths:
        try:
            if path.is_symlink() or not path.is_file():
                raise ValueError("not a regular manifest")
            doc = read_json(path)
            name = doc.get("name")
            if not isinstance(name, str) or not name:
                raise ValueError("missing package name")
            if name in names:
                problems.append(violation("duplicate-package-name", member, names[name], name))
            else:
                names[name] = member
            documents[member] = doc
            manifests["package.json" if member == "." else f"{member}/package.json"] = digest(path)
        except (OSError, ValueError):
            problems.append(violation("invalid-package-manifest", member, "", "Cannot read a unique valid package manifest."))
    root_doc = documents.get(".", {})
    patterns = root_doc.get("workspaces")
    if not isinstance(patterns, list) or sorted(str(p) for p in patterns) != ["apps/*", "packages/*"]:
        problems.append(violation("workspace-patterns", ".", "", "Expected reviewed packages/* and apps/* globs."))
    lock = root / "bun.lock"
    if lock.is_file() and not lock.is_symlink():
        manifests["bun.lock"] = digest(lock)

    def resolve_dependency(source, dependency, spec, kind, origin, optional=False):
        key_target = names.get(dependency)
        target = None
        if spec.startswith("catalog:"):
            catalog_name = spec[len("catalog:"):]
            catalogs = root_doc.get("catalogs", {})
            catalog = root_doc.get("catalog", {}) if not catalog_name else (
                catalogs.get(catalog_name, {}) if isinstance(catalogs, dict) else {}
            )
            mapped = catalog.get(dependency) if isinstance(catalog, dict) else None
            if not isinstance(mapped, str) or mapped.startswith("catalog:"):
                problems.append(violation("unresolved-catalog", source, dependency, origin))
                return
            return resolve_dependency(source, dependency, mapped, kind, origin + " via catalog", optional)
        if spec.startswith(("file:", "link:")):
            raw = spec.split(":", 1)[1]
            base = root if source == "." else root / source
            target = relative(root, base / raw)
            if target is None or target not in documents and target not in RUST_NAMES.values():
                problems.append(violation("unresolved-local-dependency", source, target or dependency, origin))
                return
        elif spec.startswith("workspace:"):
            raw = spec[len("workspace:"):]
            if raw.startswith(("./", "../")):
                base = root if source == "." else root / source
                target = relative(root, base / raw)
                if target not in documents:
                    target = None
            else:
                # workspace:* and workspace:<range> use the dependency
                # name; explicit workspace:<package>@<range> may alias.
                alias = named_alias(raw)
                if alias in names and (alias != raw or alias != dependency):
                    target = names[alias]
                elif raw.startswith("@") or "@" in raw:
                    target = names.get(alias)
                else:
                    target = key_target
            if target is None:
                problems.append(violation("unresolved-workspace-dependency", source, dependency, origin))
                return
        elif spec.startswith("npm:"):
            alias = named_alias(spec[len("npm:"):])
            target = names.get(alias) or key_target
            if target is not None:
                problems.append(violation("nonlocal-internal-spec", source, target, origin))
        elif key_target is not None:
            target = key_target
            problems.append(violation("nonlocal-internal-spec", source, target,
                                      origin + "; use an explicit local workspace/member reference"))
        # Other registry/git dependencies are external to the internal
        # allowlist; their separate licensing/lock/source review remains.
        if target is not None:
            if key_target is not None and key_target != target:
                problems.append(violation("internal-name-shadowing", source, target, origin))
            edges.append(edge(source, target, kind, origin, optional))

    for source, doc in documents.items():
        for group in ("dependencies", "optionalDependencies", "peerDependencies", "devDependencies"):
            entries = doc.get(group, {})
            if not isinstance(entries, dict):
                problems.append(violation("invalid-dependency-group", source, "", group))
                continue
            for dependency, spec in entries.items():
                if not isinstance(spec, str):
                    problems.append(violation("invalid-dependency-spec", source, dependency, group))
                    continue
                resolve_dependency(
                    source, dependency, spec,
                    "dev" if group == "devDependencies" else "production",
                    f"package.json:{group}.{dependency}", group == "optionalDependencies",
                )
        for group in ("bundledDependencies", "bundleDependencies"):
            if group not in doc:
                continue
            bundled = doc[group]
            if isinstance(bundled, bool):
                # Boolean true includes production dependencies, which
                # were already inspected; false adds no dependency.
                continue
            if not isinstance(bundled, list) or not all(isinstance(n, str) for n in bundled):
                problems.append(violation("invalid-dependency-group", source, "", group))
                continue
            for dependency in bundled:
                target = names.get(dependency)
                if target is not None and not any(
                    e["source"] == source and e["target"] == target and e["kind"] == "production"
                    for e in edges
                ):
                    problems.append(violation("undeclared-bundled-dependency", source, target, group))
                    edges.append(edge(source, target, "production", group))
    complete = not any(v["code"] in {
        "invalid-package-manifest", "external-member", "duplicate-package-name", "workspace-patterns",
    } for v in problems)
    return {"members": sorted(members), "edges": edges, "violations": problems,
            "manifests": manifests, "complete": complete}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--fixture", help="check one original synthetic graph by case ID")
    args = parser.parse_args()
    try:
        problems = policy_errors(ROOT)
        manifests = {}
        if args.fixture:
            scenarios = read_json(ROOT / FIXTURE_PATH)["cases"]
            case = next((item for item in scenarios if item["id"] == args.fixture), None)
            if case is None:
                parser.error("unknown fixture case")
            members, edges = case["members"], case["edges"]
            complete = True
            mode = f"synthetic fixture {args.fixture}"
        else:
            rust, ts = load_rust(ROOT), load_typescript(ROOT)
            members = rust["members"] + ts["members"]
            edges = rust["edges"] + ts["edges"]
            problems += rust["violations"] + ts["violations"]
            manifests = rust["manifests"] | ts["manifests"]
            complete = rust["complete"] and ts["complete"]
            mode = "actual declared manifest graph"
        problems += check_graph(members, edges)
        report = {
            "mode": mode,
            "status": "Fail" if problems else "Pass",
            "inventoryComplete": complete,
            "presentMembers": sorted(set(members)),
            "plannedOmissions": sorted(PRODUCTION.keys() - set(members)) if complete else [],
            "edges": edges,
            "violations": problems,
            "manifestSha256": manifests,
            "policySourceSha256": digest(ROOT / POLICY_PATH),
            "checkerSha256": digest(Path(__file__)),
            "scope": "Manifest-declared internal edges only; not source-import, artifact, runtime or support qualification.",
        }
        print(json.dumps(report, indent=2, sort_keys=True))
        return 1 if problems else 0
    except (OSError, ValueError, KeyError, TypeError) as error:
        print(f"ERROR: workspace boundary input unavailable or invalid: {type(error).__name__}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
