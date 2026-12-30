"""Verify only the separately selected measurement artifact, not runtime."""
import argparse
import importlib.util
import json
from pathlib import Path

if __name__ == "__main__":
    spec = importlib.util.spec_from_file_location("artifact_verifier", Path(__file__).with_name("verify-wasm-bootstrap-artifacts.py"))
    verifier = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(verifier)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifact-root", required=True, type=Path)
    parser.add_argument("--approved-record", required=True, type=Path)
    args = parser.parse_args()
    try:
        result = verifier.verify(args.artifact_root, args.approved_record, verifier.boundary_cost_fixture_plan())
    except verifier.Refusal as error:
        print(json.dumps({"status": "Refused", "class": error.code, "browserRuntimeStatus": "Not run"}))
        raise SystemExit(2) from None
    print(json.dumps(result, sort_keys=True))
