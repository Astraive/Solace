#!/usr/bin/env python3
"""Fresh local generated artifact/installed consumer and real Chromium proof.

The original catalog and root lock remain unchanged. All package manifests,
local tarballs/install locks, generated eager control and outputs are external.
"""
import argparse
import hashlib
import importlib.metadata
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import xml.etree.ElementTree as ET
from audit_bundle import audit_bundle, verify_installed_archive

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ICONS = ROOT / "packages/icons"
BUN_SHA = "323303f7f3d43ff465f76d452a6a3a4a95c1493f76a4441b3f819f9a4e197f63"
BROWSER_SHA = "fc1b1029f02f013697f519fe9b525dd97bda3114cceecabc955191223f30cd11"
BROWSER_VERSION = "156.0.8078.159"
BASE = "2d758423478bf76cfef20d8d4fb25eb4af36c528"
BASE_TREE = "bd2bf2fcfa2bb298147cb5367bb15294931d4bcf"
NS = "http://www.w3.org/2000/svg"


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def pin(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def bytes_at(path, limit=4 * 1024 * 1024):
    require(path.is_file() and not path.is_symlink(), "regular-file-required")
    with path.open("rb") as source:
        data = source.read(limit + 1)
    require(len(data) <= limit, "file-extent")
    return data


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n")


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT, timeout=20).decode().strip()


def source_state(registry):
    require(not git("status", "--porcelain=v1", "--untracked-files=all"), "dirty-source")
    require(git("rev-parse", BASE + "^{tree}") == BASE_TREE and subprocess.run(["git", "merge-base", "--is-ancestor", BASE, "HEAD"], cwd=ROOT).returncode == 0, "accepted-base")
    names = ["bun.lock", "package.json", "packages/icons/glyphs.json", "packages/icons/src/glyph-source.ts", "packages/icons/src/svg-render.ts", "packages/icons/src/packed-glyph.ts", "packages/icons/scripts/validate-glyphs.ts", "packages/icons/scripts/build-exports.ts", "packages/icons/tests/build-exports.test.ts", *[str(p.relative_to(ROOT)) for p in sorted(HERE.iterdir()) if p.is_file()]]
    originals = {}
    for name, variants in sorted(registry.items()):
        require(set(variants) == {"default"}, "this-fixture-defaults-only")
        row = variants["default"]
        p = ICONS / row["source"]
        data = bytes_at(p, 65536)
        require(pin(data) == {k: row[k] for k in ("bytes", "sha256")}, "source-pin")
        require(subprocess.check_output(["git", "show", BASE + ":" + str(p.relative_to(ROOT))], cwd=ROOT, timeout=10) == data, "canonical-original-changed")
        originals[name] = data
        names.append(str(p.relative_to(ROOT)))
    return {"revision": git("rev-parse", "HEAD"), "tree": git("rev-parse", "HEAD^{tree}"), "pins": {n: pin(bytes_at(ROOT / n)) for n in sorted(names)}, "originalCount": len(originals)}, originals


def run(command, cwd, env, logs, steps, label, expected=0):
    result = subprocess.run(command, cwd=cwd, env=env, capture_output=True, timeout=90)
    (logs / (label + ".stdout")).write_bytes(result.stdout)
    (logs / (label + ".stderr")).write_bytes(result.stderr)
    steps.append({"name": label, "actualExit": result.returncode, "stdout": pin(result.stdout), "stderr": pin(result.stderr)})
    if expected is None:
        require(result.returncode != 0, label + "-unexpected-success")
    else:
        require(result.returncode == expected, label + "-failed")
    return result.stdout, result.stderr


def artifact_files(root):
    data = {}
    for path in sorted(root.rglob("*")):
        require(not path.is_symlink(), "artifact-link")
        if path.is_file():
            data[str(path.relative_to(root))] = bytes_at(path)
        else:
            require(path.is_dir(), "artifact-special-file")
    return data


def archive_members(path, artifact):
    data = bytes_at(path)
    with tarfile.open(path, "r:gz") as archive:
        rows = archive.getmembers()
        names = [m.name for m in rows]
        require(len(names) == len(set(names)) and len(rows) <= 200, "pack-inventory")
        files = {}
        for member in rows:
            name = member.name
            require(name.startswith("package/") and all(x not in ("", ".", "..") for x in name.split("/")) and "\\" not in name, "pack-path")
            if member.isdir():
                require(any(n.startswith(name.removeprefix("package/") + "/") for n in artifact), "unknown-pack-directory")
                continue
            require(member.isfile() and 0 <= member.size <= 4 * 1024 * 1024, "pack-file-type-or-extent")
            stream = archive.extractfile(member)
            require(stream is not None, "pack-file-open")
            files[name.removeprefix("package/")] = stream.read(member.size + 1)
            require(len(files[name.removeprefix("package/")]) == member.size, "pack-file-size")
    require(files == artifact, "pack-artifact-byte-mismatch")
    return {"archive": pin(data), "members": {n: pin(v) for n, v in sorted(files.items())}}


def prepare_consumer(consumer, tarball, concepts):
    consumer.mkdir()
    write_json(consumer / "package.json", {"name": "solace-icon009-private-consumer", "version": "0.0.0", "private": True, "type": "module", "dependencies": {"solace-icons": "file:../pack-one/" + tarball.name}})
    (consumer / "consumer.ts").write_bytes(bytes_at(HERE / "consumer.ts"))
    (consumer / "negative.ts").write_bytes(bytes_at(HERE / "type-negative.ts.txt"))
    options = {"target": "ESNext", "module": "Preserve", "moduleResolution": "bundler", "lib": ["ESNext", "DOM"], "types": [], "strict": True, "noEmit": True, "skipLibCheck": False}
    write_json(consumer / "tsconfig.json", {"compilerOptions": options, "files": ["consumer.ts"]})
    write_json(consumer / "tsconfig.negative.json", {"compilerOptions": options, "files": ["negative.ts"]})
    (consumer / "eager.ts").write_text("".join(f'import {{ render as glyph{i} }} from "solace-icons/{name}";\n' for i, name in enumerate(concepts)) + "export const all = [" + ",".join(f'[{json.dumps(name)}, glyph{i}]' for i, name in enumerate(concepts)) + "] as const;\n")
    (consumer / "eager-consumer.ts").write_text('import { all } from "./eager.ts";\nfor (const [name, render] of all) { const host = document.createElement("div"); host.id = "glyph-" + name; host.appendChild(render(document, {mode:"meaningful",size:24,label:"Local " + name})); document.body.appendChild(host); }\n')
    (consumer / "runtime-refusals.mjs").write_text('const rows=[]; for(const spec of ["solace-icons", "solace-icons/unknown-glyph", "solace-icons/dist/internal/packed-glyph.js"]) { try { await import(spec); rows.push({spec,refused:false}); } catch(e) { rows.push({spec,refused:true,code:typeof e.code==="string"?e.code:null}); } } console.log(JSON.stringify(rows));\n')


def native_observation(browser, bundle, expected_names, originals, positive):
    context = browser.new_context(viewport={"width": 600, "height": 400}, device_scale_factor=1)
    page = context.new_page()
    calls, errors, console = [], [], []
    page.on("request", lambda request: calls.append(request.url))
    page.on("pageerror", lambda err: errors.append(str(err)))
    page.on("console", lambda message: console.append(message.text))
    try:
        page.set_content('<!doctype html><html lang="en"><meta charset="utf-8"><style>body{margin:10px;display:flex;flex-wrap:wrap;gap:8px;color:#45423F;background:#E5E1DC}button{color:inherit;outline-color:currentColor}svg{display:block}</style><body></body></html>')
        page.add_script_tag(content=bundle.decode("utf-8"), type="module")
        page.wait_for_function(f"document.querySelectorAll('svg').length === {len(expected_names)}", timeout=10000)
        rows = page.evaluate('''() => { const attrs = n => Object.fromEntries([...n.attributes].map(a=>[a.name,a.value])); return [...document.querySelectorAll('svg')].map(n=>({parent:n.parentElement.id,namespace:n.namespaceURI,tag:n.localName,attributes:attrs(n),childNodes:[...n.children].map(c=>({namespace:c.namespaceURI,tag:c.localName,attributes:attrs(c)})),size:[n.getBoundingClientRect().width,n.getBoundingClientRect().height],computed:{color:getComputedStyle(n).color,stroke:getComputedStyle(n).stroke}})); }''')
        require(len(rows) == len(expected_names), "actual-dom-count")
        for i, (row, name) in enumerate(zip(rows, expected_names)):
            native = ET.fromstring(originals[name])
            base_attrs = dict(native.attrib)
            size = 16 if positive and i == 0 else 24
            parent, label = (("undo-control", None) if i == 0 else ("undo-graphic", "History <before> & draft")) if positive else ("glyph-" + name, "Local " + name)
            attrs = {**base_attrs, "width": str(size), "height": str(size), "focusable": "false", **({"aria-hidden": "true"} if label is None else {"role": "img", "aria-label": label})}
            children = [{"namespace": NS, "tag": c.tag.removeprefix("{" + NS + "}"), "attributes": c.attrib} for c in native]
            require(row["parent"] == parent and row["namespace"] == NS and row["tag"] == "svg" and row["attributes"] == attrs and row["childNodes"] == children and row["size"] == [size, size], "actual-native-glyph-geometry")
            require(row["computed"]["color"] == "rgb(69, 66, 63)", "actual-inherited-color")
        session = context.new_cdp_session(page)
        ax = session.send("Accessibility.getFullAXTree")["nodes"]
        images = [node.get("name", {}).get("value") for node in ax if not node.get("ignored") and node.get("role", {}).get("value") == "image"]
        expected_images = ["History <before> & draft"] if positive else ["Local " + n for n in expected_names]
        require(sorted(images) == sorted(expected_images), "actual-meaningful-image-inventory")
        focus = None
        if positive:
            require(page.get_by_role("button", name="Undo last local draft edit", exact=True).count() == 1 and page.get_by_role("img", name=expected_images[0], exact=True).count() == 1, "actual-name")
            page.keyboard.press("Tab")
            focus = page.evaluate("document.activeElement.id")
            require(focus == "undo-control", "actual-focus")
        require(not calls and not errors and not console, "local-browser-clean")
        return {"rows": rows, "actualAXImageNames": images, "actualTabFocus": focus, "requestCount": len(calls), "pageErrorCount": len(errors), "consoleCount": len(console)}
    finally:
        context.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bun-executable", type=Path, required=True)
    parser.add_argument("--browser-executable", type=Path, required=True)
    parser.add_argument("--receipt-dir", type=Path, required=True)
    args = parser.parse_args()
    out = args.receipt_dir.resolve()
    require(not out.exists() and not out.is_relative_to(ROOT), "fresh-external-receipt-dir")
    out.mkdir()
    logs = out / "logs"; logs.mkdir()
    receipt = {"schema": "solace.icon009-consumer-qualification.v1", "scope": "Private local dependency-free staged artifact, exact selected undo + eager all30 calibration, no publish/device/product/physical AT qualification.", "actualStatus": "Not run", "browserExecuted": False, "steps": []}
    status = 4
    try:
        require(__debug__, "optimized-python-refused")
        bun = args.bun_executable.resolve(); browser_exe = args.browser_executable.resolve()
        require(pin(bytes_at(bun, 512*1024*1024))["sha256"] == BUN_SHA, "wrong-reviewed-bun")
        require(pin(bytes_at(browser_exe, 512*1024*1024))["sha256"] == BROWSER_SHA, "wrong-reviewed-browser")
        from playwright.sync_api import sync_playwright
        require(importlib.metadata.version("playwright") == "1.62.0", "wrong-playwright")
        version = subprocess.check_output([str(bun), "--version"], timeout=10).decode().strip()
        revision = subprocess.check_output([str(bun), "--revision"], timeout=10).decode().strip()
        require(version == "1.5.0" and revision.startswith("1.5.0+9749a871a"), "wrong-bun")
        home = out / "home"; home.mkdir()
        env = {"HOME": str(home), "PATH": str(bun.parent) + ":/usr/bin:/bin", "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TZ": "UTC", "BUN_INSTALL_CACHE_DIR": str(home/"cache")}
        steps = receipt["steps"]
        canonical, _ = run([str(bun), "packages/icons/scripts/validate-glyphs.ts"], ROOT, env, logs, steps, "canonical")
        require(canonical == bytes_at(ICONS/"glyphs.json"), "canonical-catalog")
        registry = json.loads(canonical)["glyphs"]
        expected = json.loads(bytes_at(HERE/"expectations-v1.json"))
        before, originals = source_state(registry)
        require(len(originals) == expected["catalogCount"] == 30 and pin(originals["undo"]) == {k: expected["source"][k] for k in ("bytes", "sha256")}, "exact-fixture-source")
        require([c.attrib["d"] for c in ET.fromstring(originals["undo"])] == expected["source"]["paths"], "literal-undo-oracle")
        receipt.update({"source": before, "registry": pin(canonical), "bunVersion": version, "bunRevision": revision, "bunExecutableSha256": BUN_SHA, "browserExecutableSha256": BROWSER_SHA, "playwrightVersion": "1.62.0"})
        status = 1
        pair = []
        for label in ("one", "two"):
            artifact = out / ("artifact-" + label)
            raw, _ = run([str(bun), "packages/icons/scripts/build-exports.ts", str(artifact)], ROOT, env, logs, steps, "generate-" + label)
            generated = json.loads(raw); files = artifact_files(artifact)
            require(generated["pins"] == {k: pin(v) for k, v in files.items()}, "generated-file-pins")
            manifest = json.loads(files["package.json"])
            require(set(manifest["exports"]) == {"./" + n for n in originals} and manifest.get("private") is True and not any(x in manifest for x in ("dependencies", "devDependencies", "peerDependencies", "scripts")), "closed-export-map")
            pack = out / ("pack-" + label); pack.mkdir()
            run([str(bun), "pm", "pack", "--ignore-scripts", "--destination", str(pack)], artifact, env, logs, steps, "pack-" + label)
            tarball = pack / "solace-icons-0.0.0.tgz"
            require(list(pack.iterdir()) == [tarball], "pack-output")
            pair.append((generated, files, archive_members(tarball, files), tarball))
        a, b = pair
        require(a[0] == b[0] and a[1] == b[1] and a[2]["members"] == b[2]["members"], "generated-rebuild-drift")
        receipt["generated"] = {"first": a[0], "second": b[0], "exactContentsRepeat": True, "archives": [a[2], b[2]], "exactArchiveBytesRepeat": bytes_at(a[3]) == bytes_at(b[3])}
        consumer = out / "consumer"; clean = out / "clean-consumer"
        prepare_consumer(consumer, a[3], sorted(originals)); prepare_consumer(clean, a[3], sorted(originals))
        run([str(bun), "install", "--offline", "--ignore-scripts"], consumer, env, logs, steps, "install-lock")
        lock = bytes_at(consumer/"bun.lock"); (clean/"bun.lock").write_bytes(lock)
        run([str(bun), "install", "--frozen-lockfile", "--offline", "--ignore-scripts"], clean, env, logs, steps, "fresh-frozen-local-archive-install")
        require(bytes_at(clean/"bun.lock") == lock, "consumer-lock-drift")
        installed = clean/"node_modules/solace-icons"
        require(installed.resolve().is_relative_to(clean/"node_modules"), "installed-archive-path")
        installed_files = artifact_files(installed)
        tag = verify_installed_archive(a[1], bytes_at(a[3]), installed_files)
        receipt["install"] = {"lock": pin(lock), "frozenUnchanged": True, "installedArchiveFiles": {n: pin(installed_files[n]) for n in a[1]}, "installerMetadata": {".bun-tag": pin(tag), "exactTarSha512SRI": tag.decode("ascii")}, "sourceFallback": False}
        run([str(bun), "check", "--no-script", "-p", "tsconfig.json"], clean, env, logs, steps, "typed-single-consumer")
        bad_out,bad_err = run([str(bun), "check", "--no-script", "-p", "tsconfig.negative.json"], clean, env, logs, steps, "typed-refusals", None)
        diagnostics = [int(x) for x in re.findall(rb"negative\.ts\((\d+),\d+\): error TS\d+:", bad_out+bad_err)]
        require(set(diagnostics) == {2,3,4,5,6,7}, "typed-refusal-coverage")
        receipt["typedRefusalLines"] = sorted(set(diagnostics))
        refuses,_ = run([str(bun), "runtime-refusals.mjs"], clean, env, logs, steps, "runtime-private-unknown-root-refusals")
        refusal_rows = json.loads(refuses)
        require(len(refusal_rows) == 3 and all(x["refused"] is True for x in refusal_rows), "runtime-export-boundary")
        receipt["runtimeRefusals"] = refusal_rows
        results = {}
        for mode, entry, fixture in (("selected", "consumer.ts", {"consumer.ts"}), ("eager", "eager-consumer.ts", {"eager-consumer.ts", "eager.ts"})):
            dest = clean/mode; dest.mkdir()
            run([str(bun), "build", entry, "--target=browser", "--format=esm", "--minify", "--outfile="+str(dest/"fixture.js"), "--metafile="+str(dest/"metafile.json")], clean, env, logs, steps, "production-"+mode)
            code = bytes_at(dest/"fixture.js"); raw = bytes_at(dest/"metafile.json"); meta = json.loads(raw)
            single = audit_bundle(meta, len(code), entry, fixture, {"undo"}, set(originals))
            full = audit_bundle(meta, len(code), entry, fixture, {"undo"} if mode == "selected" else set(originals), set(originals))
            require(full["status"] == "Pass" and ((single["status"] == "Pass" and mode == "selected") or (single["reason"] == "extra-glyph-inputs" and mode == "eager" and single["extraGlyphs"] == sorted(set(originals)-{"undo"}))), "actual-bundle-audit:"+mode+":"+str(full["reason"]))
            results[mode] = (code, {"bundle": pin(code), "metafile": pin(raw), "selectedAudit": single, "actualCompleteGraphAudit": full})
        receipt["actualBundles"] = {k: v[1] for k,v in results.items()}
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=str(browser_exe), headless=True, chromium_sandbox=True, timeout=60000, args=["--enable-automation"])
            try:
                argv = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                require(browser.version == BROWSER_VERSION and not any("--no-sandbox" in arg or "--disable-setuid-sandbox" in arg for arg in argv), "actual-browser-sandbox")
                receipt.update(browserExecuted=True, browserVersion=browser.version, sandboxActualArgsVerified=True)
                receipt["selectedActual"] = native_observation(browser, results["selected"][0], ["undo", "undo"], originals, True)
                receipt["eagerActual"] = native_observation(browser, results["eager"][0], sorted(originals), originals, False)
            finally:
                browser.close()
        after, after_sources = source_state(registry)
        require(after == before and after_sources == originals and bytes_at(clean/"bun.lock") == lock and artifact_files(installed) == installed_files, "source-or-artifact-changed")
        receipt.update(actualStatus="Pass", sourceAndInstalledArtifactUnchanged=True)
        status = 0
    except Exception as error:
        receipt.update(actualStatus="Not run" if status == 4 else "Fail", failureType=type(error).__name__, failure=str(error)[:300])
    write_json(out/"consumer-receipt.json", receipt)
    print(receipt["actualStatus"], receipt.get("failure", "actual-installed-icon-consumer"))
    return status


if __name__ == "__main__":
    raise SystemExit(main())
