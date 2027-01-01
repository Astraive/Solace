// Two actual local bare entries, not workspace/source aliases.
import {resolve, relative} from "node:path";
import {fileURLToPath} from "node:url";
const entries={sdk:"solace-sdk",wasm:"solace-wasm-local-fixture"};
const expected={sdk:"node_modules/solace-sdk/dist/index.js",wasm:"node_modules/solace-wasm-local-fixture/dist/solace-bootstrap.mjs"};
const result={};
for(const [k,name] of Object.entries(entries)){
  const path=relative(process.cwd(),fileURLToPath(import.meta.resolve(name)));
  if(path!==expected[k])throw Error("bare-installed-resolution");
  const module=await import(name);
  if(typeof module[k==="sdk"?"replayLocalHistory":"initializeHistory"]!=="function")throw Error("public-installed-export");
  if(k==="sdk"){
    for(const name of ["readLocalHistory","endLocalTypingRun","submitBatch"])if(typeof module[name]!=="function")throw Error("public-history-entry");
    for(const name of ["runCheckedHistoryOperation","readHistorySelection","readHistoryDiagnostic"])if(Object.hasOwn(module,name))throw Error("private-history-export");
    let refused=false;try{await import(name+"/history");}catch{refused=true;}if(!refused)throw Error("private-history-subpath");
  }
  let privateRefused=false;
  try{await import(name+"/"+(k==="sdk"?"dist/index.js":"dist/generated/solace_wasm.js"));}catch{privateRefused=true;}
  if(!privateRefused)throw Error("private-subpath-resolved");
  result[k]={path,publicImport:true,privateRefused};
}
console.log(JSON.stringify(result));
