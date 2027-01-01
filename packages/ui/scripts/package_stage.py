"""Finite UI-015 external staged artifact policy.

The current version admits exactly nineteen accepted UI subpaths (including Tooltip and Menu). Adding
an accepted component requires a separately reviewed policy update and fresh
qualification; it never guesses a public entry from a source filename.
"""
import base64
import hashlib
import json
import posixpath
from pathlib import PurePosixPath

PACKAGE = "solace-ui"
VERSION = "0.0.0"
VENDOR = {"@ui-sdk/core": "0.1.0-beta.26", "@ui-sdk/react": "0.1.0-beta.26"}
PEER = {"react": "19.3.1"}
DEV = {"@types/react": "19.3.4", "@types/react-dom": "19.3.0",
       "react": "19.3.1", "react-dom": "19.3.1"}
# Keys are PUBLIC names, not an inferred source glob.
HISTORICAL_ENTRIES = {
    "tokens": ("tokens.ts", ("tokens.d.ts", "token-data.d.ts"),
               ("tokens.ts", "token-data.ts"), ()),
    "theme": ("ThemeProvider.tsx", ("ThemeProvider.d.ts",),
              ("ThemeProvider.tsx",), ("react", "react/jsx-runtime")),
    "buttons": ("buttons.tsx", ("buttons.d.ts", "Button.d.ts", "IconButton.d.ts"),
                ("buttons.tsx", "Button.tsx", "IconButton.tsx"),
                ("react/jsx-runtime", "@ui-sdk/react/button")),
    "selection-controls": ("selection-controls.tsx", ("selection-controls.d.ts", "Checkbox.d.ts",
                             "ToggleButton.d.ts", "selection-control.d.ts"),
                            ("selection-controls.tsx", "Checkbox.tsx", "ToggleButton.tsx", "selection-control.tsx"),
                            ("react/jsx-runtime", "@ui-sdk/react/checkbox", "@ui-sdk/react/toggle")),
    "status": ("status.tsx", ("status.d.ts", "StatusMessage.d.ts", "NotificationRegion.d.ts", "notification-state.d.ts"),
               ("status.tsx", "StatusMessage.tsx", "NotificationRegion.tsx", "notification-state.ts"),
               ("react", "react/jsx-runtime")),
    "dialog": ("Dialog.tsx", ("Dialog.d.ts",), ("Dialog.tsx",),
               ("react", "react/jsx-runtime", "@ui-sdk/react/dialog", "@ui-sdk/react/alert-dialog")),
    "popover": ("Popover.tsx", ("Popover.d.ts",), ("Popover.tsx",),
                ("react", "react/jsx-runtime", "@ui-sdk/react/popover")),
    "toolbar": ("Toolbar.tsx", ("Toolbar.d.ts", "selection-control.d.ts"),
                ("Toolbar.tsx", "selection-control.tsx"), ("react", "react/jsx-runtime", "@ui-sdk/react/toolbar")),
}
HISTORICAL_CSS = ("theme.css", "buttons.css", "selection-controls.css", "status.css",
       "dialog.css", "popover.css", "toolbar.css")
# Explicitly separate the old accepted 15-role proof from the new finite
# owner policy. Historical helpers are only used by historical policy tests.
TOOLTIP_ENTRIES = HISTORICAL_ENTRIES | {
    "tooltip": ("Tooltip.tsx", ("Tooltip.d.ts",), ("Tooltip.tsx",),
                ("react", "react/jsx-runtime", "@ui-sdk/react/tooltip")),
}
TOOLTIP_CSS = HISTORICAL_CSS + ("tooltip.css",)
ENTRIES = TOOLTIP_ENTRIES | {
    "menu": ("Menu.tsx", ("Menu.d.ts", "MenuItem.d.ts"), ("Menu.tsx", "MenuItem.tsx"),
             ("react", "react/jsx-runtime", "@ui-sdk/react/menu")),
}
CSS = TOOLTIP_CSS + ("menu.css",)
def source_exports(entries, styles):
    return {"./"+name:"./src/"+row[0] for name,row in entries.items()} | {
            "./"+name:"./src/"+name for name in styles}
SOURCE_EXPORTS = source_exports(ENTRIES,CSS)
HISTORICAL_SOURCE_EXPORTS = source_exports(HISTORICAL_ENTRIES,HISTORICAL_CSS)
TOOLTIP_SOURCE_EXPORTS = source_exports(TOOLTIP_ENTRIES,TOOLTIP_CSS)


class Refusal(ValueError):
    """Finite staged-packaging qualification refusal, not an engine diagnostic."""


def require(ok, code):
    if not ok:
        raise Refusal(code)


def _admit_source_manifest(manifest, expected):
    require(isinstance(manifest, dict) and manifest.get("name") == PACKAGE
            and manifest.get("version") == VERSION and manifest.get("private") is True
            and manifest.get("type") == "module", "source-package-identity")
    require(manifest.get("exports") == expected, "unreviewed-source-export")
    require(manifest.get("dependencies") == VENDOR and manifest.get("peerDependencies") == PEER
            and manifest.get("devDependencies") == DEV, "unreviewed-dependency")
    require(set(manifest) == {"name","version","private","type","exports","scripts",
                             "peerDependencies","devDependencies","dependencies"}, "unreviewed-manifest-role")
    # Return only admitted immutable scalar roles: never copy script bodies.
    return PACKAGE, VERSION


def admit_source_manifest(manifest):
    return _admit_source_manifest(manifest,SOURCE_EXPORTS)

def admit_historical_source_manifest(manifest):
    return _admit_source_manifest(manifest,HISTORICAL_SOURCE_EXPORTS)

def admit_tooltip_source_manifest(manifest):
    return _admit_source_manifest(manifest,TOOLTIP_SOURCE_EXPORTS)

def _artifact_manifest(admitted,entries,styles):
    require(admitted == (PACKAGE, VERSION), "source-not-admitted")
    exports, files = {}, []
    for name, (entry, declarations, _, _) in entries.items():
        stem = PurePosixPath(entry).stem
        base = "dist/" + name + "/"
        exports["./" + name] = {"types": "./" + base + stem + ".d.ts",
                              "import": "./" + base + stem + ".js",
                              "default": "./" + base + stem + ".js"}
        files.extend([base + stem + ".js", *(base + d for d in declarations)])
    for name in styles:
        style = "dist/css/" + name
        exports["./" + name] = {"types": "./" + style + ".d.ts",
                                 "import": "./" + style, "default": "./" + style}
        files.extend([style,style+".d.ts"])
    require(len(files) == len(set(files)), "duplicate-artifact-role")
    return {"name": PACKAGE, "version": VERSION, "private": True, "type": "module",
            "exports": exports, "files": sorted(files), "peerDependencies": dict(PEER),
            "dependencies": dict(VENDOR)}


def artifact_manifest(admitted):
    return _artifact_manifest(admitted,ENTRIES,CSS)

def historical_artifact_manifest(admitted):
    return _artifact_manifest(admitted,HISTORICAL_ENTRIES,HISTORICAL_CSS)


def tooltip_artifact_manifest(admitted):
    return _artifact_manifest(admitted,TOOLTIP_ENTRIES,TOOLTIP_CSS)

def pin(raw):
    return {"bytes": len(raw), "sha256": hashlib.sha256(raw).hexdigest()}


def expected_installed(files, raw):
    require(".bun-tag" not in files and isinstance(raw, bytes) and raw, "installer-metadata")
    return {**files, ".bun-tag": b"sha512-" + base64.b64encode(hashlib.sha512(raw).digest())}


def canonical_input(path):
    require(isinstance(path, str) and path and "\\" not in path
            and not path.startswith("/") and not path.startswith("./")
            and not any(part in ("", ".", "..") for part in path.split("/")),
            "noncanonical-module-path")
    return path


def forbid(path):
    parts = path.split("/")
    return (any(p in {"solace-sdk", "solace-wasm", "solace-core", "solace-native", "solace-editor",
                      "solace-test-kit", "solace-workspace", "solace-codec"} for p in parts)
            or any(token in "/" + path for token in ("/packages/sdk/", "/packages/test-kit/",
                                                      "/packages/editor/", "/crates/", "/apps/")))


def _meta(meta):
    require(isinstance(meta, dict) and set(meta) == {"inputs","outputs"}
            and isinstance(meta["inputs"], dict) and isinstance(meta["outputs"], dict)
            and 0 < len(meta["inputs"]) <= 4096 and 0 < len(meta["outputs"]) <= 8,
            "compiler-graph-shape")
    for path,row in meta["inputs"].items():
        require(not forbid(path), "forbidden-engine-workspace-testkit-input")
        canonical_input(path)
        require(isinstance(row,dict) and isinstance(row.get("imports"),list),"compiler-input-shape")
        for item in row["imports"]:
            require(isinstance(item,dict) and isinstance(item.get("path"),str)
                    and not forbid(item["path"]),"forbidden-engine-workspace-testkit-import")
    for data in meta["outputs"].values():
        require(isinstance(data, dict) and isinstance(data.get("imports"), list)
                and isinstance(data.get("inputs"), dict), "compiler-output-shape")
        require(set(data["inputs"]) <= set(meta["inputs"]), "unbound-output-input")
        for item in data["imports"]:
            require(isinstance(item, dict) and isinstance(item.get("path"), str)
                    and not forbid(item["path"]), "forbidden-engine-workspace-testkit-import")
    return meta["inputs"], meta["outputs"]


def audit_producer(meta, name, emitted_imports=()):
    require(name in ENTRIES, "unknown-producer-entry")
    inputs, outputs = _meta(meta)
    _, _, names, allowable = ENTRIES[name]
    expected = {"packages/ui/src/" + p for p in names}
    require(set(inputs) == expected, "unexpected-producer-input")
    require(len(outputs) == 1, "unexpected-producer-output")
    path, output = next(iter(outputs.items()))
    require(path.endswith(".js"), "unexpected-producer-output")
    # Compiler entry identity is a stronger condition than basename alone.
    require(output.get("entryPoint") == "packages/ui/src/" + ENTRIES[name][0], "wrong-producer-entry")
    external_inputs=set()
    for input_name, row in inputs.items():
        for item in row["imports"]:
            target=item["path"]
            if target in expected:
                require(item.get("external") is not True,"internal-producer-external-edge")
            else:
                require(target in allowable and item.get("external") is True,"unexpected-producer-import")
                external_inputs.add(target)
    require(external_inputs==set(allowable),"missing-producer-external-input-edge")
    output_report=[]
    for item in output["imports"]:
        require(item.get("external") is True and item["path"] in allowable,"unexpected-producer-import")
        output_report.append(item["path"])
    # Bun 1.5 actual metafile outputs can omit external edges retained in
    # actual JS. Independently scan the emitted bytes with pinned Bun,
    # compare the exact set, and retain both actual observations.
    emitted=list(emitted_imports)
    require(all(isinstance(row,dict) and row.get("kind")=="import-statement"
                and row.get("path") in allowable for row in emitted)
            and {r["path"] for r in emitted}==set(allowable),"actual-emitted-producer-import-drift")
    return {"inputs": sorted(inputs), "output": path, "externalInputImports": sorted(external_inputs),
            "reportedOutputExternalImports": sorted(set(output_report)), "emittedImports": emitted}


def audit_consumer(meta, role, verified_core_files=()):
    inputs, outputs = _meta(meta)
    package_prefix = "node_modules/solace-ui/"
    token_paths = {"tokens.mjs", package_prefix + "dist/tokens/tokens.js"}
    selected = {"host.tsx", package_prefix + "dist/theme/ThemeProvider.js",
                package_prefix + "dist/buttons/buttons.js", package_prefix + "dist/css/theme.css",
                package_prefix + "dist/css/buttons.css"}
    tooltip_selected = {"tooltip-host.tsx", package_prefix + "dist/theme/ThemeProvider.js",
                       package_prefix + "dist/tooltip/Tooltip.js", package_prefix + "dist/css/theme.css",
                       package_prefix + "dist/css/tooltip.css"}
    menu_selected = {"menu-host.tsx", package_prefix + "dist/theme/ThemeProvider.js",
                     package_prefix + "dist/menu/Menu.js", package_prefix + "dist/css/theme.css",
                     package_prefix + "dist/css/menu.css"}
    permitted_deps = ("node_modules/react/", "node_modules/react-dom/", "node_modules/scheduler/",
                      "node_modules/@ui-sdk/core/", "node_modules/@ui-sdk/react/")
    require(role in {"tokens","host","tooltip-host","menu-host"}, "unknown-consumer-role")
    if role == "tokens":
        require(set(inputs) == token_paths, "unexpected-token-consumer-input")
        require(len(outputs) == 1 and next(iter(outputs)).endswith(".js"), "unexpected-token-output")
    else:
        selected = {"host":selected,"tooltip-host":tooltip_selected,"menu-host":menu_selected}[role]
        require(selected <= set(inputs), "missing-selected-consumer-input")
        require(all(p in selected or p.startswith(permitted_deps) for p in inputs),
                "unexpected-host-consumer-input")
        require({PurePosixPath(p).suffix for p in outputs} == {".js",".css"} and len(outputs) == 2,
                "unexpected-host-output")
    pruned=[]
    verified=set(verified_core_files)
    core_prefix="node_modules/@ui-sdk/core/dist/"
    contributions={p for data in outputs.values() for p in data["inputs"]}
    for path, data in inputs.items():
        for item in data["imports"]:
            target=item["path"]
            if target in inputs:
                continue
            original=item.get("original")
            # Bun 1.5 may retain source-only relative import edges to an
            # actual same-package tree-shaken core file. Do not generalize
            # to data-token, other vendor, CSS, workspace or external edges.
            require(role in {"host","tooltip-host","menu-host"} and path.startswith(core_prefix) and target.startswith(core_prefix)
                    and path.endswith(".js") and target.endswith(".js")
                    and path in verified and target in verified and target not in contributions
                    and item.get("kind")=="import-statement" and item.get("external") is not True
                    and isinstance(original,str) and original.startswith(("./","../"))
                    and posixpath.normpath(posixpath.join(posixpath.dirname(path),original))==target,
                    "unexpected-consumer-import")
            canonical_input(target)
            pruned.append({"source":path,"target":target,"original":original})
    for path, data in outputs.items():
        # Browser executable/stylesheet must have no unbound imports. A CSS
        # sidecar is explicit, not an accidental implicit dependency.
        require(not data["imports"], "unexpected-consumer-output-import")
    return {"inputs": sorted(inputs), "outputs": sorted(outputs),"prunedVendorEdges":pruned}


def manifest_bytes(manifest):
    return (json.dumps(manifest, indent=2) + "\n").encode("utf-8")


REGISTRY = frozenset({"@types/react","@types/react-dom","@ui-sdk/core","@ui-sdk/react",
                      "csstype","react","react-dom","scheduler"})


def project_external_lock(accepted, manifest, tar=None):
    """Project already accepted rows; this is not a resolver observation."""
    require(accepted.get("lockfileVersion")==2 and accepted.get("configVersion")==1
            and REGISTRY <= set(accepted.get("packages",{})), "accepted-lock-records")
    deps=VENDOR|{"react":DEV["react"],"react-dom":DEV["react-dom"]}
    if tar is not None:
        require(isinstance(tar,bytes) and tar,"actual-local-tar-required")
        deps={PACKAGE:"file:../pack-one/solace-ui-0.0.0.tgz","react":DEV["react"],"react-dom":DEV["react-dom"]}
    require(isinstance(manifest,dict) and isinstance(manifest.get("name"),str)
            and manifest.get("dependencies")==deps
            and manifest.get("devDependencies")=={"@types/react":DEV["@types/react"],
                                                  "@types/react-dom":DEV["@types/react-dom"]},
            "unreviewed-external-compiler-or-host-dependencies")
    rows={name:accepted["packages"][name] for name in sorted(REGISTRY)}
    require(all(isinstance(row,list) and len(row)==4 and isinstance(row[-1],str)
                and row[-1].startswith("sha512-") for row in rows.values()),"accepted-registry-integrity")
    if tar is not None:
        rows[PACKAGE]=[PACKAGE+"@../pack-one/solace-ui-0.0.0.tgz",
                       {"dependencies":dict(VENDOR),"peerDependencies":dict(PEER)},
                       "sha512-"+base64.b64encode(hashlib.sha512(tar).digest()).decode("ascii")]
    return {"lockfileVersion":2,"configVersion":1,
            "workspaces":{"":{k:manifest[k] for k in ("name","dependencies","devDependencies")}},
            "packages":rows}


def exact_projected_lock_bytes(projection, accepted_raw):
    """Preserve all eight accepted full raw registry rows, not just SRI."""
    text=accepted_raw.decode("utf-8",errors="strict")
    header=json.dumps({k:v for k,v in projection.items() if k!="packages"},indent=2)
    require(header.endswith("\n}"),"projection-header")
    lines=[header[:-2]+",", '  "packages": {']
    for name,row in sorted(projection["packages"].items()):
        prefix="    "+json.dumps(name)+": "
        if name in REGISTRY:
            candidates=[line for line in text.splitlines() if line.startswith(prefix)]
            require(len(candidates)==1 and candidates[0].endswith(",")
                    and json.loads(candidates[0][len(prefix):-1])==row,"exact-accepted-lock-row:"+name)
            lines.append(candidates[0])
        else:
            require(name==PACKAGE,"unreviewed-local-lock-row")
            lines.append(prefix+json.dumps(row,ensure_ascii=True)+",")
    lines.extend(["  }","}"])
    return ("\n".join(lines)+"\n").encode("utf-8")
