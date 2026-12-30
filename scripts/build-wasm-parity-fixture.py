"""Build only the default-off sealed WASM-010 synthetic verification artifact."""
import importlib.util
from pathlib import Path

if __name__ == "__main__":
    spec = importlib.util.spec_from_file_location("verified_producer", Path(__file__).with_name("build-wasm-bootstrap.py"))
    producer = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(producer)
    raise SystemExit(producer.main(parity_fixture=True))
