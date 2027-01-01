/**
 * QA-025 test-only original finite input generation and comparison.
 * Never applies an edit, derives an engine history, chooses a binding or
 * executes input documents. Only the actual admitted runner observes state.
 */
export const PROPERTY_SEEDS = Object.freeze([1,2654435769,608135816,3735928559,2,4,16909060,1831565813] as const);
export const PROPERTY_GROUPS = Object.freeze(["structure","append","refusals","history"] as const);
export type PropertyGroup = typeof PROPERTY_GROUPS[number];
export type PropertySeed = typeof PROPERTY_SEEDS[number];
type Units = readonly [number,number,number];
type InputRowId = "P2" | "H1" | "G1" | "P1" | "G2";
const inputOrder = ["P2","H1","G1","P1","G2"] as const;
const literals: readonly { text: string; length: Units; badByte: number }[] = [
  {text:"AéZ",length:[4,3,3],badByte:2},
  {text:"Ae\u0301Z",length:[5,4,3],badByte:3},
  {text:"A🙂Z",length:[6,4,3],badByte:2},
  {text:"A👩‍💻Z",length:[13,7,3],badByte:2},
];
type Replace = Readonly<{kind:"ReplaceText"; id:"P1"|"P2"; fromByte:number; toByte:number; text:string}>;
type ApplyMark = Readonly<{kind:"ApplyMark"; id:"P1"; fromByte:0; toByte:1; mark:"bold"}>;
export type PropertyCase = Readonly<{
  seed:PropertySeed; draws:readonly [number,number,number,number]; variant:number;
  rootChildIds:readonly ["G1","G2","H1"] | readonly ["H1","G2","G1"];
  originalInputRowOrder:readonly InputRowId[];
  p1Text:string; p1Length:Units; p1InvalidByte:number;
  suffix:"!"|"?"; p3:"side"|"note";
  exactAppendMarkOperations:readonly [Replace,ApplyMark];
  exactRejectedLateScalarOperations:readonly [Replace,Replace];
}>;
function freeze<T>(value:T):T {
  // The generator creates all of these ordinary records/arrays itself.
  if(value!==null && typeof value==="object") {
    for(const child of Object.values(value)) freeze(child);
    Object.freeze(value);
  }
  return value;
}
export function generatePropertyCase(rawSeed:number):PropertyCase {
  if(!PROPERTY_SEEDS.includes(rawSeed as PropertySeed)) throw new TypeError("unregistered-property-seed");
  const seed=rawSeed as PropertySeed;
  let state=seed>>>0;
  function draw():number {
    state=(state^(state<<13))>>>0;
    state=(state^(state>>>17))>>>0;
    state=(state^(state<<5))>>>0;
    return state;
  }
  const draws=[draw(),draw(),draw(),draw()] as const;
  const variant=draws[0]%literals.length;
  const literal=literals[variant]!;
  const rootChildIds=draws[1]%2===0?["G1","G2","H1"] as const:["H1","G2","G1"] as const;
  const suffix=draws[2]%2===0?"!":"?";
  const p3=draws[3]%2===0?"side":"note";
  return freeze({
    seed,draws,variant,rootChildIds,originalInputRowOrder:[...inputOrder],
    p1Text:literal.text,p1Length:[...literal.length] as Units,p1InvalidByte:literal.badByte,suffix,p3,
    exactAppendMarkOperations:[
      {kind:"ReplaceText",id:"P1",fromByte:literal.length[0],toByte:literal.length[0],text:suffix},
      {kind:"ApplyMark",id:"P1",fromByte:0,toByte:1,mark:"bold"},
    ],
    exactRejectedLateScalarOperations:[
      {kind:"ReplaceText",id:"P2",fromByte:0,toByte:1,text:"K"},
      {kind:"ReplaceText",id:"P1",fromByte:literal.badByte,toByte:literal.badByte,text:"X"},
    ],
  });
}
export type PortableVariant="original"|"alternate"|"unsupported-version"|"unknown-shape";
/** Construct only original input data. Canonical output is never predicted here. */
export function portableInput(input:PropertyCase,variant:PortableVariant):string {
  const c=generatePropertyCase(input.seed);
  if(!equalJson(c,input)) throw new TypeError("invalid-property-case");
  if(!["original","alternate","unsupported-version","unknown-shape"].includes(variant)) throw new TypeError("invalid-portable-variant");
  const group=(blockId:string,childIds:readonly string[])=>({blockId,type:"group",childIds,properties:{}});
  const para=(blockId:string,text:string)=>({blockId,type:"paragraph",childIds:[],properties:{},text,markRuns:[]});
  const rows={
    G1:group("G1",["P1"]),G2:group("G2",["P2"]),
    P1:para("P1",c.p1Text),P2:para("P2","keep"),
    H1:{blockId:"H1",type:"heading",childIds:[],properties:{level:2},text:"Title",markRuns:[]},
  };
  const order=variant==="alternate"?[...c.originalInputRowOrder].reverse():c.originalInputRowOrder;
  const doc={
    format:"solace.document",formatVersion:variant==="unsupported-version"?2:1,
    encoding:"utf8-json",schema:{id:"solace.review-core",version:1},
    validationProfile:"core-validation-v1",segmentationProfile:"uax29-17.0.0-default-egc",
    documentId:`qa025-native-${c.seed}`,requiredFeatures:[],optionalFeatures:[],
    rootChildIds:c.rootChildIds,blocks:order.map(id=>rows[id]),
    ...(variant==="unknown-shape"?{unsupportedPropertyTraceField:true}:{}),
  };
  return JSON.stringify(doc,null,variant==="alternate"?0:2)+"\n";
}

/** Ordered diagnostic checks over bounded neutral data from an admitted runner. */
export type PropertyCheck=Readonly<{stage:string;stepIndex:number;field:string;expected:unknown;actual:unknown}>;
export type FailureSignature=Readonly<{stage:string;field:string;code:"value-mismatch"}>;
export type PropertyFailure=Readonly<{status:"Fail";signature:FailureSignature;stepIndex:number;expected:unknown;actual:unknown}>;
export type PropertyComparison=Readonly<{status:"Pass"}>|PropertyFailure;
// Exact array order and scalar sequence, object order only nonsemantic.
// Inputs are trusted finite JSON data, not arbitrary objects or hostile proxies.
function equalJson(a:unknown,b:unknown):boolean {
  if(a===null || b===null) return a===b;
  if(typeof a!==typeof b) return false;
  if(typeof a==="string"||typeof a==="boolean") return Object.is(a,b);
  if(typeof a==="number") return Number.isFinite(a)&&Number.isFinite(b)&&Object.is(a,b);
  if(typeof a!=="object"||typeof b!=="object") return false;
  if(Array.isArray(a)||Array.isArray(b))
    return Array.isArray(a)&&Array.isArray(b)&&a.length===b.length&&a.every((v,i)=>Object.hasOwn(b,i)&&equalJson(v,b[i]));
  const x=a as Record<string,unknown>,y=b as Record<string,unknown>;
  const k=Object.keys(x).sort(),l=Object.keys(y).sort();
  return k.length===l.length&&k.every((key,i)=>key===l[i]&&equalJson(x[key],y[key]));
}
export function comparePropertyChecks(checks:readonly PropertyCheck[]):PropertyComparison {
  if(!checks.length||checks.length>4096) throw new TypeError("invalid-property-checks");
  for(const c of checks) {
    if(!Number.isSafeInteger(c.stepIndex)||c.stepIndex<0||!c.stage||!c.field) throw new TypeError("invalid-property-check");
    if(!equalJson(c.expected,c.actual)) return {
      status:"Fail",signature:{stage:c.stage,field:c.field,code:"value-mismatch"},stepIndex:c.stepIndex,
      expected:c.expected===undefined?{missing:true}:c.expected,actual:c.actual===undefined?{missing:true}:c.actual,
    };
  }
  return {status:"Pass"};
}
export type ReplayComparison=PropertyComparison|Readonly<{status:"Inapplicable"}>;
export type ShrinkAttempt=Readonly<{groups:readonly PropertyGroup[];result:ReplayComparison;retained:boolean}>;
export type ShrinkResult=Readonly<{
  originalGroups:readonly PropertyGroup[];originalFailure:PropertyFailure;
  minimalGroups:readonly PropertyGroup[];failure:PropertyFailure;attempts:readonly ShrinkAttempt[];
  scope:"bounded-whole-group-1-minimal";
}>;
function orderedGroups(groups:readonly PropertyGroup[]):boolean {
  return groups.length<=PROPERTY_GROUPS.length&&groups.every((g,i)=>
    PROPERTY_GROUPS.includes(g)&&(i===0||PROPERTY_GROUPS.indexOf(groups[i-1]!)<PROPERTY_GROUPS.indexOf(g)));
}
function sameSignature(a:FailureSignature,b:FailureSignature):boolean {
  return a.stage===b.stage&&a.field===b.field&&a.code===b.code;
}
/**
 * Deterministic greedy group removal, 1-minimal within admitted replay.
 * Each replay callback must actually re-open the same original case and run
 * the unchanged command groups. Inapplicable, different failure and Pass
 * cannot retain a reduction. No command rewriting or global minimality.
 */
export async function shrinkPropertyFailure(
  groups:readonly PropertyGroup[],original:PropertyFailure,
  replay:(groups:readonly PropertyGroup[])=>Promise<ReplayComparison>,
):Promise<ShrinkResult> {
  if(!orderedGroups(groups)||!groups.length||original.status!=="Fail") throw new TypeError("invalid-shrink-input");
  const originalGroups=Object.freeze([...groups]);
  let minimal=originalGroups;
  let failure=original;
  const attempts:ShrinkAttempt[]=[];
  for(;;) {
    let retained=false;
    for(let i=minimal.length-1;i>=0;i--) {
      if(attempts.length>=32) throw new Error("shrink-budget-exhausted");
      const candidate=Object.freeze(minimal.filter((_,j)=>i!==j));
      const result=await replay(candidate);
      const keep=result.status==="Fail"&&sameSignature(original.signature,result.signature);
      attempts.push({groups:candidate,result,retained:keep});
      if(keep&&result.status==="Fail") {minimal=candidate;failure=result;retained=true;break;}
    }
    if(!retained) break;
  }
  return {originalGroups,originalFailure:original,minimalGroups:minimal,failure,attempts,
    scope:"bounded-whole-group-1-minimal"};
}
