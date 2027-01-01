// The actual Bun 1.5 CLI records externals in input edges here; output
// imports array is empty even though emitted ESM preserves bare specifiers.
const graph=JSON.parse(await Bun.file("bundle-graph.json").text());
const expected=["solace-sdk","solace-sdk","solace-wasm-local-fixture"];
const inputs=Object.keys(graph.inputs);
if(inputs.length!==1||inputs[0]!=="consumer.ts")throw Error("unexpected-compile-source");
const outputs=Object.entries(graph.outputs);
if(outputs.length!==1||outputs[0][0]!=="./consumer.mjs"||outputs[0][1].entryPoint!=="consumer.ts")
  throw Error("unexpected-compile-output");
const imports=graph.inputs["consumer.ts"].imports;
if(imports.some(x=>x.kind!=="import-statement"||x.external!==true)||
  JSON.stringify(imports.map(x=>x.path).sort())!==JSON.stringify(expected)||
  outputs[0][1].imports.length!==0)throw Error("unexpected-compile-input-edges");
const code=await Bun.file("consumer.mjs").text();
const bare=[...code.matchAll(/^import\s*\{[^}]*\}\s*from\s*"([^"]+)";\s*$/gm)].map(m=>m[1]).sort();
if(JSON.stringify(bare)!==JSON.stringify(expected)||
  [...code.matchAll(/^import\b/gm)].length!==expected.length||/\bimport\s*\(/.test(code))
  throw Error("unexpected-emitted-bare-imports");
console.log(JSON.stringify({inputs,inputImports:imports,outputImports:outputs[0][1].imports,emittedBareImports:bare}));
