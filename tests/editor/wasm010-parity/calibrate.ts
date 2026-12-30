/** Actual captured observation copy tamper calibration. Never a runtime. */
import {readFileSync} from "node:fs";
import {audit} from "./compare";
import {check} from "./wire";
import {admitTarget} from "./registry";
import {compareTrace} from "../../../packages/test-kit/src/trace-assertions";
const path=Bun.argv[2];check(path&&Bun.argv.length===3,"usage");
const captured=readFileSync(path);
await admitTarget("rust-native-debug");
const segments:{expected:any;observed:any}[]=[];
const admitted=audit(captured,(expected,observed)=>segments.push({expected,observed}));check(admitted.status==="Pass","baseline");
check(segments.length===4,"shared-segment-count");
const initial=segments[0]!;
function shared(label:string,mutate:(copy:any)=>void,id:string,field:string,index:number){
 const copy=structuredClone(initial.observed);mutate(copy);
 const r=compareTrace(initial.expected,copy);
 check(r.status==="Fail"&&r.mismatch.stepId===id&&r.mismatch.stepIndex===index&&r.mismatch.field===field&&r.mismatch.code==="value-mismatch","shared."+label);
 console.log(JSON.stringify({calibration:label,status:"Pass",actualSharedComparatorRefusal:r.mismatch}));
}
shared("qa007-valid-mark-member-drift",a=>{a.steps[4].after.document.blocks.P3.markRuns[1].marks=["bold"]},
 "replace-and-format","after.document.blocks.P3.markRuns[1].marks.length",4);
shared("qa007-refused-index-drift",a=>{a.steps[5].result.refusal.operationIndex=0},
 "failed-staged-duplicate","result.refusal.operationIndex",5);
const equivalent=structuredClone(initial.observed);equivalent.steps[4].after.document.blocks.P3.markRuns[1].marks.reverse();
check(compareTrace(initial.expected,equivalent).status==="Pass","shared.mark-order-normalized");
console.log(JSON.stringify({calibration:"qa007-same-membership-order-normalized",status:"Pass"}));
const base=JSON.parse(captured.toString("utf8"));
function clone(){return structuredClone(base)}
function raw(v:any){return new TextEncoder().encode(JSON.stringify(v))}
function patch(s:string,needle:string,replacement:string){
 check(needle.length===replacement.length&&s.indexOf(needle)>=0&&s.indexOf(needle)===s.lastIndexOf(needle),"unique calibration bytes");
 return s.replace(needle,replacement);
}
function fail(label:string,mutate:(v:any)=>void,id:string|null,field:string,index:number|null,matched:number){
 const copy=clone();mutate(copy);const result=audit(raw(copy));
 check(result.status==="Fail","calibration."+label);
 check(result.stepId===id&&result.stepIndex===index&&result.field===field&&result.matched===matched,"calibration."+label+".firstDifference");
 console.log(JSON.stringify({calibration:label,status:"Pass",expectedRefusal:result}));
}
const marks="000000000600000002060000000a00000003";
fail("valid-mark-membership-drift",x=>{const r=x.steps[4].after;r.snapshotHex=patch(r.snapshotHex,marks,marks.slice(0,-2)+"01")},
 "replace-and-format","after.document.rows[4].markRuns[1].marks.length",4,4);
fail("valid-mark-span-drift",x=>{const r=x.steps[4].after;r.snapshotHex=patch(r.snapshotHex,marks,marks.replace("0a00000003","0900000003"))},
 "replace-and-format","after.document.rows[4].markRuns[1].endByte",4,4);
const splice="0200503306000000090000000400000077696e64";
fail("valid-compact-replaced-span-drift",x=>{const r=x.steps[4].result;r.responseHex=patch(r.responseHex,splice,splice.replace("09000000","08000000"))},
 "replace-and-format","result.response.records[0]",4,4);
fail("late-refusal-index-drift",x=>{const r=x.steps[5].result;r.diagnostic=r.diagnostic.replace("|1||","|0||")},
 "failed-staged-duplicate","result.refusal.operationIndex",5,5);
fail("actual-stage-count-drift",x=>{x.steps[4].result.operationCounts[1].textBytes--},
 "replace-and-format","result.operationCounts[1].textBytes",4,4);
fail("group-order-drift",x=>{x.steps[9].after.history.undo.reverse()},
 "undo-format","after.history.undo[0].firstRevision",9,9);
fail("specialized-replay-cause-drift",x=>{const r=x.steps[9].result;r.responseHex=r.responseHex.slice(0,-2)+"01"},
 "undo-format","result.response.cause",9,9);
fail("reordered-step",x=>{[x.steps[5],x.steps[6]]=[x.steps[6],x.steps[5]]},
 "failed-staged-duplicate","id",5,5);
fail("missing-final-step",x=>{x.steps.pop()},"redo-empty","id.missing-step",20,20);
fail("fresh-export-target-refusal-drift",x=>{x.exchange.badTargetDiagnostic="portable-encode-rejected|schema-mismatch|unsupported-format-version|core-validation-v1"},
 null,"exchange.badTargetDiagnostic",null,21);
const dup=captured.toString("utf8").replace('{"scope":','{"scope":"duplicate","scope":');
const duplicate=audit(new TextEncoder().encode(dup));
check(duplicate.status==="Fail"&&duplicate.field==="receipt.duplicateKey"&&duplicate.matched===0,"calibration.duplicate-json-key");
console.log(JSON.stringify({calibration:"duplicate-json-key",status:"Pass",expectedRefusal:duplicate}));
