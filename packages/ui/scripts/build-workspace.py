#!/usr/bin/env python3
"""Explicit private workspace package build; fixed ignored local output."""
import argparse
import json
from pathlib import Path
import tempfile

from package_stage import pin, require
from package_build import (ROOT, OWNER, load_admission, source_state, compiler_environment,
                           admitted_artifact_manifest, data_lock, prepare_compiler, build_artifact,
                           verify_compiler_after, inventory)
from workspace_guard import require_ignored_dist, ordinary_directory, activate_dist, snapshot, read_manifest


def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bun-executable", type=Path, required=True)
    parser.add_argument("--cache-dir", type=Path, required=True)
    args=parser.parse_args()
    receipt={"schema":"solace.ui009.workspace-package.v3","actualStatus":"Not run",
             "scope":"Private exact admitted source, fixed ignored local package root; no registry publishing.",
             "steps":[]}
    code=4
    try:
        require(__debug__,"optimized-python-refused")
        require_ignored_dist(OWNER)
        source=read_manifest(OWNER)
        admission=load_admission()
        before=source_state(admission)
        receipt["source"]=before
        bun=args.bun_executable.resolve(strict=True); cache=args.cache_dir.resolve(strict=True)
        parent=ordinary_directory(ROOT.parent)
        require(ordinary_directory(ROOT).lstat().st_dev==parent.lstat().st_dev,
                "workspace-stage-device")
        with tempfile.TemporaryDirectory(prefix=".solace-ui015-build-",dir=parent) as d:
            out=Path(d);logs=out/"logs";logs.mkdir()
            env,initial=compiler_environment(bun,cache,out,logs,receipt["steps"],admission)
            accepted=data_lock(bun,ROOT,env,logs,receipt["steps"],"root-lock-readback")
            code=1
            manifest=admitted_artifact_manifest(admission)
            roots,compiler=prepare_compiler(bun,out,env,logs,receipt["steps"],admission,accepted)
            built=build_artifact(bun,roots,out,env,logs,receipt["steps"],"one",admission,manifest)
            verify_compiler_after(roots,compiler,env)
            require(source_state(admission)==before and source==read_manifest(OWNER)
                    and inventory(cache)==initial,"source-or-cache-changed")
            require(snapshot(built["artifact"])==built["files"],"generated-package-drift")
            require_ignored_dist(OWNER)
            status=activate_dist(built["artifact"],OWNER/"dist")
            receipt.update(actualStatus="Pass",activation=status,compiler=compiler,
                producer=built["producer"],archive=built["archive"],
                sourceManifest=pin(source),artifactManifest=pin(built["files"]["package.json"]),
                roles={name:pin(raw) for name,raw in snapshot(OWNER/"dist").items()})
            require(receipt["roles"]=={name:pin(raw) for name,raw in built["files"].items()}
                    and source_state(admission)==before,"workspace-output-or-source-changed")
            code=0
    except Exception as error:
        receipt.update(actualStatus="Not run" if code==4 else "Fail",
                       failure=type(error).__name__+":"+str(error)[:200])
    print(json.dumps(receipt,sort_keys=True,indent=2))
    return code

if __name__=="__main__":
    raise SystemExit(main())
