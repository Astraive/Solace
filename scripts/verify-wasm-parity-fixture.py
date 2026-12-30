"""Verify only the separately selected WASM-010 test artifact; no runtime claim."""
import argparse
import importlib.util
import json
from pathlib import Path

if __name__ == "__main__":
    spec = importlib.util.spec_from_file_location("artifact_verifier", Path(__file__).with_name("verify-wasm-bootstrap-artifacts.py"))
    verifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verifier)
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--artifact-root", required=True, type=Path)
    p.add_argument("--approved-record", required=True, type=Path)
    a = p.parse_args()
    try:
        result = verifier.verify(a.artifact_root, a.approved_record, verifier.parity_fixture_plan())
    except verifier.Refusal as e:
        print(json.dumps({"status": "Refused", "class": e.code, "browserRuntimeStatus": "Not run"}))
        raise SystemExit(2) from None
    print(json.dumps(result, sort_keys=True))
