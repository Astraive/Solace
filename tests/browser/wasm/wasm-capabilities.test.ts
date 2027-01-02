// Independent preflight contrasts use previously accepted metadata only.
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { initializeWasmCapabilities } from "../../../crates/solace-wasm/browser/wasm-capabilities.mjs";

const raw=(url:URL)=>readFileSync(url);
const sha=(bytes:Uint8Array|string)=>createHash("sha256").update(bytes).digest("hex");
const bankBytes=raw(new URL("../../fixtures/wasm/capabilities-v1/independent-expectation-v1.json",import.meta.url));
const currentBytes=raw(new URL("../../fixtures/wasm/capabilities-v1/current-source-admission-v1.json",import.meta.url));
type Mutation={path:string;replacement:unknown};
type Expected={kind:"refused";phase:"preflight";diagnostic:{code:string};resourceFetches:0;wrapperImport:false;bindingPresent:false};
type Case={id:string;mutation:Mutation;expected:Expected;note:string};
type Bank={basis:{revision:string};requirements:{ordinary:unknown};preflight:{cases:Case[]}};
const bank=JSON.parse(bankBytes.toString("utf8")) as Bank;
const approvedBytes=raw(new URL("../../../examples/portable-exchange/evidence/approved-build-candidate.json",import.meta.url));
const canonical=(value:unknown):string=>{
  function sorted(v:unknown):unknown{
    if(Array.isArray(v))return v.map(sorted);
    if(v!==null&&typeof v==="object"){
      return Object.fromEntries(Object.entries(v).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([k,x])=>[k,sorted(x)]));
    }
    return v;
  }
  return JSON.stringify(sorted(value))+"\n";
};
type Data={ [key:string]:unknown };
type Input={artifactBaseUrl:string;approvedRecord:Data;requirements:Data};
function fresh():Input {
  return {artifactBaseUrl:"http://127.0.0.1:1/dist/", approvedRecord:JSON.parse(approvedBytes.toString("utf8")) as Data,
    requirements:structuredClone(bank.requirements.ordinary) as Data};
}
function changed(input:Input, m:Mutation):Input{
  const keys=m.path.replace(/\[(\d+)\]/g,".$1").split(".");
  let target:Data=input as unknown as Data;
  for(const key of keys.slice(0,-1)){
    if(!Object.hasOwn(target,key))throw new Error("fixture-mutation-path");
    target=target[key] as Data;
  }
  const key=keys.at(-1);
  if(!key)throw new Error("fixture-mutation-path");
  target[key]=m.replacement;
  if(m.path==="approvedRecord.manifest.metadataVersion"||m.path==="approvedRecord.manifest.scope"){
    const bytes=Buffer.from(canonical(input.approvedRecord.manifest),"utf8");
    input.approvedRecord.manifestSizeBytes=bytes.byteLength;
    input.approvedRecord.manifestSha256=sha(bytes);
  }
  return input;
}
async function observed(input:unknown,code:string){
  // Intentional test-only finite fetch watchpoint. No old artifact is served,
  // no actual browser or native binding is claimed by this test.
  const prior=globalThis.fetch;let attempts=0;
  globalThis.fetch=(() => {attempts++;throw new Error("unexpected-fetch");}) as unknown as typeof fetch;
  try{
    const result=await initializeWasmCapabilities(input);
    expect(result.kind).toBe("refused");
    if(result.kind!=="refused")throw new Error("unexpected-ready");
    expect(result.phase).toBe("preflight");
    expect(result.diagnostic.code).toBe(code);
    expect(Object.hasOwn(result,"binding")).toBe(false);
    expect(attempts).toBe(0);
  }finally{globalThis.fetch=prior;}
}
test("exact original expected-only bank and separate accepted-current admission",()=>{
  expect(bankBytes.byteLength).toBe(48892);
  expect(sha(bankBytes)).toBe("4cbf1ea07b8898cd3bef1e92f5858909ff8d6f77b31df94d6359345996681528");
  expect(currentBytes.byteLength).toBe(49587);
  expect(sha(currentBytes)).toBe("71c51db605515ba854d0755634daebe847d58058b0d4e127d5ec7192b2434dc7");
  expect(approvedBytes.byteLength).toBe(5282);
  expect(sha(approvedBytes)).toBe("bd874c169baec25dd062620f09385b6df0110810f7cb8db3418d13d47f94b5df");
  expect(bank.preflight.cases).toHaveLength(17);
});
for(const row of bank.preflight.cases)test(`preflight: ${row.id}`,async()=>{
  expect(row.expected).toEqual({kind:"refused",phase:"preflight",diagnostic:{code:row.expected.diagnostic.code},resourceFetches:0,wrapperImport:false,bindingPresent:false});
  await observed(changed(fresh(),row.mutation),row.expected.diagnostic.code);
});
test("malformed own accessor is not evaluated before admission",async()=>{
  const input=fresh();let reads=0;
  Object.defineProperty(input.requirements.schema as object,"id",{enumerable:true,get(){reads++;return "solace.review-core";}});
  await observed(input,"invalid-capability-request");
  expect(reads).toBe(0);
});
