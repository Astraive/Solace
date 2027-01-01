/** Fixed native case orchestration. Only the exact admitted original synthetic
 * bank and its eight generated plans are inputs; no browser or product host. */
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { lstatSync, mkdirSync, readFileSync, realpathSync, writeFileSync } from "node:fs";
import { join, resolve, relative, isAbsolute } from "node:path";
import { fileURLToPath } from "node:url";
import { FixtureRegistry, resolveFixture } from "../../../packages/test-kit/src/fixture-registry.ts";
import { createNodeFixtureSource } from "../../../packages/test-kit/src/fixture-registry-node.ts";
import {
  PROPERTY_SEEDS, PROPERTY_GROUPS, generatePropertyCase, portableInput,
  comparePropertyChecks, shrinkPropertyFailure,
  type PropertyCase,type PropertyCheck,type PropertyComparison,type PropertyGroup,type PortableVariant,
} from "../../../packages/test-kit/src/property-trace.ts";

type Pin=Readonly<{bytes:number;sha256:string}>;
function pin(raw:Uint8Array|string):Pin {
  const bytes=typeof raw==="string"?Buffer.from(raw,"utf8"):raw;
  return {bytes:bytes.byteLength,sha256:createHash("sha256").update(bytes).digest("hex")};
}
const ROOT=realpathSync(fileURLToPath(new URL("../../../",import.meta.url)));
const HERE=join(ROOT,"tests/editor/qualification");
const CORPUS_SHA="3f8513ebfdc3319ad8a697bf5ff321071815717444e8863b456fb0e016f6097e";
const POLICY={
  allowedRoots:["tests/editor/qualification"],allowedClasses:["synthetic-property-trace"],
  allowedPurposes:["native-generated-property-qualification"],allowedTargets:["bun"],
};
type Mark={startByte:number;endByte:number;marks:string[]};
type ExpectedCase=PropertyCase & {
  editedP1Text:string; editedP1Length:readonly number[];
  selection:{id:string;kind:string;affinity:string;original:readonly number[];mapped:readonly number[]};
  shrinkCopiedDivergence:{stage:string;field:string;copiedObserved:string;expected:string;freshReplayRevision:number;freshUndoGroups:number;freshIds:string[]};
};
type ExpectedModel={children:Record<string,string[]>;text:Record<string,string>;headingLevels:Record<string,number>;marks:Record<string,Mark[]>;retiredIds:string[];ids:string[]};
type ExpectedStage={id:string;revision:number;undo:number;redo:number;model:string;refusal?:{class:string;reason:string;operationIndex:number|null}};
type Bank={schema:string;status:string;cases:ExpectedCase[];checkpoints:{models:Record<string,ExpectedModel>;stages:ExpectedStage[]}};
type Block={blockId:string;type:string;childIds:string[];properties:Record<string,unknown>;text?:string;markRuns?:Mark[]};
type State={
  document:{documentId:string;rootChildIds:string[];blocks:Block[];[k:string]:unknown};
  documentId:string;canonicalHex:string;revision:number;sameLineage:boolean;orderedIds:string[];rootChildIds:string[];retiredIds:string[];
  history:{undo:number;redo:number;logicalBytes:number;undoTop:unknown;redoTop:unknown;barrier:unknown;typingActive:boolean;evictedThrough:unknown};
  intake:{entries:unknown[];logicalBytes:number;barrier:unknown;evictedThrough:unknown};
  outbound:{entries:unknown[];logicalBytes:number;gap:unknown};
};
type Result=Record<string,unknown>&{kind:string;effects?:unknown[];selection?:Record<string,unknown>;requested?:Record<string,unknown>;replay?:Record<string,unknown>};
type Row={stage:string;before?:State;after:State;result?:Result;sameSnapshot?:boolean;sameHandoffIdentity?:boolean};
type NativeRaw={schema:string;seed:number;groups:string[];inputControls:Record<string,unknown>;rows:Row[]};
async function admitted():Promise<{bank:Bank;pin:Pin;registry:Pin}> {
  const bytes=readFileSync(join(HERE,"property-registry-v1.json"));
  const registry=FixtureRegistry.fromManifest(JSON.parse(bytes.toString("utf8")),POLICY);
  const source=await createNodeFixtureSource(ROOT,POLICY);
  const resolved=await resolveFixture(registry,{id:"qa025-native-stage-a",revision:1,target:"bun"},source);
  assert.equal(resolved.inputs.length,1);
  const raw=resolved.inputs[0]!.bytes;
  const identity=pin(raw);assert.equal(identity.sha256,CORPUS_SHA);
  const bank=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(raw)) as Bank;
  assert.equal(bank.status,"Not run");
  assert.deepEqual(bank.cases.map(x=>x.seed),PROPERTY_SEEDS);
  return {bank,pin:identity,registry:pin(bytes)};
}
/** Compare independent literal expected rows, not a generic computed edit model. */
function expectedModel(bank:Bank,c:ExpectedCase,stage:ExpectedStage,structure:boolean):ExpectedModel {
  // Reduced replay is specifically the original independent P1 edit with
  // the unrelated G3/P3 whole group absent. The bank specifies this case.
  const selected=structure?stage.model:stage.model==="edited"?"base":"base";
  const template=bank.checkpoints.models[selected]!;
  assert.ok(template);
  const mapped=structuredClone(template);
  const values:Record<string,string>={"case.p1Text":c.p1Text,"case.editedP1Text":c.editedP1Text,"case.p3":c.p3};
  for(const [id,value] of Object.entries(mapped.text)) mapped.text[id]=values[value]??value;
  if(!structure&&stage.model==="edited"){
    mapped.text.P1=c.editedP1Text;
    mapped.marks.P1=[{startByte:0,endByte:1,marks:["bold"]}];
  }
  return mapped;
}
function preorder(model:ExpectedModel,roots:readonly string[]):string[] {
  const todo=[...roots].reverse(), out:string[]=[];
  while(todo.length) {
    const id=todo.pop()!;assert.ok(!out.includes(id)&&out.length<12);
    out.push(id);todo.push(...[...(model.children[id]??[])].reverse());
  }
  assert.deepEqual([...out].sort(),[...model.ids].sort());return out;
}
function expectedStages(bank:Bank,groups:readonly PropertyGroup[]):ExpectedStage[] {
  const wanted=["initial"];
  if(groups.includes("structure"))wanted.push("insert-group-and-paragraph","move-group");
  if(groups.includes("append"))wanted.push("append-mark");
  if(groups.includes("refusals"))wanted.push("reject-late-invalid-scalar","reject-late-duplicate-id","reject-stale-original-context");
  if(groups.includes("history"))wanted.push("undo-append-mark","redo-append-mark");
  wanted.push("fresh-import-canonical");
  const structure=groups.includes("structure");
  const stages=bank.checkpoints.stages.filter(s=>wanted.includes(s.id)).map(s=>{
    if(structure||s.id==="initial"||s.id==="fresh-import-canonical")return s;
    // Only the two deliberately independent edits were removed, no new
    // command or identity is synthesized. The target bank's reduced edit
    // revision is 1 and undo group count 1.
    return {...s,revision:s.revision-2,undo:s.undo-2};
  });
  assert.deepEqual(stages.map(s=>s.id),wanted);return stages;
}
function compare(bank:Bank,c:ExpectedCase,groups:readonly PropertyGroup[],raw:NativeRaw):PropertyComparison {
  const stages=expectedStages(bank,groups), checks:PropertyCheck[]=[];
  const add=(stage:string,stepIndex:number,field:string,expected:unknown,actual:unknown)=>checks.push({stage,stepIndex,field,expected,actual});
  add("initial",0,"schema","qa025-native-observation-v1",raw.schema);
  add("initial",0,"seed",c.seed,raw.seed);
  add("initial",0,"groups",groups,raw.groups);
  add("initial",0,"ordered-stages",stages.map(s=>s.id),raw.rows.map(r=>r.stage));
  if(raw.rows.length!==stages.length||raw.rows.some((r,i)=>r.stage!==stages[i]?.id))return comparePropertyChecks(checks);
  const structure=groups.includes("structure");
  let previous:Row|undefined;
  let beforeAppend:State|undefined;
  let edited:State|undefined;
  for(const [index,row] of raw.rows.entries()){
    const s=stages[index]!,st=s.id;
    const a=(field:string,expected:unknown,actual:unknown)=>add(st,index,field,expected,actual);
    const state=row.after;
    const isFresh=st==="fresh-import-canonical";
    const expected=expectedModel(bank,c,s,structure);
    if(previous)a("before-continuity",previous.after,row.before);
    a("revision",s.revision,state.revision);
    a("lineage",!isFresh,state.sameLineage);
    a("document-id",`qa025-native-${c.seed}`,state.documentId);
    a("root-order",c.rootChildIds,state.rootChildIds);
    a("encoded-root-order",c.rootChildIds,state.document.rootChildIds);
    a("stable-preorder",preorder(expected,c.rootChildIds),state.orderedIds);
    a("encoded-preorder",preorder(expected,c.rootChildIds),state.document.blocks.map(b=>b.blockId));
    a("retired-ids",expected.retiredIds,state.retiredIds);
    for(const id of preorder(expected,c.rootChildIds)){
      const block=state.document.blocks.find(b=>b.blockId===id);
      a(`${id}.exists`,true,!!block);
      if(!block)continue;
      const isGroup=Object.hasOwn(expected.children,id);
      const level=expected.headingLevels[id];
      a(`${id}.type`,isGroup?"group":level===undefined?"paragraph":"heading",block.type);
      a(`${id}.children`,expected.children[id]??[],block.childIds);
      a(`${id}.properties`,level===undefined?{}:{level},block.properties);
      if(!isGroup) {
        a(`${id}.text`,expected.text[id],block.text);
        a(`${id}.mark-runs`,expected.marks[id],block.markRuns);
      }else{
        a(`${id}.no-text`,false,Object.hasOwn(block,"text"));
        a(`${id}.no-marks`,false,Object.hasOwn(block,"markRuns"));
      }
    }
    // Retain exact bytes from the real codec, not reconstructed canonical bytes.
    const decoded=JSON.parse(Buffer.from(state.canonicalHex,"hex").toString("utf8"));
    a("actual-canonical-identity",state.document,decoded);
    a("history.undo",s.undo,state.history.undo);
    a("history.redo",s.redo,state.history.redo);
    a("history.barrier",null,state.history.barrier);
    a("history.eviction",null,state.history.evictedThrough);
    a("history.typing",false,state.history.typingActive);
    a("intake.barrier",null,state.intake.barrier);
    a("intake.eviction",null,state.intake.evictedThrough);
    a("outbound.gap",null,state.outbound.gap);
    if(st==="initial"){
      a("history.empty-undo",null,state.history.undoTop);a("history.empty-redo",null,state.history.redoTop);
      a("history.empty-charge",0,state.history.logicalBytes);
      a("intake.empty",[],state.intake.entries);a("outbound.empty",[],state.outbound.entries);
      a("alternate-canonical",state.canonicalHex,raw.inputControls.alternateCanonicalHex);
      a("alternate-equal",true,raw.inputControls.sameCanonical);
      a("alternate-lineage",true,raw.inputControls.distinctAlternateLineage);
      a("alternate-fresh-revision",0,raw.inputControls.alternateRevision);
      const version=raw.inputControls.unsupportedVersion as Record<string,unknown>;
      const shape=raw.inputControls.unknownShape as Record<string,unknown>;
      a("unsupported-version.kind","rejected",version.kind);a("unsupported-version.class","schema-mismatch",version.class);
      a("unsupported-version.reason","unsupported-format-version",version.reason);a("unsupported-version.opened",false,version.opened);
      a("unknown-field.kind","rejected",shape.kind);a("unknown-field.class","schema-mismatch",shape.class);
      a("unknown-field.reason","unsupported-format-field",shape.reason);a("unknown-field.opened",false,shape.opened);
    } else if(isFresh) {
      a("fresh.kind","fresh-import",row.result?.kind);
      a("fresh-distinct-lineage",true,row.result?.distinctLineage);
      a("fresh-canonical-equal",true,row.result?.sameCanonical);
      a("original-preserved",true,row.result?.originalPreserved);
      a("fresh-exact-bytes",previous?.after.canonicalHex,state.canonicalHex);
      a("fresh.no-history-charge",0,state.history.logicalBytes);
      a("fresh.no-history-top",null,state.history.undoTop);a("fresh.no-redo-top",null,state.history.redoTop);
      a("fresh.no-intake",[],state.intake.entries);a("fresh.no-outbound",[],state.outbound.entries);
    } else if(s.refusal) {
      a("result.kind","rejected",row.result?.kind);
      a("result.class",s.refusal.class,row.result?.class);
      a("result.reason",s.refusal.reason,row.result?.reason);
      a("result.operation-index",s.refusal.operationIndex,row.result?.operationIndex);
      a("refusal.atomic-state",row.before,state);
      a("refusal.snapshot-identity",true,row.sameSnapshot);
      a("refusal.handoff-identity",true,row.sameHandoffIdentity);
    } else {
      a("result.kind","changed",row.result?.kind);
      a("result.base-revision",s.revision-1,row.result?.baseRevision);
      a("result.revision",s.revision,row.result?.revision);
      a("accepted-new-snapshot",false,row.sameSnapshot);
      a("accepted-new-handoff",false,row.sameHandoffIdentity);
      if(st==="insert-group-and-paragraph"){
        a("ordered-insert-effects",[
          {operationIndex:0,effect:{kind:"insert",id:"G3",parent:"G1",index:1}},
          {operationIndex:1,effect:{kind:"insert",id:"P3",parent:"G3",index:0}},
        ],row.result?.effects);
      }else if(st==="move-group"){
        a("ordered-move-effect",[{operationIndex:0,effect:{kind:"move",id:"G3",fromParent:"G1",fromIndex:1,toParent:"G2",toIndex:1}}],row.result?.effects);
      }else if(st==="append-mark"){
        beforeAppend=row.before;edited=state;
        a("ordered-edit-effects",[
          {operationIndex:0,effect:{kind:"text-splice",id:"P1",fromByte:c.p1Length[0],toByte:c.p1Length[0],text:c.suffix}},
          {operationIndex:1,effect:{kind:"mark",id:"P1",fromByte:0,toByte:1,mark:"bold",action:"Apply"}},
        ],row.result?.effects);
        const selection=row.result?.selection,requested=row.result?.requested;
        a("requested-caret",[c.selection.kind,c.selection.id,c.selection.affinity,c.selection.original],
          [requested?.kind,requested?.id,requested?.affinity,requested?.units]);
        a("mapped-caret",[c.selection.kind,c.selection.id,c.selection.affinity,c.selection.mapped],
          [selection?.kind,selection?.id,selection?.affinity,selection?.units]);
      }else if(st==="undo-append-mark"||st==="redo-append-mark"){
        const undo=st==="undo-append-mark";
        a("restored-model-bytes",undo?beforeAppend?.canonicalHex:edited?.canonicalHex,state.canonicalHex);
        a("replay-direction",undo?"undo":"redo",row.result?.replay?.direction);
        a("replay-no-ordinary-effects",[],row.result?.effects);
        a("replay-transaction-count",1,row.result?.replay?.transactions);
        a("replay-same-group-charge",edited?.history.logicalBytes,state.history.logicalBytes);
        a("replay-same-transferred-top",edited?.history.undoTop,undo?state.history.redoTop:state.history.undoTop);
        const selection=row.result?.selection;
        a("restored-returned-caret",[c.selection.kind,c.selection.id,c.selection.affinity,undo?c.selection.original:c.selection.mapped],
          [selection?.kind,selection?.id,selection?.affinity,selection?.units]);
      }
    }
    previous=row;
  }
  return comparePropertyChecks(checks);
}

function external(path:string):string {
  const absolute=resolve(path),rel=relative(ROOT,absolute);
  if(rel===""||(!rel.startsWith("..")&&!isAbsolute(rel)))throw new Error("external-output-required");
  return absolute;
}
function freshWrite(path:string,value:string|Uint8Array){writeFileSync(path,value,{flag:"wx"});}
const modes:PortableVariant[]=["original","alternate","unsupported-version","unknown-shape"];
async function main() {
  const [binaryArg,outputArg]=process.argv.slice(2);
  assert.equal(process.argv.length,4);
  assert.ok(binaryArg&&outputArg);
  const binary=external(binaryArg),output=external(outputArg);
  assert.equal(realpathSync(binary),binary);
  assert.ok(lstatSync(binary).isFile()&&!lstatSync(binary).isSymbolicLink());
  mkdirSync(output); // strict fresh external synthetic scope
  const oracle=await admitted();
  const receipt:Record<string,unknown>={schema:"qa025-native-property-run-v1",status:"Not run",scope:"Native original synthetic Stage A; browser Not run.",oracle:oracle.pin,registry:oracle.registry,binary:pin(readFileSync(binary)),cases:[]};
  const cases=receipt.cases as Record<string,unknown>[];
  let sequence=0;
  function execute(c:ExpectedCase,caseDir:string,groups:readonly PropertyGroup[]):{raw:NativeRaw;comparison:PropertyComparison;log:Record<string,unknown>}{
    const id=`${c.seed}-${++sequence}`;
    const inputPins=Object.fromEntries(modes.map(mode=>[mode,pin(readFileSync(join(caseDir,`${mode}.json`)))]));
    const args=[String(c.seed),String(c.p1Length[0]),String(c.p1InvalidByte),c.suffix,c.p3,groups.join(","),caseDir];
    const processResult=Bun.spawnSync([binary,...args],{
      cwd:caseDir,env:{PATH:"/usr/bin:/bin",LANG:"C.UTF-8",LC_ALL:"C.UTF-8",TZ:"UTC"},stdout:"pipe",stderr:"pipe",timeout:10000,maxBuffer:1024*1024,
    });
    const stdout=processResult.stdout,stderr=processResult.stderr;
    freshWrite(join(output,`${id}.stdout.json`),stdout);
    freshWrite(join(output,`${id}.stderr`),stderr);
    const log={id,seed:c.seed,groups:[...groups],exactPlan:{endByte:c.p1Length[0],badByte:c.p1InvalidByte,suffix:c.suffix,p3:c.p3},exit:processResult.exitCode,stdout:pin(stdout),stderr:pin(stderr),inputPins};
    assert.deepEqual(Object.fromEntries(modes.map(mode=>[mode,pin(readFileSync(join(caseDir,`${mode}.json`)))])),inputPins);
    assert.equal(processResult.exitCode,0,`native-exit:${id}`);
    assert.equal(stderr.byteLength,0,`native-stderr:${id}`);
    const raw=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(stdout)) as NativeRaw;
    assert.ok(Array.isArray(raw.rows)&&raw.rows.length<=12);
    const comparison=compare(oracle.bank,c,groups,raw);
    return {raw,comparison,log};
  }
  try {
    for(const c of oracle.bank.cases){
      const generated=generatePropertyCase(c.seed);
      // Original bank pins generation choices separately from product output.
      for(const key of Object.keys(generated) as (keyof PropertyCase)[])assert.deepEqual(generated[key],c[key],key);
      const caseDir=join(output,`case-${c.seed}`);mkdirSync(caseDir);
      for(const mode of modes)freshWrite(join(caseDir,`${mode}.json`),portableInput(generated,mode));
      const actual=execute(c,caseDir,PROPERTY_GROUPS);
      cases.push({seed:c.seed,generated:generated,actual:actual.log,comparison:actual.comparison});
      if(actual.comparison.status!=="Pass")throw new Error(`native-property-divergence:${c.seed}`);
    }
    // Deliberate COPY-ONLY lost-append contrast; never changes actual receipt.
    const c=oracle.bank.cases[0]!,caseDir=join(output,`case-${c.seed}`);
    const full=execute(c,caseDir,PROPERTY_GROUPS);assert.equal(full.comparison.status,"Pass");
    function lost(raw:NativeRaw):PropertyComparison{
      const copy=structuredClone(raw),row=copy.rows.find(x=>x.stage==="append-mark");
      assert.ok(row);
      const block=row.after.document.blocks.find(x=>x.blockId==="P1");assert.ok(block);
      block.text=c.shrinkCopiedDivergence.copiedObserved;
      return compare(oracle.bank,c,copy.groups as PropertyGroup[],copy);
    }
    const failure=lost(full.raw);assert.equal(failure.status,"Fail");
    if(failure.status!=="Fail")throw new Error("missing-copied-contrast");
    assert.deepEqual(failure.signature,{stage:c.shrinkCopiedDivergence.stage,field:c.shrinkCopiedDivergence.field,code:"value-mismatch"});
    const replayLogs:unknown[]=[];
    const shrunk=await shrinkPropertyFailure(PROPERTY_GROUPS,failure,async groups=>{
      if(!groups.includes("append")){replayLogs.push({groups,status:"Inapplicable",reason:"original-target-group-absent"});return {status:"Inapplicable"};}
      const actual=execute(c,caseDir,groups);assert.equal(actual.comparison.status,"Pass","unmodified-reduced-observation");
      const differing=lost(actual.raw);replayLogs.push({groups,actual:actual.log,unmodified:actual.comparison,copied:differing});
      return differing;
    });
    assert.deepEqual(shrunk.minimalGroups,["append"]);
    assert.equal(shrunk.failure.stepIndex,1);
    const final=execute(c,caseDir,shrunk.minimalGroups);assert.equal(final.comparison.status,"Pass");
    const finalRow=final.raw.rows.find(r=>r.stage==="append-mark")!;assert.ok(finalRow);
    assert.equal(finalRow.after.revision,c.shrinkCopiedDivergence.freshReplayRevision);
    assert.equal(finalRow.after.history.undo,c.shrinkCopiedDivergence.freshUndoGroups);
    assert.deepEqual([...finalRow.after.orderedIds].sort(),[...c.shrinkCopiedDivergence.freshIds].sort());
    assert.deepEqual(lost(final.raw),shrunk.failure);
    receipt.shrink={seed:c.seed,syntheticCopyOnly:true,originalActual:full.log,originalUnmodified:full.comparison,
      result:shrunk,replayLogs,finalActual:final.log,finalUnmodified:final.comparison,copiedFinal:lost(final.raw)};
    receipt.status="Pass";
  } catch(error){
    receipt.status="Fail";
    receipt.failure=error instanceof Error?error.message:"unknown-observation-failure";
  }
  freshWrite(join(output,"receipt.json"),JSON.stringify(receipt,null,2)+"\n");
  console.log(JSON.stringify({status:receipt.status,cases:cases.length,actualInvocations:sequence,receipt:pin(readFileSync(join(output,"receipt.json")))}));
  if(receipt.status!=="Pass")process.exitCode=1;
}
await main();
