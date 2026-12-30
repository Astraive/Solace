// Local pure exact production frame normalization calibration; no generated invocation.
import { expect,test } from "bun:test";
const source=await Bun.file(new URL("../../../crates/solace-wasm/browser/bootstrap.mjs",import.meta.url)).text();
const {normalizeExchangeFailure}=await import(`data:text/javascript;base64,${Buffer.from(source+"\nexport {normalizeExchangeFailure};\n").toString("base64")}`) as {normalizeExchangeFailure:(value:unknown)=>object};
const bridge="wasm-bridge-v1";
test("proven exchange quotas and malformed observed extent are distinct",()=>{
  for(const [code,id,maximum] of [["exchange-bulk-limit","bridge-bulk-bytes",134217728],["exchange-chunk-limit","bridge-chunk-bytes",1048576]] as const){
    expect(normalizeExchangeFailure(`${code}|quota-rejected|limit-exceeded|${bridge}|${id}|${maximum}`)).toEqual({
      kind:"refused",diagnostic:{code,class:"quota-rejected",reason:"limit-exceeded",profile:bridge,limit:{id,maximum}}
    });
  }
  expect(normalizeExchangeFailure("exchange-chunk-extent|malformed-data|invalid-field-shape|wasm-bridge-v1")).toEqual({
    kind:"refused",diagnostic:{code:"exchange-chunk-extent",class:"malformed-data",reason:"invalid-field-shape",profile:bridge}
  });
  for(const raw of ["exchange-bulk-limit","exchange-chunk-limit|quota-rejected|limit-exceeded|wasm-bridge-v1|bridge-chunk-bytes|1","exchange-chunk-extent|quota-rejected|limit-exceeded|wasm-bridge-v1"]){
    expect(normalizeExchangeFailure(raw)).toEqual({kind:"refused",diagnostic:{code:"internal-bootstrap"}});
  }
});
