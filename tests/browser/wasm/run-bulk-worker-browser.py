"""One finite WASM-017 research attempt; no producer emission or retry.

Consume the separately authorized actual ordinary ABI5 producer and exact
independent historical synthetic corpus. Direct/Worker are distinct fresh
bindings, with 24 counterbalanced jobs, 4 echo RTTs and 5 actual controls.
A prelaunch refusal is Not run; never silently substitute an artifact/browser.
"""
import argparse
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import importlib.metadata
import importlib.util
import json
import math
import os
from pathlib import Path
import re
import stat
import subprocess
import threading
import tomllib
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[3]
HERE = ROOT / "tests/browser/wasm"
BASE = "bd23cff5ed2cf3736d3dc037832fedc1deedcbc4"
TREE = "7001917748183cea1249ef3c783ad33e607e0b58"
SCOPE = "wasm007-explicit-exchange-v1"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BANK_PIN = (43270, "e760c61aa1c7284e1d0bec8c96e53d7f70c1d45045ecdff015a0f58f95a87240")
ADMISSION_PIN = (17146, "ca180956a2459de83756835dcb75c948ae34f6efbee089bb3112272fc063764a")
CORPUS_PIN = (12138, "9ad1abfc24c6964781d4618cb8026a89ab25a7e42c6a709cc06b28f36c93c169")
SOURCE_ROOTS = ("Cargo.toml", "Cargo.lock", "bun.lock", "package.json", "rust-toolchain.toml",
                "scripts/build-wasm-bootstrap.py", "scripts/verify-wasm-bootstrap-artifacts.py",
                "scripts/toolchain-pins-v1.json", "crates/solace-core", "crates/solace-codec", "crates/solace-wasm")
ALLOWED = ["docs/architecture/decisions/wasm-bulk-worker.md"] + [
    "tests/browser/wasm/" + n for n in (
        "bulk-worker.test.ts", "bulk-worker-gate.ts", "bulk-worker-common.ts", "bulk-worker-fixture.ts",
        "bulk-worker-thread.ts", "bulk-worker-fixture-contract.json", "run-bulk-worker-browser.py")]
CHUNK = 1048576
SOURCE_FIELD = {"sourceRevision": BASE, "sourceTree": TREE}
if __debug__:
    spec = importlib.util.spec_from_file_location("bulk_verified_artifacts", ROOT / "scripts/verify-wasm-bootstrap-artifacts.py")
    V = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(V)


def require(condition, label):
    if not condition:
        raise ValueError(label)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def info(data):
    return {"bytes": len(data), "sha256": sha(data)}


def file_hash(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        while block := stream.read(CHUNK):
            h.update(block)
    return h.hexdigest()


def regular(root, rel):
    require(isinstance(rel, str) and rel and not rel.startswith("/") and all(
        part not in ("", ".", "..") for part in rel.split("/")), "invalid-relative-role")
    require(root.is_dir() and not root.is_symlink(), "invalid-root")
    path = root
    for part in rel.split("/"):
        path = path / part
        require(not path.is_symlink(), "linked-role")
    require(path.is_file() and root.resolve() in path.resolve().parents, "invalid-role")
    return path


def read(root, rel, limit):
    path = regular(root, rel)
    n = path.stat().st_size
    require(0 < n <= limit, "role-extent")
    with path.open("rb") as f:
        data = f.read(limit + 1)
    require(len(data) == n and len(data) <= limit, "role-extent")
    return data


def external(path, pin):
    require(not path.is_symlink() and path.is_file(), "external-role")
    data = read(path.parent, path.name, pin[0])
    require((len(data), sha(data)) == tuple(pin), "external-pin")
    return data


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def tree_rows(rev, roots):
    return git("ls-tree", "-r", "--full-tree", rev, "--", *roots)


def parse_rows(raw):
    rows = {}
    for line in raw.decode("ascii").splitlines():
        meta, path = line.split("\t")
        mode, kind, blob = meta.split(" ")
        require(kind == "blob" and mode in ("100644", "100755") and path not in rows, "git-regular-mode")
        rows[path] = (mode, blob)
    return rows


def physical_rows(raw):
    rows = {}
    for rel, (mode, blob) in parse_rows(raw).items():
        path = regular(ROOT, rel)
        data = path.read_bytes()
        actual_mode = "100755" if path.stat().st_mode & stat.S_IXUSR else "100644"
        require(actual_mode == mode and sha1_blob(data) == blob, "physical-git-source-pin")
        rows[rel] = {"mode": mode, "blob": blob, **info(data)}
    return rows


def sha1_blob(raw):
    return hashlib.sha1(b"blob " + str(len(raw)).encode() + b"\0" + raw).hexdigest()


def source(admission, bank):
    require(git("rev-parse", "--show-toplevel").decode().strip() == str(ROOT) and
            not git("status", "--porcelain=v1", "--untracked-files=all"), "source-dirty")
    revision = git("rev-parse", "HEAD").decode().strip()
    tree = git("rev-parse", "HEAD^{tree}").decode().strip()
    require(git("rev-parse", BASE + "^{tree}").decode().strip() == TREE and
            git("merge-base", BASE, revision).decode().strip() == BASE, "accepted-source-base")
    require(set(git("diff", "--name-only", BASE, revision).decode().splitlines()) == set(ALLOWED), "exact-consumer-paths")
    require(sorted(bank["scope"]["allowedEightPaths"]) == sorted(ALLOWED) and
            admission["actualCurrent"]["revision"] == BASE and admission["actualCurrent"]["tree"] == TREE, "source-admission")
    raw = tree_rows(BASE, SOURCE_ROOTS)
    require(len(raw.splitlines()) == 191 and len(raw) == 19236 and
            sha(raw) == "4fa23c0b68a72dd64e5167186afd1eef86f7c5dd8be509b11530b51b643485d3" and
            raw == tree_rows(revision, SOURCE_ROOTS), "producer-191-byte-table")
    product = physical_rows(raw)
    for expected in admission["sourceComparison"]["currentPins"]:
        name = expected["path"]
        actual = physical_rows(tree_rows(BASE, (name,))).get(name)
        require(actual == {k:v for k,v in expected.items() if k != "path"} and
                tree_rows(BASE, (name,)) == tree_rows(revision, (name,)), "original-24-source-pins")
    own = physical_rows(tree_rows(revision, ALLOWED))
    require(set(own) == set(ALLOWED), "own-source-pins")
    return {"revision": revision, "tree": tree, "acceptedBase": BASE, "acceptedTree": TREE, "clean": True,
            "producerTable": {"rows": len(product), **info(raw)}, "productPins": product, "procedurePins": own}


def corpus(root, admission, bank):
    receipt_raw = external(root / "pure-corpus-receipt.json", CORPUS_PIN)
    receipt = json.loads(receipt_raw)
    declared = admission["pureHistoricalCorpusRegen"]["actualRolePins"]
    require(len(declared) == 12 and receipt["actualMaterializedFiles"] == declared, "historical-corpus-inventory")
    require(set(x.name for x in root.iterdir()) == set(declared) | {"pure-corpus-receipt.json"}, "historical-corpus-unexpected")
    historical = bank["historicalCorpus"]
    introduced = historical["manifestIntroducedCommit"]
    accepted = historical["historicalAcceptedRevision"]
    require(receipt["source"]["revision"] == introduced and receipt["source"]["tree"] == historical["manifestTree"] and
            git("rev-parse", introduced + "^{tree}").decode().strip() == historical["manifestTree"] and
            git("rev-parse", accepted + "^{tree}").decode().strip() == historical["historicalAcceptedTree"] and
            git("merge-base", accepted, introduced).decode().strip() == accepted and
            git("merge-base", introduced, BASE).decode().strip() == introduced, "historical-recipe-source")
    def historical_pin(revision, expected):
        name = expected["path"]
        rows = parse_rows(tree_rows(revision, (name,)))
        require(rows == {name:(expected["mode"],expected["blob"])}, "historical-git-mode-blob")
        data = git("show", revision + ":" + name)
        require(sha1_blob(data) == expected["blob"] and info(data) == {k:expected[k] for k in ("bytes","sha256")}, "historical-git-body-pin")
        return data
    manifest_raw = historical_pin(introduced, historical["manifestPin"])
    recipe_raw = historical_pin(introduced, historical["recipePin"])
    require(info(manifest_raw) == receipt["source"]["manifest"] and
            info(recipe_raw) == {k:receipt["source"]["recipe"][k] for k in ("bytes","sha256")}, "historical-receipt-provenance")
    require(len(historical["historicalSourcePins"]) == 9, "historical-source-pin-count")
    verified = {}
    for expected in historical["historicalSourcePins"]:
        raw = historical_pin(accepted, expected)
        require(raw == historical_pin(introduced, expected) and
                info(raw) == receipt["source"]["pins"][expected["path"]], "historical-source-pin")
        verified[expected["path"]] = {k:expected[k] for k in ("mode","blob","bytes","sha256")}
    require(set(verified) == set(receipt["source"]["pins"]), "historical-source-pin-inventory")
    bodies = {}
    for name, p in declared.items():
        row = next(x for x in historical["fixtures"] if x["size"] == p["size"])
        expected = row[p["role"]]
        data = read(root, name, p["bytes"])
        require(info(data) == {"bytes": p["bytes"], "sha256": p["sha256"]} ==
                {k: expected[k] for k in ("bytes", "sha256")}, "historical-corpus-pin")
        if "chunks" in expected:
            chunks = [{"offset": at, **info(data[at:at+CHUNK])} for at in range(0, len(data), CHUNK)]
            require(chunks == expected["chunks"], "historical-corpus-chunks")
        if "hex" in expected:
            require(data.hex() == expected["hex"], "historical-corpus-hex")
        bodies[name] = data
    return bodies, {"receipt": info(receipt_raw), "actualRoles": declared,
                    "historicalSource": receipt["source"], "verifiedOriginalGitPins": verified,
                    "manifestGitPin": historical["manifestPin"], "recipeGitPin": historical["recipePin"], "selectedSizes": [1000, 10000]}


def producer(root, expected_receipt_sha, expected_approved_sha):
    plan = V.plan_for_scope(SCOPE)
    rraw = read(root, "browser-build-receipt.json", 262144)
    require(sha(rraw) == expected_receipt_sha, "independently-admitted-producer-receipt")
    r = json.loads(rraw)
    require(r["status"] == "Pass" and r["browserRuntimeStatus"] == "Not run" and
            all(r[k] == v for k, v in SOURCE_FIELD.items()), "actual-producer-source")
    approved_raw = read(root, "approved-build-candidate.json", 524288)
    require(sha(approved_raw) == expected_approved_sha == r["expectedRecordSha256"], "independently-admitted-approved")
    proof = V.verify(root / "dist", root / "approved-build-candidate.json", plan)
    a = json.loads(approved_raw); m = a["manifest"]; inputs = m["buildInputs"]
    require(proof["status"] == "Pass" and proof["buildPairId"] == r["buildPairId"] and
            proof["manifestSha256"] == r["manifestSha256"] == a["manifestSha256"] and
            m["scope"] == SCOPE and m["abiRevision"] == 5 and len(m["actualFamilies"]) == 19 and
            all(inputs[k] == v for k, v in SOURCE_FIELD.items()), "ordinary-abi5-exact")
    for field, path in (("cargoLockSha256", "Cargo.lock"), ("bunLockSha256", "bun.lock"),
                        ("rustToolchainConfigSha256", "rust-toolchain.toml")):
        require(file_hash(regular(ROOT, path)) == r[field] == inputs[field], "producer-lock")
    root_roles = {x["path"]:x for x in r["artifacts"]}
    expected = {"dist/" + x["path"]: {"kind": x["kind"], "sizeBytes": x["sizeBytes"], "sha256": x["sha256"]}
                for x in m["artifacts"]}
    expected["dist/artifact-manifest.json"] = {"kind":"artifact-manifest", "sizeBytes":a["manifestSizeBytes"], "sha256":a["manifestSha256"]}
    require(len(root_roles) == len(r["artifacts"]) == 8 and
            set(root_roles) == set(expected) | {"producer/raw-solace-wasm.wasm"}, "actual-eight-role-inventory")
    immutable = {}
    for path, p in root_roles.items():
        raw = read(root, path, min(134217728, p["sizeBytes"]))
        require(info(raw) == {"bytes": p["sizeBytes"], "sha256": p["sha256"]}, "producer-physical-role")
        if path in expected:
            require({k:p[k] for k in ("kind","sizeBytes","sha256")} == expected[path], "manifest-role-identity")
        else:
            require(p["kind"] == "raw-rust-wasm" and raw[:8] == b"\0asm\x01\0\0\0", "raw-producer-wasm")
        if path.endswith(".wasm"):
            require(raw[:8] == b"\0asm\x01\0\0\0", "wasm-role-magic")
        immutable[path] = raw
    wrapper = read(ROOT, "crates/solace-wasm/browser/bootstrap.mjs", 262144)
    wrapper_expected = wrapper.decode().replace("__SOLACE_BUILD_PAIR__", r["buildPairId"]).replace(
        "__SOLACE_SOURCE_REVISION__", BASE).replace("__SOLACE_HANDLE_PROFILE__", "exchange").encode()
    require(immutable["dist/solace-bootstrap.mjs"] == wrapper_expected and immutable["dist/solace-bootstrap.d.mts"] ==
            read(ROOT, "crates/solace-wasm/browser/exchange.d.mts", 131072), "known-ordinary-wrapper-exact")
    require(len(r["steps"]) == 2 and [x["log"] for x in r["steps"]] == ["cargo-build.log", "wasm-bindgen.log"], "producer-build-step-inventory")
    logs = {}
    for step in r["steps"]:
        path = regular(root, step["log"])
        require(step["exitCode"] == 0 and file_hash(path) == step["logSha256"], "actual-producer-build-log")
        logs[step["log"]] = {"bytes": path.stat().st_size, "sha256": step["logSha256"], "exitCode":0}
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text())
    locked = {(p["name"],p["version"]):p["checksum"] for p in lock["package"] if p.get("source") == "registry+https://github.com/rust-lang/crates.io-index"}
    require(len(locked) == len(r["lockedArchives"]) == 20, "producer-locked-archive-count")
    observed = set()
    for arow in r["lockedArchives"]:
        key = arow["name"],arow["version"]
        require(key not in observed and locked.get(key) == arow["sha256"], "producer-locked-archive")
        files = list(root.glob(f"cargo-home/registry/cache/*/{key[0]}-{key[1]}.crate"))
        require(len(files) == 1, "producer-physical-archive-count")
        p = regular(root, files[0].relative_to(root).as_posix())
        require(p.stat().st_size == arow["sizeBytes"] and file_hash(p) == arow["sha256"], "producer-physical-archive-pin")
        observed.add(key)
    return approved_raw, {k[5:]:v for k,v in immutable.items() if k.startswith("dist/")}, {
        "source": SOURCE_FIELD, "receipt": info(rraw), "approved": info(approved_raw),
        "pair": r["buildPairId"], "manifest": r["manifestSha256"], "roles": r["artifacts"],
        "logs":logs, "lockedArchives":r["lockedArchives"], "verifier":proof}


def run_step(argv, out, label):
    result = subprocess.run(argv, cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=120, check=False)
    for side, raw in (("stdout",result.stdout),("stderr",result.stderr)):
        (out / f"{label}.{side}").write_bytes(raw)
    row = {"label":label,"exit":result.returncode,"stdout":info(result.stdout),"stderr":info(result.stderr)}
    return row


def finite(value):
    if isinstance(value,dict):
        for k,v in value.items():
            if k.endswith("Ms"):
                require(type(v) in (int,float) and math.isfinite(v) and v >= 0, "timing-finite-nonnegative")
            else:
                finite(v)
    elif isinstance(value,list):
        for v in value: finite(v)


def literal_job(bank, request, actual):
    require(actual["mode"] == request["mode"] and actual["size"] == request["size"], "primary-order")
    expected = next(x["perJob"] for x in bank["expectedPrimary"] if x["size"] == request["size"])
    literal = {k:v for k,v in expected.items() if k != "captureRecordAuthority"}
    ob = actual["observed"]
    require(ob["witness"] == literal and ob["context"] == literal["initialContext"], "literal-primary-witness")
    require(ob["timings"]["startup"]["initialLive"] == {"kind":"ok","value":0}, "initial-live")
    if request["mode"] == "worker":
        require(ob["hostInputSenderByteLength"] == 0 and ob["workerOutputSender"]["portableByteLength"] ==
                ob["workerOutputSender"]["snapshotByteLength"] == 0 and ob["ready"]["dedicated"] is True and
                ob["noResultInstallation"] is True, "worker-transfer-witness")
    finite(actual)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("producer-root","source-admission","corpus-root","browser-executable","bun-bin","receipt-dir"):
        p.add_argument("--"+name, type=Path, required=True)
    for name in ("expected-producer-receipt-sha256","expected-approved-sha256"):
        p.add_argument("--"+name, required=True)
    a = p.parse_args()
    out = a.receipt_dir.absolute()
    if out.exists() or ROOT in out.parents or out == ROOT:
        raise SystemExit("fresh external receipt directory required")
    out.mkdir(parents=True)
    rec = {"schema":"solace.wasm017.bulk-worker-browser-research.v1","status":"Not run","browserExecuted":False,
           "primary":[],"echo":[],"controls":[],"steps":[]}
    try:
        require(__debug__, "optimized-python-refused")
        bn = a.bun_bin.absolute(); browser_path = a.browser_executable.absolute()
        require(bn.is_file() and not bn.is_symlink() and file_hash(bn) == BUN_SHA, "pinned-bun")
        require(browser_path.is_file() and not browser_path.is_symlink() and file_hash(browser_path) == BROWSER_SHA and
                importlib.metadata.version("playwright") == "1.62.0", "browser-prerequisite")
        for x in (a.expected_producer_receipt_sha256,a.expected_approved_sha256):
            require(re.fullmatch("[0-9a-f]{64}",x), "independent-producer-pin-shape")
        bank_raw = external(HERE / "bulk-worker-fixture-contract.json", BANK_PIN)
        admission_raw = external(a.source_admission.absolute(), ADMISSION_PIN)
        bank = json.loads(bank_raw); admission = json.loads(admission_raw)
        before = source(admission, bank); rec["sourceBefore"] = before
        corpus_files, rec["corpus"] = corpus(a.corpus_root.absolute(), admission, bank)
        approved, dist, rec["producer"] = producer(a.producer_root.absolute(), a.expected_producer_receipt_sha256, a.expected_approved_sha256)
        rec["bank"] = info(bank_raw); rec["currentAdmission"] = info(admission_raw)
        rec["tools"] = {"bunBinarySha256": BUN_SHA, "browserBinarySha256": BROWSER_SHA, "playwright":"1.62.0"}
        steps = rec["steps"]
        steps.append(run_step([str(bn),"--no-install","test",str(HERE/"bulk-worker.test.ts")],out,"pure-gate"))
        require(steps[-1]["exit"] == 0, "pure-gate-fail")
        for name in ("fixture","thread"):
            js = out / f"{name}.js"; meta = out / f"{name}.json"
            steps.append(run_step([str(bn),"build",str(HERE/f"bulk-worker-{name}.ts"),"--target=browser","--format=esm",
                                   "--outfile="+str(js),"--metafile="+str(meta)],out,name+"-build"))
            require(steps[-1]["exit"] == 0, "test-harness-build")
            graph = json.loads(meta.read_bytes())
            allowed = {"tests/browser/wasm/"+v for v in ("bulk-worker-"+name+".ts","bulk-worker-common.ts","bulk-worker-gate.ts")}
            inputs = set()
            for reported in graph["inputs"]:
                # Only exact repo-relative and exact absolute spelling of a
                # known path; never basename, alias or traversal matching.
                matches = [rel for rel in allowed if reported in (rel, "./"+rel, str(ROOT/rel))]
                require(len(matches) == 1 and matches[0] not in inputs, "harness-graph-input-path")
                path = regular(ROOT, matches[0])
                require(info(path.read_bytes()) == {k:before["procedurePins"][matches[0]][k] for k in ("bytes","sha256")}, "harness-graph-input-pin")
                inputs.add(matches[0])
            require(inputs == allowed and len(graph["outputs"]) == 1 and all(not x["imports"] for x in graph["outputs"].values()),
                    "harness-graph-scope")
            rec.setdefault("harnessBuild",{})[name] = {"js":info(js.read_bytes()),"metafile":info(meta.read_bytes()),
                                                     "inputPaths":sorted(inputs)}
        html = b'<!doctype html><meta charset=utf-8><title>Solace isolated bulk research</title><script type=module src="/host.js"></script>'
        routes = {"/":(html,"text/html"),"/csp":(html,"text/html"),
                  "/host.js":((out/"fixture.js").read_bytes(),"text/javascript"),
                  "/worker.js":((out/"thread.js").read_bytes(),"text/javascript"),
                  "/contract.json":(bank_raw,"application/json"),"/approved.json":(approved,"application/json")}
        for name,data in corpus_files.items():
            routes["/corpus/"+name] = (data,"application/octet-stream")
        for name,data in dist.items():
            routes["/dist/"+name] = (data,"application/wasm" if name.endswith(".wasm") else "text/javascript" if name.endswith((".js",".mjs")) else "application/json")
        class Handler(BaseHTTPRequestHandler):
            def log_message(self,*_): pass
            def do_GET(self):
                with route_guard:
                    served.append(self.path if self.path in routes else "unexpected")
                if self.path not in routes:
                    self.send_error(404);return
                data,media = routes[self.path]
                self.send_response(200);self.send_header("Content-Type",media)
                self.send_header("Content-Length",str(len(data)));self.send_header("Cache-Control","no-store")
                self.send_header("Cross-Origin-Opener-Policy","same-origin")
                self.send_header("Cross-Origin-Embedder-Policy","require-corp")
                if self.path == "/csp":
                    self.send_header("Content-Security-Policy","worker-src 'none'")
                self.end_headers();self.wfile.write(data)
        served=[]; route_guard=threading.Lock()
        server=ThreadingHTTPServer(("127.0.0.1",0),Handler)
        thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
        origin=f"http://127.0.0.1:{server.server_address[1]}"
        home=out/"home";cache=out/"cache";home.mkdir();cache.mkdir()
        os.environ.update(HOME=str(home),XDG_CACHE_HOME=str(cache))
        from playwright.sync_api import sync_playwright
        try:
            with sync_playwright() as pw:
                browser=pw.chromium.launch(executable_path=str(browser_path),headless=True,chromium_sandbox=True,
                                           timeout=60000,args=["--enable-automation"])
                try:
                    args=browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                    require(browser.version == "156.0.8078.159" and not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in args),"sandbox-browser")
                    rec["browserExecuted"]=True;rec["status"]="Fail"
                    rec["browser"]={"version":browser.version,"sandboxActualArgsVerified":True}
                    def attempt(request,csp=False):
                        ctx=browser.new_context()
                        errors=[];console=[];requests=[];workers=[]
                        start=len(served)
                        def local(url):
                            return url.startswith("blob:"+origin+"/") or (url.startswith(origin+"/") and urlparse(url).path in routes and not urlparse(url).query)
                        def track(url):
                            return "local-blob-module" if url.startswith("blob:"+origin+"/") else urlparse(url).path if local(url) else "foreign"
                        ctx.route("**/*",lambda route:route.continue_() if local(route.request.url) else route.abort())
                        ctx.on("request",lambda event:requests.append(track(event.url)))
                        page=ctx.new_page()
                        page.on("pageerror",lambda err:errors.append(str(err).replace(origin,"[loopback]")[:512]))
                        page.on("console",lambda item:console.append({"type":item.type,"text":item.text.replace(origin,"[loopback]")[:512]}))
                        page.on("worker",lambda w:workers.append(track(w.url)))
                        ob={"request":request,"status":"Fail"}
                        try:
                            page.goto(origin+("/csp" if csp else "/"),wait_until="load",timeout=60000)
                            page.wait_for_function("typeof window.runBulkWorkerResearch === 'function'",timeout=30000)
                            ob["observed"]=page.evaluate("req=>window.runBulkWorkerResearch(req)",request)
                            ob["status"]="Pass"
                        except Exception as error:
                            ob["failure"]={"kind":type(error).__name__,"message":str(error).replace(origin,"[loopback]")[:1024]}
                        finally:
                            ctx.close()
                            ob["network"]={"requests":requests,"httpRoutes":served[start:],"workerEvents":workers,"console":console,"pageErrors":errors}
                        # CSP alone permits the actual explicit worker-policy diagnostic.
                        if csp:
                            recognized=lambda x: x["type"]=="error" and "worker" in x["text"].lower() and "worker-src" in x["text"] and "policy" in x["text"].lower()
                            require(all(recognized(x) for x in console),"unexpected-csp-console")
                        else:
                            if console: ob["status"]="Fail"
                        if errors or "foreign" in requests or "unexpected" in ob["network"]["httpRoutes"]:
                            ob["status"]="Fail"
                        return ob
                    for pair in bank["measuredOrder"]["pairOrder"]:
                        for mode in pair["order"]:
                            req={"kind":"primary","size":pair["size"],"mode":mode}
                            r=attempt(req);r["pair"]=pair["pair"];rec["primary"].append(r)
                            require(r["status"]=="Pass","primary-actual-fail")
                            literal_job(bank,req,r["observed"])
                    require(len(rec["primary"])==24,"primary-count")
                    for case in bank["transferOnlyEcho"]["cases"]:
                        req={"kind":"echo","size":case["size"],"role":case["role"]}
                        r=attempt(req);rec["echo"].append(r)
                        require(r["status"]=="Pass","echo-actual-fail")
                        x=r["observed"]
                        require(x["senderByteLength"]==x["echoSender"]["byteLength"]==0 and
                                x["echoSender"]["initializedBinding"] is False and x["received"]==
                                {k:case["pin"][k] for k in ("bytes","sha256")},"literal-echo")
                        finite(x)
                    for case in bank["independentControls"]:
                        req={"kind":"control","id":case["id"]}
                        r=attempt(req,csp=case["id"]=="actual-CSP-worker-policy-unavailable");rec["controls"].append(r)
                        require(r["status"]=="Pass" and r["observed"]["id"]==case["id"],"actual-control-fail")
                        finite(r["observed"])
                    require(len(rec["echo"])==4 and len(rec["controls"])==5,"actual-control-count")
                finally:browser.close()
        finally:
            server.shutdown();server.server_close();thread.join(5)
        rec["sourceAfter"]=source(admission,bank)
        require(rec["sourceAfter"]==before,"post-source")
        _,_,after=producer(a.producer_root.absolute(),a.expected_producer_receipt_sha256,a.expected_approved_sha256)
        require(after==rec["producer"],"post-producer")
        _,after_corpus=corpus(a.corpus_root.absolute(),admission,bank)
        require(after_corpus==rec["corpus"],"post-corpus")
        rec["timingScope"]="Descriptive actual per-job startup, named local processing phases and host round trip; transfer-only round trip separate, no subtraction/speed/SLO claim."
        rec["status"]="Pass"
    except Exception as e:
        rec["reason"]=str(e) if isinstance(e,ValueError) and re.fullmatch("[a-z0-9-]{1,128}",str(e)) else type(e).__name__
        if rec["browserExecuted"]:rec["status"]="Fail"
    finally:
        (out/"receipt.json").write_text(json.dumps(rec,sort_keys=True,indent=2,allow_nan=False)+"\n")
    print(json.dumps({"status":rec["status"],"browserExecuted":rec["browserExecuted"],"primary":len(rec["primary"]),
                      "echo":len(rec["echo"]),"controls":len(rec["controls"]),"reason":rec.get("reason")}))
    return 0 if rec["status"]=="Pass" else 4


if __name__ == "__main__":
    raise SystemExit(main())
