"""Static opt-in history profile, immutable source and compatibility controls."""
from pathlib import Path
import importlib.util
import hashlib
import copy
import unittest

ROOT=Path(__file__).resolve().parents[3]
def load(name,path):
    spec=importlib.util.spec_from_file_location(name,path)
    mod=importlib.util.module_from_spec(spec);spec.loader.exec_module(mod)
    return mod

V=load("artifacts",ROOT/"scripts/verify-wasm-bootstrap-artifacts.py")
D=load("history",ROOT/"scripts/derive-wasm-history-wrapper.py")
WRAPPER=(ROOT/"crates/solace-wasm/browser/bootstrap.mjs").read_bytes()
TYPES=(ROOT/"crates/solace-wasm/browser/exchange.d.mts").read_bytes()
PLAN=V.plan_for_scope(V.HISTORY_SCOPE)

class HistoryArtifact(unittest.TestCase):
    def test_exact_scope_and_legacy_profiles(self):
        self.assertEqual(len(V.SCOPES),5)
        self.assertEqual(V.ALL_SCOPES,V.SCOPES+(V.HISTORY_SCOPE,))
        self.assertEqual(V.SCOPES,("wasm003-bootstrap-v1","wasm004-handles-v1","wasm005-revisioned-dispatch-v1","wasm006-compact-patches-v1","wasm007-explicit-exchange-v1"))
        for i,scope in enumerate(V.SCOPES,1):
            plan=V.plan_for_scope(scope)
            self.assertEqual(plan["staticManifest"]["abiRevision"],i)
            self.assertEqual(plan["cargoFlags"],V.PLAN["cargoFlags"])
            self.assertNotIn("historyControlBytes",plan["staticManifest"]["limits"])
            self.assertFalse(any("history" in x for x in plan["staticManifest"]["actualFamilies"]))
        old=V.plan_for_scope(V.SCOPES[4])
        self.assertEqual(PLAN["staticManifest"]["actualFamilies"],old["staticManifest"]["actualFamilies"]+["read-history-state-v1","replay-local-history-v1","end-typing-run-v1"])
        self.assertEqual(PLAN["cargoFlags"],old["cargoFlags"]+["--features","ordinary-history-replay"])
        self.assertEqual(V.approved_schema(PLAN),"solace.wasm-history-approved-build.v1")
        self.assertEqual(PLAN["staticManifest"]["limits"]["historyControlBytes"],4096)
        self.assertNotIn("ordinary-history-replay",V.parity_fixture_plan()["cargoFlags"])
        self.assertNotIn("ordinary-history-replay",V.boundary_cost_fixture_plan()["cargoFlags"])

    def test_exact_template_derivation_and_no_old_methods_changed(self):
        self.assertEqual(hashlib.sha256(WRAPPER).hexdigest(),D.WRAPPER_SHA)
        self.assertEqual(hashlib.sha256(TYPES).hexdigest(),D.TYPES_SHA)
        derived,types=D.derive(WRAPPER,TYPES,PLAN,"a"*64,"b"*40)
        self.assertEqual((derived,types),D.derive(WRAPPER,TYPES,PLAN,"a"*64,"b"*40))
        orig=WRAPPER.decode()
        old=orig[orig.index("function makeHandleBinding(registry){"):orig.index("/** Intentional bootstrap boundary")]
        new=derived.decode()
        actual=new[new.index("function makeHandleBinding(registry){"):new.index("/** Intentional bootstrap boundary")]
        self.assertEqual(actual.replace(D.OWNER+"\n",""),old)
        self.assertIn("function historyResponse(bytes)",new)
        self.assertNotIn("export function historyResponse",new)
        self.assertIn("solace_history_registry()",new)
        self.assertNotIn("solace_exchange_registry()",new)
        self.assertIn('export async function initializeExchange(){\n  return refused("unsupported-bootstrap-family");\n}',new)
        self.assertIn("export function initializeHistory",types.decode())
        self.assertNotIn("export function initializeExchange",types.decode())
        self.assertNotIn("initializeHistory",orig)
        self.assertNotIn(b"initializeHistory",TYPES)

    def test_scope_and_source_refusals(self):
        for w,d in [(WRAPPER+b"\n",TYPES),(WRAPPER,TYPES+b"\n")]:
            with self.assertRaisesRegex(RuntimeError,"history-wrapper-source-identity"):
                D.derive(w,d,PLAN,"a"*64,"b"*40)
        for p in [V.plan_for_scope(s) for s in V.SCOPES]+[V.parity_fixture_plan(),V.boundary_cost_fixture_plan()]:
            with self.assertRaisesRegex(RuntimeError,"history-wrapper-scope"):
                D.derive(WRAPPER,TYPES,p,"a"*64,"b"*40)
        with self.assertRaisesRegex(RuntimeError,"history-wrapper-pair"):
            D.derive(WRAPPER,TYPES,PLAN,"a"*63,"b"*40)

if __name__=="__main__":
    if not __debug__:raise SystemExit("optimized-python-refused")
    unittest.main()
