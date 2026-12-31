// Test-only process probe. Import the exact installed package before supplying
// any binding. Named watchpoints are observations, not a general security
// sandbox, OS networking monitor or proof about arbitrary host APIs.
import { existsSync, lstatSync, readFileSync, realpathSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const mode=process.argv[2];
const runtime=process.versions.bun?"bun":"node";
const receipt={
  schema:"solace.sdk010-headless-import-observation.v1",
  mode,runtime,actualStatus:"Fail",importExecuted:false,importSucceeded:false,
  factorySupplied:false,factoryInvocations:0,valueExports:[],
  domFreeBefore:!Object.hasOwn(globalThis,"window")&&!Object.hasOwn(globalThis,"document"),
  guardIntact:false,guardRestored:false,guardAttempts:0,watchpoints:[],privateSubpaths:[],
};
const watches=[
  ...["window","document","navigator","HTMLElement","customElements","fetch","WebSocket",
    "XMLHttpRequest","EventSource","Worker","WebAssembly","localStorage","sessionStorage"]
    .map(key=>({owner:globalThis,key,id:key})),
  {owner:process,key:"dlopen",id:"process.dlopen"},
  {owner:process,key:"getBuiltinModule",id:"process.getBuiltinModule"},
];
const installed=[];
function reject(code){receipt.failureCode=code;return 1;}
function sameDescriptor(a,b){
  return a===b||Boolean(a&&b&&a.configurable===b.configurable&&a.enumerable===b.enumerable
    &&a.writable===b.writable&&Object.is(a.value,b.value)&&a.get===b.get&&a.set===b.set);
}
function restore(){
  let intact=installed.length===watches.length, restored=true;
  for(const w of [...installed].reverse()){
    try{
      intact=intact&&sameDescriptor(Object.getOwnPropertyDescriptor(w.owner,w.key),w.guard);
      if(w.before)Object.defineProperty(w.owner,w.key,w.before);
      else if(!Reflect.deleteProperty(w.owner,w.key))restored=false;
      restored=restored&&sameDescriptor(Object.getOwnPropertyDescriptor(w.owner,w.key),w.before);
    }catch{restored=false;}
  }
  receipt.guardIntact=intact;receipt.guardRestored=restored;
  receipt.guardAttempts=receipt.watchpoints.reduce((sum,row)=>sum+row.attempts,0);
}
function install(){
  for(const w of watches){
    const before=Object.getOwnPropertyDescriptor(w.owner,w.key);
    const row={id:w.id,initialOwnProperty:Boolean(before),attempts:0};
    receipt.watchpoints.push(row);
    if(before&&!before.configurable)throw Error("watchpoint-not-configurable");
    const accessed=()=>{row.attempts++;throw Error("headless-probe-access:"+w.id);};
    const guard={configurable:true,enumerable:before?.enumerable??false,get:accessed,set:accessed};
    Object.defineProperty(w.owner,w.key,guard);
    installed.push({...w,before,guard});
    if(!sameDescriptor(Object.getOwnPropertyDescriptor(w.owner,w.key),guard))throw Error("watchpoint-install");
  }
}
function errorCode(error){
  return typeof error?.code==="string"&&/^[A-Z][A-Z_0-9]{0,80}$/.test(error.code)?error.code:null;
}
async function observe(){
  if(process.argv.length!==3||!["installed","calibration"].includes(mode))return reject("probe-arguments");
  if(!receipt.domFreeBefore)return reject("dom-free-prerequisite");
  let expected;
  if(mode==="installed"){
    try{
      expected=JSON.parse(readFileSync("expected-values.json","utf8"));
      if(!Array.isArray(expected)||expected.length<1||expected.length>128
          ||expected.some(value=>typeof value!=="string"||!/^[$A-Za-z_][$\w]*$/.test(value))
          ||new Set(expected).size!==expected.length)return reject("expected-public-values");
      expected=[...expected].sort();
    }catch{return reject("expected-public-values");}
  }
  let imported;
  try{
    install();
    if(mode==="calibration"){
      // Read only each installed trap. There is no actual SDK import,
      // call to the underlying global, network operation or native load.
      for(const w of installed){
        try{void w.owner[w.key];return reject("calibration-trap-missing");}
        catch(error){if(error?.message!=="headless-probe-access:"+w.id)return reject("calibration-trap-code");}
      }
    }else{
      receipt.importExecuted=true;
      try{imported=await import("solace-sdk");receipt.importSucceeded=true;}
      catch(error){receipt.importErrorCode=errorCode(error);}
    }
  }catch{return reject("watchpoint-install");}
  finally{restore();}
  if(!receipt.guardIntact||!receipt.guardRestored)return reject("watchpoint-restoration");
  if(mode==="calibration"){
    if(receipt.watchpoints.some(row=>row.attempts!==1)||receipt.importExecuted)return reject("calibration-observation");
    receipt.actualStatus="Pass";return 0;
  }
  // The target may catch the trap exception internally; an attempted access
  // is still a failing observation, not a successful headless import.
  if(receipt.guardAttempts!==0)return reject("import-side-effect");
  if(!receipt.importSucceeded)return reject("entry-import-refused");
  receipt.valueExports=Object.keys(imported).sort();
  if(JSON.stringify(receipt.valueExports)!==JSON.stringify(expected))return reject("public-value-inventory");
  try{
    const wanted=join(process.cwd(),"node_modules","solace-sdk","dist","index.js");
    if(!lstatSync(wanted).isFile()||realpathSync(fileURLToPath(import.meta.resolve("solace-sdk")))!==realpathSync(wanted))
      return reject("installed-root-resolution");
    receipt.resolved="node_modules/solace-sdk/dist/index.js";
  }catch{return reject("installed-root-resolution");}
  for(const path of ["dist/index.js","dist/index.d.ts","extensions"]){
    const specifier="solace-sdk/"+path;
    const observation={specifier,physicalFilePresent:existsSync(join(process.cwd(),"node_modules","solace-sdk",path)),
      resolveRefused:false,refused:false,resolveCode:null,importCode:null};
    try{import.meta.resolve(specifier);}
    catch(error){observation.resolveRefused=true;observation.resolveCode=errorCode(error);}
    try{await import(specifier);}
    catch(error){observation.refused=true;observation.importCode=errorCode(error);}
    receipt.privateSubpaths.push(observation);
  }
  if(receipt.privateSubpaths.some(row=>!row.resolveRefused||!row.refused)
      ||!receipt.privateSubpaths[0].physicalFilePresent||!receipt.privateSubpaths[1].physicalFilePresent)
    return reject("private-subpath-admitted");
  receipt.actualStatus="Pass";return 0;
}
const exit=await observe();
console.log(JSON.stringify(receipt));
process.exitCode=exit;
