"""Independent current exact versioned Tooltip policy; no product execution."""
from pathlib import Path
import copy,json,subprocess,sys,unittest
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
sys.path.insert(0,str(ROOT/"packages/ui/scripts"))
from package_stage import (admit_tooltip_source_manifest as admit_source_manifest,tooltip_artifact_manifest as artifact_manifest,manifest_bytes,pin,
                           admit_historical_source_manifest,historical_artifact_manifest,
                           audit_producer,audit_consumer,Refusal)
BASE = "4ba526ae10de0c7d721f107d9497a32b1c3edc01"
TOOLTIP_ACCEPTED = "c3e83a905f92e8302b65463905837dec2b7c1eea"
CONFIG_APPEND = {
    "packages/ui/tsconfig.web.json": ("src/Tooltip.tsx",),
    "packages/ui/tsconfig.web-test.json": ("src/Tooltip.tsx","tests/tooltip.test.tsx","tests/tooltip-focus/fixture.tsx"),
}
from workspace_guard import verify_tooltip_manifest_extension,verify_tooltip_config_extension

BANK=json.loads((HERE/"tooltip-serial-expectation-v1.json").read_bytes())
def accepted(name):
    return subprocess.check_output(["git","show",BASE+":"+name],cwd=ROOT)
def current(name):return subprocess.check_output(["git","show",TOOLTIP_ACCEPTED+":"+name],cwd=ROOT)
def graph(paths,output):
    return {"inputs":{p:{"bytes":1,"imports":[]} for p in paths},
            "outputs":{output:{"bytes":1,"entryPoint":paths[0],"imports":[],
                              "inputs":{p:{"bytesInOutput":1} for p in paths},"exports":[]}}}

class TooltipPolicy(unittest.TestCase):
    def test_current_forecast_and_preserved_historical_mapping(self):
        prior=accepted("packages/ui/package.json");now=current("packages/ui/package.json")
        verify_tooltip_manifest_extension(prior,now)
        old=historical_artifact_manifest(admit_historical_source_manifest(json.loads(prior)))
        new=artifact_manifest(admit_source_manifest(json.loads(now)))
        forecast=BANK["registrationForecast"]
        self.assertEqual(pin(prior),BANK["oldSourceManifest"])
        self.assertEqual(pin(now),forecast["sourceManifestForecast"])
        self.assertEqual(pin(manifest_bytes(old)),BANK["oldGeneratedArtifactManifest"])
        self.assertEqual(pin(manifest_bytes(new)),forecast["artifactManifestForecast"])
        self.assertEqual(new,forecast["expectedManifest"])
        self.assertEqual({k:new["exports"][k] for k in old["exports"]},old["exports"])
        self.assertEqual(set(new["files"])-set(old["files"]),{
            "dist/tooltip/Tooltip.js","dist/tooltip/Tooltip.d.ts",
            "dist/css/tooltip.css","dist/css/tooltip.css.d.ts"})
        self.assertEqual(len(new["files"])+1,45)
        with self.assertRaises(Refusal):admit_source_manifest(json.loads(prior))
        with self.assertRaises(Refusal):admit_historical_source_manifest(json.loads(now))
    def test_exact_manifest_and_config_transform_refusals(self):
        old=accepted("packages/ui/package.json");new=current("packages/ui/package.json")
        for change in ("extra-export","old-export","build","dependency","extra-script","test-order","stale"):
            bad=json.loads(new)
            if change=="extra-export":bad["exports"]["./unknown"]="./src/unknown.ts"
            elif change=="old-export":bad["exports"]["./tokens"]="./src/Tooltip.tsx"
            elif change=="build":bad["scripts"]["build"]="bun run wrong"
            elif change=="dependency":bad["dependencies"]["@ui-sdk/react"]="*"
            elif change=="extra-script":bad["scripts"]["new"]="echo no"
            elif change=="test-order":bad["scripts"]["test"]+=" tests/other.test.tsx"
            else:bad=json.loads(old)
            with self.subTest(change=change),self.assertRaises(Refusal):
                verify_tooltip_manifest_extension(old,manifest_bytes(bad))
        for name,names in CONFIG_APPEND.items():
            before=accepted(name);after=current(name)
            verify_tooltip_config_extension(before,after,names)
            bad=json.loads(after);bad["include"].append("src/Other.tsx")
            with self.assertRaises(Refusal):verify_tooltip_config_extension(before,manifest_bytes(bad),names)
    def test_exact_tooltip_producer_and_selected_graph(self):
        path="packages/ui/src/Tooltip.tsx";edges=["react","react/jsx-runtime","@ui-sdk/react/tooltip"]
        meta=graph([path],"Tooltip.js")
        meta["inputs"][path]["imports"]=[{"path":v,"external":True} for v in edges]
        emitted=[{"path":v,"kind":"import-statement"} for v in edges]
        self.assertEqual(audit_producer(meta,"tooltip",emitted)["inputs"],[path])
        with self.assertRaises(Refusal):audit_producer(meta,"tooltip",emitted[:-1])
        bad=copy.deepcopy(meta);bad["inputs"]["packages/ui/src/Toolbar.tsx"]={"bytes":1,"imports":[]}
        with self.assertRaises(Refusal):audit_producer(bad,"tooltip",emitted)
        inputs=["tooltip-host.tsx","node_modules/solace-ui/dist/tooltip/Tooltip.js",
                "node_modules/solace-ui/dist/theme/ThemeProvider.js","node_modules/solace-ui/dist/css/theme.css",
                "node_modules/solace-ui/dist/css/tooltip.css"]
        chosen=graph(inputs,"tooltip-host.js")
        chosen["outputs"]["tooltip-host.css"]={"bytes":1,"imports":[],"inputs":{}}
        self.assertEqual(audit_consumer(chosen,"tooltip-host")["inputs"],sorted(inputs))
        for extra in ("node_modules/solace-ui/dist/buttons/buttons.js","node_modules/solace-ui/dist/css/buttons.css",
                      "packages/ui/src/Tooltip.tsx","node_modules/solace-sdk/index.js"):
            bad=copy.deepcopy(chosen);bad["inputs"][extra]={"bytes":1,"imports":[]}
            with self.subTest(extra=extra),self.assertRaises(Refusal):audit_consumer(bad,"tooltip-host")

if __name__=="__main__":unittest.main()
