import { strict as assert } from "node:assert";
import { test } from "node:test";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { FixtureRegistry, resolveFixture } from "../src/fixture-registry.ts";
import { createNodeFixtureSource } from "../src/fixture-registry-node.ts";
import {
  PROPERTY_SEEDS, PROPERTY_GROUPS, generatePropertyCase, portableInput,
  comparePropertyChecks, shrinkPropertyFailure, type PropertyFailure,
} from "../src/property-trace.ts";

const root = new URL("../../../", import.meta.url);
const policy = {
  allowedRoots: ["tests/editor/qualification"],
  allowedClasses: ["synthetic-property-trace"],
  allowedPurposes: ["native-generated-property-qualification"],
  allowedTargets: ["bun"],
};
async function oracle(): Promise<{ cases: Record<string, unknown>[] }> {
  const registry = FixtureRegistry.fromManifest(
    JSON.parse(readFileSync(new URL("tests/editor/qualification/property-registry-v1.json", root), "utf8")), policy,
  );
  const source = await createNodeFixtureSource(fileURLToPath(root), policy);
  const admitted = await resolveFixture(registry, {id:"qa025-native-stage-a", revision:1, target:"bun"}, source);
  assert.equal(admitted.inputs.length, 1);
  return JSON.parse(new TextDecoder("utf-8", {fatal:true}).decode(admitted.inputs[0]!.bytes));
}

test("eight predeclared seeds select exact independent Unicode, tree and operation input rows", async () => {
  const bank = await oracle();
  assert.deepEqual(PROPERTY_SEEDS, bank.cases.map(c => c.seed));
  const actual = PROPERTY_SEEDS.map(generatePropertyCase);
  assert.deepEqual(new Set(actual.map(c => c.variant)),new Set([0,1,2,3]));
  for (const [i, value] of actual.entries()) {
    const expected = bank.cases[i]!;
    for (const key of ["seed","draws","variant","rootChildIds","originalInputRowOrder","p1Text","p1Length","p1InvalidByte","suffix","p3","exactAppendMarkOperations","exactRejectedLateScalarOperations"] as const)
      assert.deepEqual(value[key], expected[key], key);
    assert.deepEqual(value,generatePropertyCase(value.seed));
    assert.ok(Object.isFrozen(value) && Object.isFrozen(value.exactAppendMarkOperations));
  }
  for (const seed of [0,-1,NaN,1.5,0x100000000,7]) assert.throws(()=>generatePropertyCase(seed), /unregistered-property-seed/);
});

test("format controls are literal neutral input mutations, not edited outputs", () => {
  const input=generatePropertyCase(PROPERTY_SEEDS[0]!);
  const original=JSON.parse(portableInput(input,"original"));
  const alternate=JSON.parse(portableInput(input,"alternate"));
  assert.deepEqual(original.rootChildIds,input.rootChildIds);
  assert.deepEqual(original.blocks.map((b:{blockId:string})=>b.blockId),input.originalInputRowOrder);
  assert.deepEqual(alternate.blocks.map((b:{blockId:string})=>b.blockId),[...input.originalInputRowOrder].reverse());
  assert.equal(original.blocks.find((b:{blockId:string})=>b.blockId==="P1").text,input.p1Text);
  assert.equal(JSON.parse(portableInput(input,"unsupported-version")).formatVersion,2);
  assert.equal(JSON.parse(portableInput(input,"unknown-shape")).unsupportedPropertyTraceField,true);
  assert.equal(original.formatVersion,1);
});

test("comparator preserves first original step and exact field, refusing changed order or lost text", () => {
  const pass=comparePropertyChecks([
    {stage:"initial",stepIndex:0,field:"root",expected:{b:2,a:["x","y"]},actual:{a:["x","y"],b:2}},
    {stage:"append-mark",stepIndex:3,field:"P1.text",expected:"AéZ!",actual:"AéZ!"},
  ]);
  assert.equal(pass.status,"Pass");
  const fail=comparePropertyChecks([
    {stage:"append-mark",stepIndex:3,field:"P1.text",expected:"AéZ!",actual:"AéZ"},
    {stage:"append-mark",stepIndex:3,field:"late-field",expected:true,actual:false},
  ]);
  assert.deepEqual(fail,{status:"Fail",signature:{stage:"append-mark",field:"P1.text",code:"value-mismatch"},stepIndex:3,expected:"AéZ!",actual:"AéZ"});
  assert.equal(comparePropertyChecks([{stage:"initial",stepIndex:0,field:"root",expected:["G1","G2"],actual:["G2","G1"]}]).status,"Fail");
});

test("bounded whole-group reducer accepts same-stage same-field failure only, never passes or relabels", async () => {
  // Algorithm unit contrast only: actual native replays are a separate runner.
  const signature={stage:"append-mark",field:"P1.text",code:"value-mismatch"} as const;
  const failed:PropertyFailure={status:"Fail",signature,stepIndex:3,expected:"AéZ!",actual:"AéZ"};
  const original=[...PROPERTY_GROUPS];
  const result=await shrinkPropertyFailure(original,failed,async groups => {
    if (!groups.includes("append")) return {status:"Inapplicable"};
    if (groups.includes("history") && !groups.includes("refusals")) return {status:"Inapplicable"};
    return {...failed,stepIndex:groups.includes("structure")?3:1};
  });
  assert.deepEqual(result.minimalGroups,["append"]);
  assert.deepEqual(result.originalGroups,original);
  assert.deepEqual(result.failure.signature,signature);
  assert.equal(result.failure.stepIndex,1);
  assert.ok(result.attempts.length>0 && result.attempts.length<=32);
  const differing=await shrinkPropertyFailure(["structure","append"],failed,async groups => (
    groups.includes("append")?{...failed,signature:{...signature,field:"other"}}:{status:"Pass"}
  ));
  assert.deepEqual(differing.minimalGroups,["structure","append"]);
});
