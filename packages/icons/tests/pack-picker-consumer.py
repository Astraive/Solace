#!/usr/bin/env python3
"""Test-only local Bun bundle and pack of two individually selected originals.

No source package registration, published export, framework or root lock
mutation. The actual eager comparison is a disposable calibration, never
an alternative product artifact.
"""
import argparse
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import subprocess
import tarfile

ROOT = Path(__file__).resolve().parents[1]
REPO = ROOT.parents[1]
NAMES = ("paragraph", "heading", "list-bulleted", "list-numbered", "quote", "code-block", "table", "image")
SELECTED = ("paragraph", "quote")


def require(value, reason):
    if not value:
        raise ValueError(reason)


def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def bounded(path, limit=1048576):
    require(path.is_file() and not path.is_symlink(), "missing-regular-fixture-file")
    with path.open("rb") as stream:
        data = stream.read(limit + 1)
    require(len(data) <= limit, "fixture-file-extent")
    return data


def normalized_paths(mapping):
    require(isinstance(mapping, dict), "bundle-graph-shape")
    result = set()
    for path in mapping:
        require(isinstance(path, str), "bundle-graph-path")
        key = path.removeprefix("./")
        require(key and all(p not in ("", ".", "..") for p in key.split("/")) and "\\" not in key,
                "bundle-graph-path")
        require(key not in result, "bundle-graph-duplicate")
        result.add(key)
    return result


def audit_selection(meta, actual, selected, originals):
    wanted = set(selected)
    require(wanted and wanted <= originals.keys() and len(wanted) == len(selected), "selected-source-set")
    expected = {"consumer.ts"} | {f"glyphs/{name}.svg" for name in wanted}
    top = normalized_paths(meta["inputs"])
    outputs = meta["outputs"]
    # Bun 1.5 reports the outfile basename relative to the output directory.
    # The physical dist/index.js is verified separately against the tar member.
    require(normalized_paths(outputs) == {"index.js"}, "unexpected-bundle-output")
    output = next(iter(outputs.values()))
    observed = normalized_paths(output["inputs"])
    require(output["imports"] == [], "external-import-in-output")
    require(not ((top | observed) - expected), "unused-source-in-output")
    require(top == observed == expected, "missing-selected-source-in-output")
    require(isinstance(actual, list) and all(isinstance(row, list) and len(row) == 2 and
            isinstance(row[0], str) and isinstance(row[1], str) for row in actual), "selected-runtime-shape")
    actual_names = [row[0] for row in actual]
    require(not (set(actual_names) - wanted), "unused-source-in-output")
    require(actual_names == list(selected), "selected-runtime-order")
    require(all(value.encode("utf-8") == originals[name] for name, value in actual),
            "selected-source-byte-mismatch")
    return {"selectedSources": list(selected), "extraSources": []}


def clean_source():
    def git(*args):
        return subprocess.check_output(["git", *args], cwd=REPO, timeout=10).decode().strip()
    require(not git("status","--porcelain"), "dirty-source")
    return {"revision": git("rev-parse","HEAD"), "tree": git("rev-parse","HEAD^{tree}"),
            "bunLock":pin(bounded(REPO/"bun.lock"))}


def admitted(bun):
    spec = importlib.util.spec_from_file_location("shared_visual_board", ROOT/"tests/render-glyph-board.py")
    board = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(board)
    suite, sources, inputs = board.load_suite(ROOT/"tests/visual/block-picker.json", bun)
    require(tuple(x["concept"] for x in suite["entries"]) == NAMES, "picker-source-order")
    return sources, inputs


def run(command, cwd, env, logs, label):
    result = subprocess.run(command, cwd=cwd, env=env, capture_output=True, timeout=45)
    (logs/(label+".stdout")).write_bytes(result.stdout)
    (logs/(label+".stderr")).write_bytes(result.stderr)
    require(result.returncode == 0, label+"-failed")
    return result.stdout, {"step":label,"exitCode":result.returncode,
                            "stdout":pin(result.stdout),"stderr":pin(result.stderr)}


def archive_contents(path, built):
    archive = bounded(path)
    with tarfile.open(path, mode="r:gz") as tar:
        members = tar.getmembers()
        names = [m.name for m in members]
        require(len(names) == len(set(names)), "duplicate-pack-member")
        require(all(m.isfile() or (m.isdir() and m.name in ("package","package/dist")) for m in members),
                "unexpected-pack-member-type")
        files = {m.name:m for m in members if m.isfile()}
        require(set(files) == {"package/package.json","package/dist/index.js"}, "unexpected-pack-file-inventory")
        actual = {}
        for name,m in files.items():
            require(0 < m.size <= 1048576, "pack-member-extent")
            with tar.extractfile(m) as stream:
                content = stream.read(m.size+1)
            require(len(content) == m.size, "pack-member-extent")
            actual[name] = content
    require(actual["package/dist/index.js"] == built, "packed-bundle-byte-mismatch")
    manifest = json.loads(actual["package/package.json"])
    require(manifest.get("name") == "solace-icon005-local-consumer-proof" and
            manifest.get("private") is True and manifest.get("version") == "0.0.0" and
            not manifest.get("dependencies") and not manifest.get("scripts"), "packed-fixture-manifest")
    return actual["package/dist/index.js"], {"archive":pin(archive),
                 "regularFiles":{name:pin(data) for name,data in actual.items()}}


def exercise(out, bun, originals, requested):
    out.mkdir()
    project, logs, pack = out/"consumer",out/"logs",out/"pack"
    for d in (project,logs,pack):d.mkdir()
    (project/"glyphs").mkdir()
    for name, data in originals.items():
        (project/"glyphs"/f"{name}.svg").write_bytes(data)
    # Only an external test-local package, containing no workspace dependency.
    manifest = {"name":"solace-icon005-local-consumer-proof","private":True,"version":"0.0.0",
                "type":"module","files":["dist/index.js"]}
    (project/"package.json").write_text(json.dumps(manifest,sort_keys=True)+"\n")
    module = "".join(f'import asset{i} from "./glyphs/{name}.svg";\n' for i,name in enumerate(requested))
    pairs = ",".join(f'[{json.dumps(name)},asset{i}]' for i,name in enumerate(requested))
    (project/"consumer.ts").write_text(module+f"console.log(JSON.stringify([{pairs}]));\n")
    home = out/"home";home.mkdir()
    env = {"HOME":str(home),"PATH":str(bun.parent)+":/usr/bin:/bin","LANG":"C.UTF-8","LC_ALL":"C.UTF-8",
           "TZ":"UTC","BUN_INSTALL_CACHE_DIR":str(home/"cache")}
    steps=[]
    _, step = run([str(bun),"build","./consumer.ts","--target=bun","--loader",".svg:text","--outfile=dist/index.js",
                  "--metafile=metafile.json"],project,env,logs,"build")
    steps.append(step)
    graph_raw = bounded(project/"metafile.json")
    graph = json.loads(graph_raw)
    built = bounded(project/"dist/index.js")
    _, step = run([str(bun),"pm","pack","--ignore-scripts","--destination",str(pack)],
                  project,env,logs,"pack")
    steps.append(step)
    tarball = "solace-icon005-local-consumer-proof-0.0.0.tgz"
    require([p.name for p in pack.iterdir()] == [tarball], "pack-directory-inventory")
    archived, archive = archive_contents(pack/tarball,built)
    # Execute the exact archived member, not a reconstruction or the source
    # entrypoint. Retain its digest, finite stdout and actual import graph.
    unpacked = out/"packed-index.mjs"
    unpacked.write_bytes(archived)
    stdout, step = run([str(bun),str(unpacked)],out,env,logs,"packed-execute")
    steps.append(step)
    require(len(stdout) <= 65536, "packed-output-extent")
    actual = json.loads(stdout)
    all_requested = audit_selection(graph, actual, requested, originals)
    return graph,actual, {"requested":list(requested),"packed":archive,"bundle":pin(built),
         "entrypoint":pin((project/"consumer.ts").read_bytes()), "metafile":pin(graph_raw),
         "actualGraph":graph,"actualStdout":pin(stdout),
         "actualRuntimeSourcePins":{name:pin(text.encode("utf-8")) for name,text in actual},
         "allRequestedAudit":all_requested,"steps":steps}


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--bun-executable",type=Path,required=True)
    p.add_argument("--receipt-dir",type=Path,required=True)
    a=p.parse_args();bun=a.bun_executable.resolve();out=a.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(REPO),"fresh-external-receipt")
    out.mkdir()
    receipt={"schema":"solace.icon005-local-pack-proof.v1","actualStatus":"Not run",
             "scope":"Actual private external selected-source Bun build/pack/execute fixture only; no package export, renderer, publishing, dependency graph or production tree-shaking claim."}
    status=4
    try:
        before=clean_source()
        originals,inputs=admitted(bun)
        receipt.update(source=before,inputs=inputs,procedure=pin(Path(__file__).read_bytes()))
        status=1
        meta,actual,selected=exercise(out/"selected",bun,originals,SELECTED)
        selected["individualImportAudit"]=audit_selection(meta,actual,SELECTED,originals)
        selected["disposition"]="Pass"
        meta,actual,eager=exercise(out/"eager-calibration",bun,originals,NAMES)
        try:
            audit_selection(meta,actual,SELECTED,originals)
        except ValueError as exc:
            require(str(exc)=="unused-source-in-output","incorrect-calibration-classification")
            eager["selectedOnlyDisposition"]="Refused"
            eager["selectedOnlyReason"]=str(exc)
        else:
            raise ValueError("eager-catalog-not-refused")
        require(clean_source()==before and admitted(bun)[1]==inputs,"source-or-registry-changed")
        receipt.update(actualStatus="Pass",sourceUnchanged=True,selected=selected,eagerCalibration=eager,
                       productionEntryPoints="Not implemented by this ticket")
        status=0
    except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError, tarfile.TarError) as exc:
        receipt.update(actualStatus="Fail" if status==1 else "Not run",
                       failureType=type(exc).__name__,failure=str(exc)[:200])
    (out/"pack-receipt.json").write_text(json.dumps(receipt,indent=2,sort_keys=True)+"\n")
    print(receipt["actualStatus"], receipt.get("failure", "selected+actual eager refusal"))
    return status


if __name__=="__main__":
    raise SystemExit(main())
