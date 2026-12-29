"""Run scoped Solace preflight from a clean checkout into an absent external directory.

Build observations are not runtime or release qualification. Native, Bun and
emitted-browser build results remain distinct; environment overrides fail closed.
"""
from __future__ import annotations
import argparse, hashlib, json, os, platform, re, shutil, subprocess, sys, tomllib
from pathlib import Path
from typing import Any

EXPECTED_RUST="rustc 1.101.0 (4fe83d837 "
EXPECTED_CARGO="cargo 1.101.0 (6b5fa4792 "
EXPECTED_BUN="1.5.0+9749a871a"
MAX_TIMEOUT=900
GIT=Path("/usr/bin/git")

def hfile(p:Path)->str:
    h=hashlib.sha256()
    with p.open("rb") as f:
        while chunk:=f.read(1048576):h.update(chunk)
    return h.hexdigest()

def hbytes(bs:bytes)->str:return hashlib.sha256(bs).hexdigest()

def write(path:Path,value:Any)->None:
    path.write_text(json.dumps(value,indent=2,sort_keys=True,ensure_ascii=False)+"\n")

def ambient_names(env:dict[str,str])->list[str]:
    exact = {"RUSTC", "RUSTDOC", "RUSTFLAGS", "RUSTDOCFLAGS", "RUSTC_WRAPPER",
             "RUSTC_WORKSPACE_WRAPPER", "CC", "CXX", "AR", "RANLIB", "LD", "AS",
             "CFLAGS", "CXXFLAGS", "CPPFLAGS", "LDFLAGS", "LD_PRELOAD",
             "LD_LIBRARY_PATH", "MAKEFLAGS", "PYTHONPATH", "PYTHONHOME"}
    prefixes = ("RUSTUP_", "CARGO_", "GIT_", "BUN_", "SOLACE_BOOTSTRAP_",
                "DYLD_", "PKG_CONFIG_", "CMAKE_")
    return sorted(k for k in env if k in exact or k.startswith(prefixes))

def command(argv:list[str],cwd:Path,env:dict[str,str]|None=None)->bytes:
    return subprocess.check_output(argv,cwd=cwd,env=env,stderr=subprocess.STDOUT,timeout=60)

def clean_state(repo: Path, env: dict[str, str] | None = None) -> dict[str, str]:
    # Git status may otherwise refresh the contributor's existing index.
    read_env = {**(os.environ if env is None else env), "GIT_OPTIONAL_LOCKS": "0"}
    def git(*args: str) -> bytes:
        return command([str(GIT), "-c", "core.fsmonitor=false", "-c",
                        "core.untrackedCache=false", *args], repo, read_env)
    top=Path(git("rev-parse","--show-toplevel").decode().strip()).resolve()
    if top!=repo.resolve():raise RuntimeError("not-repository-root")
    rev=git("rev-parse","HEAD").decode().strip()
    status=git("status","--porcelain=v1","--untracked-files=all")
    if status:raise RuntimeError("dirty-source")
    return {"sourceRevision":rev,"sourceTree":git("rev-parse","HEAD^{tree}").decode().strip(),
            "cleanStatusSha256":hbytes(status),
            "localGitConfigSha256":hbytes(git("config","--local","--null","--list")),
            "cargoLockSha256":hfile(repo/"Cargo.lock"),"bunLockSha256":hfile(repo/"bun.lock"),
            "rustToolchainConfigSha256":hfile(repo/"rust-toolchain.toml"),
            "cargoManifestSha256":hfile(repo/"Cargo.toml"),"bunManifestSha256":hfile(repo/"package.json")}

def copy_registry(src:Path,dst:Path)->None:
    # Never copy user Cargo config or credentials. Registry archives/index
    # only, fresh Cargo verifies/extracts the existing locked bytes offline.
    for n in ("cache","index"):
        p=src/"registry"/n
        if not p.is_dir():raise RuntimeError("cargo-cache-prerequisite")
        if p.is_symlink() or any(i.is_symlink() for i in p.rglob("*")):raise RuntimeError("cargo-cache-symlink")
        shutil.copytree(p,dst/"registry"/n)

def run_step(out:Path,label:str,argv:list[str],cwd:Path,env:dict[str,str])->dict[str,Any]:
    p=out/(label+".log")
    try:
        with p.open("wb") as f:
            rc=subprocess.run(argv,cwd=cwd,env=env,stdout=f,stderr=subprocess.STDOUT,timeout=MAX_TIMEOUT).returncode
        status="Pass" if rc==0 else "Fail"
    except subprocess.TimeoutExpired:rc=None;status="Fail"
    except OSError:rc=None;status="Not run"
    return {"id":label,"status":status,"exitCode":rc,
            "command":argv,"log":p.name,"logSha256":hfile(p),"logBytes":p.stat().st_size}

def target_artifacts(out:Path,target:Path,step:dict[str,Any],profile:str)->list[dict[str,Any]]:
    paths:dict[Path,set[str]]={};target=target.resolve()
    with (out/step["log"]).open(encoding="utf-8",errors="replace") as lines:
        for line in lines:
            if not line.startswith("{"):continue
            try:x=json.loads(line)
            except ValueError:continue
            if not isinstance(x,dict) or x.get("reason")!="compiler-artifact":continue
            executable=x.get("executable")
            test_profile=x.get("profile",{}).get("test") is True
            for raw in [*(x.get("filenames") or []),executable]:
                if not isinstance(raw,str):continue
                p=Path(raw)
                if not p.is_absolute() or target not in p.parents or target not in p.resolve().parents:
                    raise RuntimeError("artifact-outside-target")
                q=p
                while q!=target:
                    if q.is_symlink():raise RuntimeError("artifact-path-symlink")
                    q=q.parent
                if not p.is_file():raise RuntimeError("artifact-missing")
                role="test-executable" if raw==executable and test_profile else "compiler-output"
                paths.setdefault(p.resolve(),set()).add(role)
    result=[{"profile":profile,"path":p.relative_to(out.resolve()).as_posix(),"kinds":sorted(paths[p]),
             "sizeBytes":p.stat().st_size,"sha256":hfile(p)} for p in sorted(paths)]
    if not result or any(x["sizeBytes"]<=0 for x in result) or not any("test-executable" in x["kinds"] for x in result):
        raise RuntimeError("native-artifacts-unavailable")
    return result

def native_test_plan(cargo: str, selection: str) -> tuple[list[tuple[str, list[str]]], dict[str, Any]]:
    profiles = ("debug", "release") if selection == "both" else (selection,)
    if any(p not in ("debug", "release") for p in profiles):
        raise RuntimeError("native-profile-selection")
    outcomes = {p: {"status": "Not run", "reason": "not-started" if p in profiles else "not-selected"}
                for p in ("debug", "release")}
    commands = []
    for profile in profiles:
        argv = [cargo, "test", "--workspace", "--locked", "--offline"]
        if profile == "release":
            argv.append("--release")
        argv.extend(["--jobs", "2", "--message-format=json", "--", "--test-threads=2"])
        commands.append(("native-" + profile, argv))
    return commands, outcomes


def actual_test_observations(log: Path) -> dict[str, int]:
    rows = {"suites": 0, "passed": 0, "failed": 0, "ignored": 0}
    pattern = re.compile(r"^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;")
    with log.open(encoding="utf-8", errors="replace") as lines:
        for line in lines:
            if match := pattern.match(line):
                rows["suites"] += 1
                for label, value in zip(("passed", "failed", "ignored"), match.groups()):
                    rows[label] += int(value)
    if not rows["suites"] or not rows["passed"] or rows["failed"]:
        raise RuntimeError("native-test-observations-unavailable")
    return rows


def actual_tool(bin_dir:Path,name:str,args:list[str],prefix:str,env:dict[str,str])->dict[str,str]:
    exe=bin_dir/name
    if not exe.is_file():raise RuntimeError("tool-prerequisite-"+name)
    version=command([str(exe),*args],bin_dir,{**env,"PATH":str(bin_dir)+os.pathsep+env["PATH"]}).decode().strip()
    if not version.startswith(prefix):raise RuntimeError("tool-version-"+name)
    return {"path":str(exe),"version":version,"sha256":hfile(exe)}

def checked_registry_archives(repo: Path, home: Path) -> list[dict[str, Any]]:
    rows = []
    for package in tomllib.loads((repo / "Cargo.lock").read_text())["package"]:
        if "source" not in package:
            continue
        if package["source"] != "registry+https://github.com/rust-lang/crates.io-index":
            raise RuntimeError("unsupported-package-source")
        matches = list(home.glob(f"registry/cache/*/{package['name']}-{package['version']}.crate"))
        if len(matches) != 1 or hfile(matches[0]) != package["checksum"]:
            raise RuntimeError("locked-registry-archive-mismatch")
        rows.append({"name": package["name"], "version": package["version"],
                     "sizeBytes": matches[0].stat().st_size, "sha256": package["checksum"]})
    return rows


def copy_bun_cache(source: Path, destination: Path) -> dict[str, Any]:
    """Only an explicitly supplied dependency cache; remap internal links."""
    source = source.resolve()
    if not source.is_dir():
        raise RuntimeError("bun-cache-prerequisite")
    for path in source.rglob("*"):
        if path.is_symlink():
            target = path.resolve(strict=True)
            if source not in target.parents:
                raise RuntimeError("bun-cache-external-link")
        elif not path.is_dir() and not path.is_file():
            raise RuntimeError("bun-cache-nonregular")
    shutil.copytree(source, destination, symlinks=True)
    for path in destination.rglob("*"):
        if not path.is_symlink():
            continue
        old = source / path.relative_to(destination)
        remapped = destination / old.resolve(strict=True).relative_to(source)
        path.unlink()
        path.symlink_to(os.path.relpath(remapped, path.parent))
    rows = []
    for path in sorted(destination.rglob("*")):
        name = path.relative_to(destination).as_posix()
        if path.is_symlink():
            rows.append({"path": name, "relativeLink": os.readlink(path)})
        elif path.is_file():
            rows.append({"path": name, "sizeBytes": path.stat().st_size, "sha256": hfile(path)})
    normalized = json.dumps(rows, sort_keys=True, separators=(",", ":")).encode()
    return {"observedInputTreeSha256": hbytes(normalized), "entries": len(rows),
            "scope": "exact copied local cache identity; not independent registry-package qualification"}


def exact_file(root: Path, relative: str, maximum: int | None = None) -> Path:
    if root.is_symlink() or not root.is_dir():
        raise RuntimeError("artifact-root")
    if not isinstance(relative, str) or not relative or "\\" in relative:
        raise RuntimeError("artifact-relative-path")
    seg = relative.split("/")
    if any(x in ("", ".", "..") for x in seg):
        raise RuntimeError("artifact-relative-path")
    path = root
    for name in seg:
        path = path / name
        if path.is_symlink():
            raise RuntimeError("artifact-symlink")
    if not path.is_file() or root.resolve() not in path.resolve().parents:
        raise RuntimeError("artifact-missing")
    if maximum is not None and path.stat().st_size > maximum:
        raise RuntimeError("receipt-limit")
    return path


def read_json(root: Path, relative: str, maximum: int = 262144) -> Any:
    path = exact_file(root, relative, maximum)
    def pairs(values: list[tuple[str, Any]]) -> dict[str, Any]:
        result = {}
        for key, value in values:
            if key in result:
                raise RuntimeError("duplicate-receipt-key")
            result[key] = value
        return result
    def reject_constant(_: str) -> None:
        raise RuntimeError("nonfinite-receipt-number")
    return json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=pairs,
                      parse_constant=reject_constant)


def verify_product_receipt(build: Path, before: dict[str, str], plan: dict[str, Any]) -> dict[str, Any]:
    receipt = read_json(build, "browser-build-receipt.json")
    fields = {"schema": "solace.browser-build-receipt.v1", "mode": "browser-artifact-build",
              "status": "Pass", "targetTriple": "wasm32-unknown-unknown", "browserRuntimeStatus": "Not run",
              "buildTools": {"bun": "1.5.0", "rustc": "1.101.0", "cargo": "1.101.0",
                             "wasmBindgenCli": "0.2.131"}}
    fields.update({key: before[key] for key in ("sourceRevision", "sourceTree", "cargoLockSha256",
                                               "bunLockSha256", "rustToolchainConfigSha256")})
    if not isinstance(receipt, dict) or any(receipt.get(key) != value for key, value in fields.items()):
        raise RuntimeError("browser-receipt-identity")
    manifest = read_json(build, "dist/artifact-manifest.json")
    approved = exact_file(build, "approved-build-candidate.json", 262144)
    expected_paths = {k: "dist/" + v for k, v in plan["artifactPaths"].items()}
    expected_paths.update({"artifact-manifest": "dist/artifact-manifest.json",
                           "raw-rust-wasm": "producer/raw-solace-wasm.wasm"})
    rows = receipt.get("artifacts")
    if not isinstance(rows, list) or len(rows) != len(expected_paths):
        raise RuntimeError("browser-artifact-inventory")
    seen = {}
    maximum = plan["staticManifest"]["limits"]["initializationAggregateBinaryBytes"]
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"kind", "path", "sizeBytes", "sha256"}:
            raise RuntimeError("browser-artifact-shape")
        kind = row["kind"]
        if not isinstance(kind, str) or kind in seen or expected_paths.get(kind) != row["path"]:
            raise RuntimeError("browser-artifact-inventory")
        path = exact_file(build, row["path"], maximum)
        if type(row["sizeBytes"]) is not int or row["sizeBytes"] <= 0 or path.stat().st_size != row["sizeBytes"] or hfile(path) != row["sha256"]:
            raise RuntimeError("browser-artifact-identity")
        if kind in ("wasm-module", "raw-rust-wasm"):
            with path.open("rb") as stream:
                if stream.read(8) != b"\x00asm\x01\x00\x00\x00":
                    raise RuntimeError("browser-wasm-magic")
        seen[kind] = row
    if set(seen) != set(expected_paths):
        raise RuntimeError("browser-artifact-inventory")
    if not isinstance(manifest, dict) or manifest.get("buildPairId") != receipt.get("buildPairId"):
        raise RuntimeError("browser-pair-identity")
    for key, value in fields.items():
        if key in ("sourceRevision", "sourceTree", "cargoLockSha256", "bunLockSha256",
                   "rustToolchainConfigSha256") and manifest.get("buildInputs", {}).get(key) != value:
            raise RuntimeError("browser-manifest-input")
    dist_rows = [{**row, "path": row["path"].removeprefix("dist/")} for kind, row in seen.items()
                 if kind in plan["artifactPaths"]]
    manifest_rows = manifest.get("artifacts")
    if not isinstance(manifest_rows, list) or sorted(manifest_rows, key=lambda x: x["kind"]) != sorted(dist_rows, key=lambda x: x["kind"]):
        raise RuntimeError("browser-manifest-inventory")
    if receipt.get("manifestSha256") != seen["artifact-manifest"]["sha256"] or receipt.get("expectedRecordSha256") != hfile(approved):
        raise RuntimeError("browser-expected-record-identity")
    steps = receipt.get("steps")
    if not isinstance(steps, list) or len(steps) != 2:
        raise RuntimeError("browser-producer-steps")
    for step, name in zip(steps, ("cargo-build.log", "wasm-bindgen.log")):
        if (not isinstance(step, dict) or step.get("log") != name or step.get("exitCode") != 0
                or not isinstance(step.get("command"), list)
                or hfile(exact_file(build, name)) != step.get("logSha256")):
            raise RuntimeError("browser-producer-step-identity")
    # Child builder's native receipt is preserved unchanged. This projection
    # moves only relative paths into the parent preflight receipt's namespace.
    return {**receipt, "artifacts": [{**x, "path": "browser-build/" + x["path"]} for x in rows],
            "steps": [{**x, "log": "browser-build/" + x["log"]} for x in steps],
            "producerReceiptPath": "browser-build/browser-build-receipt.json",
            "producerReceiptSha256": hfile(exact_file(build, "browser-build-receipt.json")),
            "approvedRecordPath": "browser-build/approved-build-candidate.json"}


def browser_lane(a: argparse.Namespace, src: Path, out: Path, env: dict[str, str],
                 before: dict[str, str]) -> dict[str, Any]:
    row: dict[str, Any] = {"id": "browser", "status": "Not run", "artifacts": [], "steps": [],
                           "browserRuntimeStatus": "Not run"}
    base = {"schema": "solace.browser-build-receipt.v1", "mode": "browser-artifact-build",
            "status": "Not run", "targetTriple": "wasm32-unknown-unknown", "browserRuntimeStatus": "Not run",
            "artifacts": [], "buildTools": {}}
    base.update({key: before[key] for key in ("sourceRevision", "sourceTree", "cargoLockSha256",
                                            "bunLockSha256", "rustToolchainConfigSha256")})
    result = dict(base)
    try:
        build_toolchain = a.wasm_toolchain_dir or a.toolchain_dir
        if not (src / "scripts/build-wasm-bootstrap.py").is_file() or not (src / "scripts/verify-wasm-bootstrap-artifacts.py").is_file():
            row["reason"] = "browser-build-runner-prerequisite"
        elif not build_toolchain or not a.cargo_cache_dir or not a.bun_bin or not a.wasm_bindgen_bin or not all(x.is_file() for x in (build_toolchain / "rustc", build_toolchain / "cargo", a.bun_bin, a.wasm_bindgen_bin)):
            row["reason"] = "browser-toolchain-or-generator-prerequisite"
        else:
            build = out / "browser-build"
            cmd = [sys.executable, "scripts/build-wasm-bootstrap.py", "--receipt-dir", str(build),
                   "--toolchain-dir", str(build_toolchain.resolve()), "--wasm-bindgen-bin", str(a.wasm_bindgen_bin.resolve()),
                   "--bun-bin", str(a.bun_bin.resolve()), "--cargo-cache-dir", str(a.cargo_cache_dir.resolve())]
            step = run_step(out, "browser-build", cmd, src, env)
            row["steps"].append(step)
            if step["status"] != "Pass":
                row.update(status="Fail", reason="browser-build-failed")
            else:
                plan = json.loads((src / "crates/solace-wasm/browser/bootstrap-contract.json").read_text())
                projected = verify_product_receipt(build, before, plan)
                verify = run_step(out, "browser-verify", [sys.executable, "scripts/verify-wasm-bootstrap-artifacts.py",
                    "--artifact-root", str(build / "dist"), "--approved-record", str(build / "approved-build-candidate.json")], src, env)
                row["steps"].append(verify)
                if verify["status"] != "Pass":
                    raise RuntimeError("browser-independent-byte-check")
                observed = read_json(out, verify["log"])
                if observed.get("status") != "Pass" or observed.get("sourceRevision") != before["sourceRevision"] or observed.get("manifestSha256") != projected["manifestSha256"] or observed.get("buildPairId") != projected["buildPairId"] or observed.get("browserRuntimeStatus") != "Not run":
                    raise RuntimeError("browser-independent-receipt")
                result = projected
                row.update(status="Pass", artifacts=result["artifacts"], buildPairId=result["buildPairId"],
                           manifestSha256=result["manifestSha256"])
    except (RuntimeError, OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as e:
        row.update(status="Fail", reason=str(e) if isinstance(e, RuntimeError) else "browser-receipt-validation")
    finally:
        if row["status"] != "Pass":
            result = {**base, "status": row["status"], "reason": row.get("reason", "browser-prerequisite")}
        write(out / "browser-build-receipt.json", result)
        row["receiptPath"] = "browser-build-receipt.json"
        row["receiptSha256"] = hfile(out / row["receiptPath"])
    return row


def invalidate_native_attribution(row: dict[str, Any]) -> None:
    """Invalid source preservation defeats attribution, even after a later failure."""
    if row.get("id") != "native":
        return
    row["artifacts"] = []
    for profile in row["testProfiles"].values():
        if profile["status"] == "Pass":
            profile.update(status="Fail", reason="source-preservation", observedStatus="Pass")


def main()->int:
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--scope",choices=["native","bun","browser","all"],required=True)
    p.add_argument("--native-profile",choices=["both","debug","release"],default="both",
                   help="Select full workspace test profile(s); default both. Unselected profiles remain Not run.")
    p.add_argument("--receipt-dir",type=Path,required=True);p.add_argument("--repo",type=Path,default=Path.cwd())
    p.add_argument("--toolchain-dir",type=Path);p.add_argument("--wasm-toolchain-dir",type=Path)
    p.add_argument("--cargo-cache-dir",type=Path);p.add_argument("--bun-bin",type=Path)
    p.add_argument("--wasm-bindgen-bin",type=Path);p.add_argument("--bun-cache-dir",type=Path)
    a=p.parse_args()
    if a.native_profile!="both" and a.scope not in ("native","all"):
        p.error("--native-profile requires native or all scope")
    repo=a.repo.resolve();out=a.receipt_dir.resolve()
    if out.exists() or repo in out.parents or out==repo: raise SystemExit("fresh outside-source receipt-dir required")
    out.mkdir(parents=False,exist_ok=False)
    summary={"schema":"solace.scoped-preflight.v1","scope":a.scope,"status":"Fail",
             "host":{"os":platform.system(),"architecture":platform.machine(),"python":platform.python_version()},
             "sourceRevision":None,"rows":[],"browserArtifactBuildStatus":"Not run",
             "browserRuntimeStatus":"Not run"}
    guards=ambient_names(dict(os.environ))
    if guards:
        summary["reason"]="ambient-overrides";summary["overrideNames"]=guards
        write(out/"preflight-summary.json",summary);return 2
    if not __debug__:
        summary["reason"]="optimized-checks-disabled"
        write(out/"preflight-summary.json",summary);return 2
    before=None
    try:
        # Fresh explicit environment is constructed before any disposable
        # clone/checkout, not only before the compiler commands. Git's own
        # user/system settings are excluded from those disposable operations.
        home=out/"home";home.mkdir()
        cache=out/"xdg-cache";cache.mkdir()
        config=out/"xdg-config";config.mkdir()
        base_env={"PATH":"/usr/bin:/bin","HOME":str(home),"XDG_CACHE_HOME":str(cache),
                  "XDG_CONFIG_HOME":str(config),"LANG":"C.UTF-8","LC_ALL":"C.UTF-8"}
        git_env={**base_env,"GIT_CONFIG_NOSYSTEM":"1","GIT_CONFIG_GLOBAL":os.devnull}
        summary["reviewTools"]={"git":{"version":command([str(GIT),"--version"],repo,git_env).decode().strip(),
                                       "sha256":hfile(GIT.resolve())},
                                "python":{"version":platform.python_version(),
                                          "sha256":hfile(Path(sys.executable).resolve())}}
        before=clean_state(repo);summary.update(before)
        src=out/"source"
        git=[str(GIT),"-c","core.hooksPath="+os.devnull]
        subprocess.run([*git,"clone","--quiet","--no-hardlinks","--no-checkout",str(repo),str(src)],
                       env=git_env,check=True,timeout=90)
        subprocess.run([*git,"checkout","--quiet","--detach",before["sourceRevision"]],
                       cwd=src,env=git_env,check=True,timeout=90)
        subprocess.run([*git,"remote","remove","origin"],cwd=src,env=git_env,check=True,timeout=60)
        clone_before=clean_state(src,git_env)
        if any(clone_before[key] != value for key, value in before.items() if key!="localGitConfigSha256"):
            raise RuntimeError("source-identity")
        env=dict(base_env)
        held=False;failed=False
        if a.scope in ("native","all"):
            _, profiles=native_test_plan("cargo",a.native_profile)
            row={"id":"native","status":"Not run","steps":[],"artifacts":[],
                 "nativeProfileSelection":a.native_profile,"testProfiles":profiles}
            summary["rows"].append(row)
            if not a.toolchain_dir or not a.cargo_cache_dir:
                row["reason"]="native-toolchain-or-cache-prerequisite";held=True
            else:
                try:
                    bin_dir=a.toolchain_dir.resolve()
                    tools={"rustc":actual_tool(bin_dir,"rustc",["-Vv"],EXPECTED_RUST,base_env),"cargo":actual_tool(bin_dir,"cargo",["-Vv"],EXPECTED_CARGO,base_env),
                           "rustfmt":actual_tool(bin_dir,"rustfmt",["--version"],"rustfmt 1.12.0-stable (4fe83d837d ",base_env),
                           "clippy":actual_tool(bin_dir,"cargo-clippy",["--version"],"clippy 0.1.101 (4fe83d837d ",base_env),
                           "clippyDriver":actual_tool(bin_dir,"clippy-driver",["--version"],"clippy 0.1.101 (4fe83d837d ",base_env),
                           "cargoFmt":actual_tool(bin_dir,"cargo-fmt",["--version"],"rustfmt 1.12.0-stable (4fe83d837d ",base_env),
                           "rustdoc":actual_tool(bin_dir,"rustdoc",["-Vv"],"rustdoc 1.101.0 (4fe83d837 ",base_env)}
                    row["tools"]=tools
                    row["targetTriple"]=next(x.split(": ",1)[1] for x in tools["rustc"]["version"].splitlines() if x.startswith("host: "))
                    cc=Path("/usr/bin/cc").resolve()
                    row["tools"]["hostCc"]={"path":str(cc),"version":command([str(cc),"--version"],src,base_env).decode().splitlines()[0],
                                            "sha256":hfile(cc)}
                    ch=out/"cargo-home";ch.mkdir();copy_registry(a.cargo_cache_dir.resolve(),ch)
                    row["lockedArchives"]=checked_registry_archives(src,ch)
                    target=out/"cargo-target"
                    env.update({"PATH":str(bin_dir)+os.pathsep+env.get("PATH",""),"CARGO_HOME":str(ch),"CARGO_TARGET_DIR":str(target),
                                "RUSTC":str(bin_dir/"rustc"),"RUSTDOC":str(bin_dir/"rustdoc"),"CARGO_TERM_COLOR":"never"})
                    cargo=str(bin_dir/"cargo")
                    test_steps,_=native_test_plan(cargo,a.native_profile)
                    cmds=[
                        ("native-fmt",[cargo,"fmt","--all","--check"]),
                        ("native-clippy",[cargo,"clippy","--workspace","--all-targets","--locked","--offline","--jobs","2","--","-D","warnings"]),
                        *test_steps,
                        ("native-metadata",[cargo,"metadata","--no-deps","--locked","--offline","--format-version","1"]),
                        ("manifest-graph",[sys.executable,"scripts/check-workspace-boundaries.py"]),
                        ("repository-check",[sys.executable,"scripts/check-repository.py"])]
                    for label,argv in cmds:
                        step=run_step(out,label,argv,src,env);row["steps"].append(step)
                        profile=label.removeprefix("native-") if label in ("native-debug","native-release") else None
                        if step["status"]!="Pass":
                            if profile:
                                row["testProfiles"][profile]={"status":step["status"],"reason":"test-step-not-passed"}
                            row["status"]="Fail";failed=True;break
                        if profile:
                            try:
                                artifacts=target_artifacts(out,target,step,profile)
                                step["testObservations"]=actual_test_observations(out/step["log"])
                            except (RuntimeError,OSError,ValueError,KeyError):
                                row["testProfiles"][profile]={"status":"Fail","reason":"artifact-or-observation"}
                                raise
                            row["artifacts"].extend(artifacts)
                            row["testProfiles"][profile]={"status":"Pass","testObservations":step["testObservations"]}
                    else:row["status"]="Pass"
                except (RuntimeError,OSError,ValueError,KeyError,subprocess.SubprocessError) as e:
                    row["status"]="Fail";row["reason"]="native-prerequisite-or-artifact-failure";failed=True
        if a.scope in ("bun","all"):
            row={"id":"bun","status":"Not run","steps":[]};summary["rows"].append(row)
            if not a.bun_bin or not a.bun_bin.is_file() or not a.bun_cache_dir:
                row["reason"]="bun-tool-or-cache-prerequisite";held=True
            else:
                try:
                    actual=command([str(a.bun_bin.resolve()),"--revision"],src,base_env).decode().strip()
                    if actual!=EXPECTED_BUN:row.update(status="Fail",reason="bun-version");failed=True
                    else:
                        row["tool"]={"version":actual,"sha256":hfile(a.bun_bin.resolve())}
                        benv=dict(base_env);benv["PATH"]=str(a.bun_bin.resolve().parent)+os.pathsep+base_env["PATH"]
                        row["cacheInput"]=copy_bun_cache(a.bun_cache_dir,out/"bun-cache")
                        benv["BUN_INSTALL_CACHE_DIR"]=str(out/"bun-cache");benv["BUN_RUNTIME_TRANSPILER_CACHE_PATH"]="0"
                        bun=str(a.bun_bin.resolve())
                        for label,argv in [("bun-frozen-install",[bun,"install","--offline","--frozen-lockfile","--ignore-scripts"]),("bun-root-check",[bun,"run","check"]),("bun-bootstrap",[bun,"run","test:bootstrap"])]:
                            step=run_step(out,label,argv,src,benv);row["steps"].append(step)
                            if step["status"]!="Pass":row["status"]="Fail";failed=True;break
                        else:row["status"]="Pass"
                except (RuntimeError,OSError,subprocess.SubprocessError):
                    row.update(status="Fail",reason="bun-prerequisite-or-check");failed=True
        if a.scope in ("browser","all"):
            row=browser_lane(a,src,out,dict(base_env),before)
            summary["rows"].append(row)
            summary["browserArtifactBuildStatus"]=row["status"]
            held |= row["status"]=="Not run"
            failed |= row["status"]=="Fail"
        summary["disposableGitAndSourceUnchanged"]=clean_state(src,git_env)==clone_before
        if not summary["disposableGitAndSourceUnchanged"]:
            raise RuntimeError("disposable-source-or-git-config-changed")
        summary["status"]="Fail" if failed else "Not run" if held else "Pass"
    except (RuntimeError,OSError,ValueError,KeyError,StopIteration,subprocess.SubprocessError):
        summary["status"]="Fail";summary["reason"]="source-or-check-prerequisite-failure"
    finally:
        if before is not None:
            try:summary["originalGitAndSourceUnchanged"]=clean_state(repo)==before
            except (RuntimeError,OSError,subprocess.SubprocessError):summary["originalGitAndSourceUnchanged"]=False
            if not summary["originalGitAndSourceUnchanged"]:summary["status"]="Fail"
            # A producer receipt survives as historical diagnostic evidence,
            # not an admissible root Pass if end-of-run source checks failed.
            if not summary["originalGitAndSourceUnchanged"] or not summary.get("disposableGitAndSourceUnchanged",False):
                for row in summary["rows"]:
                    invalidate_native_attribution(row)
                    if row["status"]!="Pass":
                        continue
                    row.update(status="Fail",reason="source-preservation",observedStatus="Pass")
                    if "artifacts" in row:
                        row["artifacts"]=[]
                    if row["id"]=="browser":
                        summary["browserArtifactBuildStatus"]="Fail"
                        invalid={"schema":"solace.browser-build-receipt.v1","mode":"browser-artifact-build",
                                 "status":"Fail","reason":"source-preservation","targetTriple":"wasm32-unknown-unknown",
                                 "browserRuntimeStatus":"Not run","artifacts":[],"buildTools":{}}
                        invalid.update({key:before[key] for key in ("sourceRevision","sourceTree","cargoLockSha256","bunLockSha256","rustToolchainConfigSha256")})
                        write(out/"browser-build-receipt.json",invalid)
                        row["receiptSha256"]=hfile(out/"browser-build-receipt.json")
        write(out/"preflight-summary.json",summary)
    return 0 if summary["status"]=="Pass" else 4 if summary["status"]=="Not run" else 2

if __name__=="__main__":raise SystemExit(main())
