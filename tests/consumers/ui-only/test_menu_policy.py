"""Exact menu-v3 manifest, owned source and selected graph policy only."""
import copy,json,subprocess,sys,unittest
from pathlib import Path
HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[2]
sys.path.insert(0,str(ROOT/"packages/ui/scripts"))
from package_stage import (admit_source_manifest,artifact_manifest,manifest_bytes,pin,
    admit_tooltip_source_manifest,tooltip_artifact_manifest,audit_producer,audit_consumer,Refusal)
from package_build import BASE,CONFIG_APPEND
from workspace_guard import verify_menu_manifest_extension,verify_tooltip_config_extension

BANK=json.loads((HERE/"menu-serial-expectation-v1.json").read_bytes())
def accepted(name):return subprocess.check_output(["git","show",BASE+":"+name],cwd=ROOT)
def current(name):return (ROOT/name).read_bytes()
def graph(paths,output):
    return {"inputs":{p:{"bytes":1,"imports":[]} for p in paths},
            "outputs":{output:{"bytes":1,"entryPoint":paths[0],"imports":[],"inputs":{p:{"bytesInOutput":1} for p in paths},"exports":[]}}}

class MenuPolicy(unittest.TestCase):
    def test_current_forecast_and_preserved_prior_mapping(self):
        before=accepted("packages/ui/package.json");after=current("packages/ui/package.json")
        verify_menu_manifest_extension(before,after)
        old=tooltip_artifact_manifest(admit_tooltip_source_manifest(json.loads(before)))
        new=artifact_manifest(admit_source_manifest(json.loads(after)))
        forecast=BANK["artifactManifestForecast"]
        self.assertEqual(pin(before),BANK["basis"]["acceptedSourceManifest"])
        self.assertEqual(pin(after),BANK["sourceManifestForecast"]["pin"])
        self.assertEqual(pin(manifest_bytes(old)),BANK["basis"]["acceptedArtifactManifest"])
        self.assertEqual(pin(manifest_bytes(new)),forecast["pin"])
        self.assertEqual(new,forecast["manifest"])
        self.assertEqual({k:new["exports"][k] for k in old["exports"]},old["exports"])
        self.assertEqual(set(new["files"])-set(old["files"]),set(forecast["newFileRoles"]))
        self.assertEqual(len(new["files"])+1,50)
        with self.assertRaises(Refusal):admit_source_manifest(json.loads(before))
        with self.assertRaises(Refusal):admit_tooltip_source_manifest(json.loads(after))
    def test_exact_manifest_and_config_refusals(self):
        old=accepted("packages/ui/package.json");now=current("packages/ui/package.json")
        for kind in ("new-export","old-export","build","dependency","extra-script","test-order","stale"):
            bad=json.loads(now)
            if kind=="new-export":bad["exports"]["./unknown"]="./src/unknown.ts"
            elif kind=="old-export":bad["exports"]["./tooltip"]="./src/Menu.tsx"
            elif kind=="build":bad["scripts"]["build"]="bun run wrong"
            elif kind=="dependency":bad["dependencies"]["@ui-sdk/react"]="*"
            elif kind=="extra-script":bad["scripts"]["new"]="echo no"
            elif kind=="test-order":bad["scripts"]["test"]+=" tests/other.test.tsx"
            else:bad=json.loads(old)
            with self.subTest(kind=kind),self.assertRaises(Refusal):verify_menu_manifest_extension(old,manifest_bytes(bad))
        for name,names in CONFIG_APPEND.items():
            before=accepted(name);after=current(name);verify_tooltip_config_extension(before,after,names)
            bad=json.loads(after);bad["include"].append("src/Other.tsx")
            with self.assertRaises(Refusal):verify_tooltip_config_extension(before,manifest_bytes(bad),names)
    def test_exact_menu_producer_and_selected_graph(self):
        paths=["packages/ui/src/Menu.tsx","packages/ui/src/MenuItem.tsx"]
        ext=["react","react/jsx-runtime","@ui-sdk/react/menu"]
        meta=graph(paths,"Menu.js")
        meta["inputs"][paths[0]]["imports"]=[{"path":v,"external":True} for v in ext]+[{"path":paths[1]}]
        emitted=[{"path":v,"kind":"import-statement"} for v in ext]
        self.assertEqual(audit_producer(meta,"menu",emitted)["inputs"],sorted(paths))
        with self.assertRaises(Refusal):audit_producer(meta,"menu",emitted[:-1])
        bad=copy.deepcopy(meta);bad["inputs"]["packages/ui/src/Tooltip.tsx"]={"bytes":1,"imports":[]}
        with self.assertRaises(Refusal):audit_producer(bad,"menu",emitted)
        inputs=["menu-host.tsx","node_modules/solace-ui/dist/menu/Menu.js","node_modules/solace-ui/dist/theme/ThemeProvider.js",
            "node_modules/solace-ui/dist/css/theme.css","node_modules/solace-ui/dist/css/menu.css"]
        selected=graph(inputs,"menu-host.js");selected["outputs"]["menu-host.css"]={"bytes":1,"imports":[],"inputs":{}}
        self.assertEqual(audit_consumer(selected,"menu-host")["inputs"],sorted(inputs))
        for extra in ("node_modules/solace-ui/dist/tooltip/Tooltip.js","node_modules/solace-ui/dist/css/tooltip.css",
                      "packages/ui/src/MenuItem.tsx","node_modules/solace-sdk/index.js"):
            bad=copy.deepcopy(selected);bad["inputs"][extra]={"bytes":1,"imports":[]}
            with self.subTest(extra=extra),self.assertRaises(Refusal):audit_consumer(bad,"menu-host")
if __name__=="__main__":unittest.main()
