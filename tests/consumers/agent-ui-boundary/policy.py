"""Finite no-agent qualification policy for an isolated installed web consumer."""
import hashlib
import json
from pathlib import Path, PurePosixPath


class BoundaryRefusal(ValueError):
    pass


def reject(code):
    raise BoundaryRefusal(code)


def admit_versions(root, expected):
    root=Path(root).resolve(strict=True)
    observed={}
    for name,version in expected.items():
        manifest=root/"node_modules"/name/"package.json"
        try:
            resolved=manifest.resolve(strict=True)
            if not resolved.is_relative_to(root) or not resolved.is_file():
                reject("version-manifest-escape")
            raw=resolved.read_bytes()
            if len(raw)>65536:
                reject("version-manifest-extent")
            row=json.loads(raw)
        except (OSError,ValueError) as error:
            if isinstance(error,BoundaryRefusal):raise
            reject("version-manifest-missing")
        if row.get("name")!=name or row.get("version")!=version:
            reject("version-mismatch:"+name)
        observed[name]={"version":version,"manifest":{"bytes":len(raw),"sha256":hashlib.sha256(raw).hexdigest()}}
    return observed


APPROVED_RUNTIME=frozenset({"solace-ui","@ui-sdk/core","@ui-sdk/react","react","react-dom","scheduler"})


def prohibited(spec):
    spec=spec.replace("\\","/")
    if spec.startswith("node_modules/"):
        spec=spec[len("node_modules/"):]
    if spec=="ai" or spec.startswith(("ai/","@ai-sdk/","@json-render/","@modelcontextprotocol/","solace-mcp","solace-sdk","solace-editor","solace-test-kit")):
        return True
    if spec in {
        "@ui-sdk/react/agent","@ui-sdk/core/agent",
        "@ui-sdk/react/observe","@ui-sdk/core/observe",
        "@ui-sdk/react/history","@ui-sdk/core/history",
        "@ui-sdk/react/dist/agent.js","@ui-sdk/react/dist/observe.js","@ui-sdk/react/dist/history.js",
        "@ui-sdk/core/dist/page/observe/observe.js",
    } or spec.startswith(("@ui-sdk/core/internal/","@ui-sdk/core/dist/page/agent/","@ui-sdk/core/dist/page/history/")):
        return True
    return False


def audit_graph(graph, emitted_imports, entry):
    """Reject actual forbidden package input or emitted import; do not execute negatives."""
    inputs=graph.get("inputs")
    outputs=graph.get("outputs")
    if not isinstance(inputs,dict) or not isinstance(outputs,dict) or entry not in inputs:
        reject("malformed-graph")
    observed=[]
    for path,record in inputs.items():
        if not isinstance(path,str) or PurePosixPath(path).is_absolute() or ".." in PurePosixPath(path).parts:
            reject("unapproved-graph-path")
        if prohibited(path):reject("forbidden-runtime-import")
        if path==entry:
            continue
        if not path.startswith("node_modules/"):reject("unapproved-graph-input")
        tail=path[len("node_modules/"):].split("/")
        name="/".join(tail[:2]) if tail[0].startswith("@") else tail[0]
        if name not in APPROVED_RUNTIME:reject("unexpected-runtime-package")
        observed.append(name)
    for record in [*inputs.values(),*outputs.values()]:
        for edge in record.get("imports",[]):
            if prohibited(edge.get("path","")) or prohibited(edge.get("original","")):
                reject("forbidden-runtime-import")
    for edge in emitted_imports:
        if prohibited(edge.get("path","")):reject("forbidden-runtime-import")
    if emitted_imports or any(edge.get("external") for value in outputs.values() for edge in value.get("imports",[])):
        reject("unexpected-external-runtime-import")
    return {"moduleCount":len(inputs),"packages":sorted(set(observed)),"outputs":sorted(outputs),
            "optionalEntriesPresent":False,
            "sharedObserveHelpers":[p for p in inputs if "/page/observe/" in p]}
