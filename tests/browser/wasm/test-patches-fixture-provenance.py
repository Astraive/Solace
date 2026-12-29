"""Static source-fixture admission only; no emitted artifact or browser run."""
import copy,json,runpy
from pathlib import Path
if not __debug__:
    raise SystemExit("optimized-python-refused")
here=Path(__file__).resolve().parent
root=here.parents[2]
load=runpy.run_path(str(here/"run-bootstrap-browser.py"))["selection_inputs"]
manifest=json.loads((root/"tests/fixtures/wasm/compact-v1/provenance.json").read_text())
rows=load(manifest)
assert len(rows)==15 and "sel-combine-adjust.bin" in rows and "sel-combine-adjust.scp1" not in rows
def refused(value):
    try:
        load(value)
    except AssertionError:
        return
    raise AssertionError("invalid source fixture inventory admitted")
bad=copy.deepcopy(manifest);bad["selectionFiles"][0]["path"]=bad["selectionFiles"][1]["path"];refused(bad)
bad=copy.deepcopy(manifest);bad["selectionFiles"][0]["name"]=bad["selectionFiles"][1]["name"];refused(bad)
bad=copy.deepcopy(manifest);bad["selectionFiles"][0]["sha256"]="0"*64;refused(bad)
print("PASS exact15 tracked source fixture rows and three classified inventory/identity negatives; actual browser Not run")
