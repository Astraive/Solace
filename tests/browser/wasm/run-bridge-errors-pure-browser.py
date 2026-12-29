"""Actual sandboxed local pure normalizer calibration, not a product run.

The tracked wrapper is imported only into an isolated test-only in-memory
module with explicit local exports. No emitted artifact, actual session,
product fault injection, external request or production export is involved.
"""
from pathlib import Path
from playwright.sync_api import sync_playwright
import argparse
import hashlib
import importlib.metadata
import importlib.util
import json
import os
import subprocess

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("accepted_browser_recipe", HERE / "run-bootstrap-browser.py")
BASE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(BASE)
SOURCE = "crates/solace-wasm/browser/bootstrap.mjs"
CALIBRATION = r'''async source=>{
  const local=source+"\nexport {normalizeNativeFailure,normalizeLoaderCode};\n";
  const blob=URL.createObjectURL(new Blob([local],{type:"text/javascript"}));
  try{
    const mod=await import(blob);
    const sentinel=Object.freeze({label:"fixture-internal-sentinel"});
    const malformed="fixture-internal-sentinel";
    const rows=[
      ["pure-read-sentinel",mod.normalizeNativeFailure(sentinel,"open-or-read"),{kind:"refused",diagnostic:{code:"internal-bootstrap"}}],
      ["pure-dispatch-sentinel",mod.normalizeNativeFailure(sentinel,"dispatch"),{kind:"outcome-uncertain",diagnostic:{code:"dispatch-outcome-uncertain"}}],
      ["pure-malformed-value",mod.normalizeNativeFailure(malformed,"dispatch"),{kind:"outcome-uncertain",diagnostic:{code:"dispatch-outcome-uncertain"}}],
      ["pure-loader-sentinel",mod.normalizeLoaderCode(sentinel),{kind:"refused",diagnostic:{code:"initialization-failed"}}],
    ];
    return rows.map(([name,actual,expected])=>{
      if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error("local-calibration-mismatch");
      const diagnosticBytes=new TextEncoder().encode(JSON.stringify(actual.diagnostic)).byteLength;
      if(diagnosticBytes===0||diagnosticBytes>1024)throw Error("local-calibration-extent");
      return {name,actual,diagnosticBytes};
    });
  }finally{URL.revokeObjectURL(blob);}
}'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--browser-executable", type=Path, required=True)
    parser.add_argument("--receipt-dir", type=Path, required=True)
    args = parser.parse_args()
    out = args.receipt_dir.resolve()
    if out.exists():
        raise SystemExit("fresh receipt-dir required")
    out.mkdir(parents=False)
    receipt = {"schema": "solace.wasm-bridge-errors-pure-browser-calibration.v1",
               "scope": "local pure tracked-wrapper normalization calibration only", "actualStatus": "Not run",
               "productStatus": "Not applicable; no emitted product or session", "observations": []}
    stage = "optimized-python-refused"
    try:
        if not __debug__:
            raise RuntimeError("optimized-python-refused")
        stage = "source-verification-unavailable"
        revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
        assert not subprocess.check_output(["git", "status", "--porcelain=v1", "--untracked-files=all"], cwd=ROOT)
        raw = subprocess.check_output(["git", "show", revision + ":" + SOURCE], cwd=ROOT)
        assert raw == (ROOT / SOURCE).read_bytes() and 0 < len(raw) <= 131072
        receipt.update({"sourceRevision": revision, "wrapperSourceBytes": len(raw), "wrapperSourceSha256": hashlib.sha256(raw).hexdigest()})
        stage = "browser-unavailable"
        assert args.browser_executable.is_file()
        stage = "browser-identity-mismatch"
        assert BASE.h(args.browser_executable) == BASE.BROWSER_SHA and importlib.metadata.version("playwright") == "1.62.0"
        stage = "browser-setup-unavailable"
        home, cache = out / "home", out / "xdg-cache"
        home.mkdir()
        cache.mkdir()
        os.environ["HOME"], os.environ["XDG_CACHE_HOME"] = str(home), str(cache)
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=str(args.browser_executable), headless=True, chromium_sandbox=True, timeout=60000, args=["--enable-automation"])
            try:
                command = browser.new_browser_cdp_session().send("Browser.getBrowserCommandLine")["arguments"]
                assert not any("--no-sandbox" in x or "--disable-setuid-sandbox" in x for x in command)
                assert browser.version == "156.0.8078.159"
                receipt.update({"actualStatus": "Fail", "browserVersion": browser.version, "browserSha256": BASE.BROWSER_SHA,
                                "playwrightVersion": "1.62.0", "sandboxActualArgsVerified": True})
                stage = "local-calibration-failed"
                context = browser.new_context()
                try:
                    # No origin/server/product or network fetch is needed.
                    context.route("**/*", lambda route: route.abort())
                    page = context.new_page()
                    network, errors, console = [], [], []
                    page.on("request", lambda request: network.append(1) if not request.url.startswith("blob:") else None)
                    page.on("pageerror", lambda unused: errors.append(1))
                    page.on("console", lambda unused: console.append(1))
                    actual = page.evaluate(CALIBRATION, raw.decode("utf-8"))
                    assert len(actual) == 4 and not network and not errors and not console
                    receipt.update({"observations": actual, "networkRequestCount": len(network), "pageErrorCount": len(errors), "consoleCount": len(console)})
                finally:
                    context.close()
            finally:
                browser.close()
        receipt["actualStatus"] = "Pass"
    except Exception:
        if receipt["actualStatus"] != "Not run":
            receipt["actualStatus"] = "Fail"
        receipt["failureCode"] = stage
        (out / "browser-run-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
        return 4 if receipt["actualStatus"] == "Not run" else 2
    (out / "browser-run-receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
