/** Exact narrow example-fixture admission via the existing QA005 reader. */
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {FixtureRegistry,FixtureAdmissionError,resolveFixture,createMapFixtureSource} from "../../packages/test-kit/src/fixture-registry";
import {createNodeFixtureSource} from "../../packages/test-kit/src/fixture-registry-node";

const targets=["rust-native-standalone","sandboxed-chromium-abi5-standalone"] as const;
const policy={
  allowedTargets:targets,allowedRoots:["examples/portable-exchange"],
  allowedClasses:["synthetic-trace"],allowedPurposes:["standalone-portable-exchange-reference"],
  maxRecords:2,maxInputsPerFixture:3,maxInputBytes:1024,maxFixtureBytes:4096,maxPathCharacters:256,
};
const ids=["codec011-standalone-known-exchange","codec011-standalone-command-frame"] as const;
const pin=JSON.parse(readFileSync(new URL("./fixture-pins-v1.json",import.meta.url),"utf8")) as {registryManifest:unknown};
const registry=FixtureRegistry.fromManifest(pin.registryManifest,policy);
const source=await createNodeFixtureSource(fileURLToPath(new URL("../../",import.meta.url)),policy);
function check(condition:unknown,label:string):asserts condition {if(!condition)throw new Error(label);}
for(const target of targets){
  const admitted=await Promise.all(ids.map(id=>resolveFixture(registry,{id,revision:1,target},source)));
  check(admitted[0]?.inputs.length===3&&admitted[1]?.inputs.length===1,"fixture-inventory");
  console.log(JSON.stringify({admission:"Pass",target,fixtures:admitted.map(x=>({id:x.identity.id,revision:x.identity.revision,inputs:x.inputs.length}))}));
}
const query={id:ids[0],revision:1,target:targets[0]};
const admitted=await resolveFixture(registry,query,source);
const altered=new Map(admitted.inputs.map(x=>[x.identity.path,new Uint8Array(x.bytes)]));
const first=altered.values().next().value;check(first&&first.length>0,"calibration-input");first[0]=first[0]!^1;
try{await resolveFixture(registry,query,createMapFixtureSource(altered,policy));throw new Error("missing-refusal");}
catch(e){check(e instanceof FixtureAdmissionError&&e.code==="digest-mismatch","altered-input");console.log(JSON.stringify({calibration:"altered-input",observed:e.code,status:"Pass"}));}
try{registry.lookup({...query,target:"browser"});throw new Error("missing-refusal");}
catch(e){check(e instanceof FixtureAdmissionError&&e.code==="target-mismatch","unregistered-target");console.log(JSON.stringify({calibration:"unregistered-target",observed:e.code,status:"Pass"}));}
