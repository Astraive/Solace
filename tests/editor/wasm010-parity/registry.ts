/** Use the accepted QA005 registry with a local exact narrow policy. */
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {FixtureAdmissionError,FixtureRegistry,createMapFixtureSource,resolveFixture} from "../../../packages/test-kit/src/fixture-registry";
import {createNodeFixtureSource} from "../../../packages/test-kit/src/fixture-registry-node";
import {check} from "./wire";

export const targets=["rust-native-debug","rust-native-release","sandboxed-chromium-wasm010-sealed-verification"] as const;
type Target=typeof targets[number];
const policy={
 allowedTargets:targets,allowedRoots:["tests/editor/wasm010-parity","tests/fixtures/wasm/parity-v1","tests/fixtures/codec/round-trip-v1/known"],
 allowedClasses:["synthetic-trace"],allowedPurposes:["sealed-engine-parity-reference"],
 maxRecords:2,maxInputsPerFixture:16,maxInputBytes:131072,maxFixtureBytes:131072,maxPathCharacters:512,
};
const manifest=JSON.parse(readFileSync(new URL("./registry-v1.json",import.meta.url),"utf8"));
const root=fileURLToPath(new URL("../../../",import.meta.url));
const ids=["wasm010-core026-portable-history","wasm010-core026-command-frames"];
export async function admitTarget(target:Target){
 const registry=FixtureRegistry.fromManifest(manifest,policy);
 const source=await createNodeFixtureSource(root,policy);
 const admitted=await Promise.all(ids.map(id=>resolveFixture(registry,{id,revision:1,target},source)));
 check(admitted[0]?.inputs.length===7&&admitted[1]?.inputs.length===14,"registry.inventory");
 return {target,fixtures:admitted.map(x=>({id:x.identity.id,revision:x.identity.revision,inputs:x.inputs.length}))};
}
if(import.meta.main){
 for(const target of targets)console.log(JSON.stringify({admission:"Pass",...await admitTarget(target)}));
 const r=FixtureRegistry.fromManifest(manifest,policy);const source=await createNodeFixtureSource(root,policy);
 const query={id:ids[0]!,revision:1,target:targets[0]};
 const admitted=await resolveFixture(r,query,source);
 const altered=new Map(admitted.inputs.map(x=>[x.identity.path,new Uint8Array(x.bytes)]));
 const first=altered.values().next().value;check(first&&first.length>0,"registry.calibration");first[0]=first[0]!^1;
 try{await resolveFixture(r,query,createMapFixtureSource(altered,policy));throw Error("missing refusal")}
 catch(e){check(e instanceof FixtureAdmissionError&&e.code==="digest-mismatch","registry.digestControl");console.log(JSON.stringify({calibration:"altered-input",admissionCode:e.code,status:"Pass"}))}
 try{r.lookup({...query,target:"browser"});throw Error("missing refusal")}
 catch(e){check(e instanceof FixtureAdmissionError&&e.code==="target-mismatch","registry.targetControl");console.log(JSON.stringify({calibration:"unregistered-default-browser",admissionCode:e.code,status:"Pass"}))}
}
