/**
 * Original #136 verification-only, bounded byte reader for the actual frozen
 * SPS1/SCP1/SCR1 observation. This never applies edits, maps anchors, creates
 * history, decodes an editable document, or manufactures an observed row.
 * Scope is the fixed 21-step known synthetic trace; other record types refuse.
 */
const maxSealedBytes = 1024 * 1024;
const decoder = new TextDecoder("utf-8", {fatal:true, ignoreBOM:true});
export class InvalidWitness extends Error {
 constructor(readonly field:string) {super(field);}
}
export function check(condition:unknown, field:string): asserts condition {
 if(!condition) throw new InvalidWitness(field);
}
export function exactKeys(raw:unknown, keys:readonly string[], field:string): asserts raw is Record<string,unknown> {
 check(raw!==null && typeof raw==="object" && !Array.isArray(raw),field);
 const actual=Object.keys(raw as object).sort(); const expected=[...keys].sort();
 check(actual.length===expected.length && actual.every((v,i)=>v===expected[i]),field+".fields");
}
export function hexBytes(raw:unknown,name:string,max=maxSealedBytes): Uint8Array {
 check(typeof raw==="string" && raw.length<=max*2 && raw.length%2===0 && /^[0-9a-f]*$/.test(raw),name);
 const b=new Uint8Array(raw.length/2);
 for(let i=0;i<b.length;i++) b[i]=Number.parseInt(raw.slice(i*2,i*2+2),16);
 return b;
}
class Reader {
 private offset=0;
 private v:DataView;
 constructor(private bytes:Uint8Array,readonly field:string) {
  check(bytes.length<=maxSealedBytes,field+".limit");
  this.v=new DataView(bytes.buffer,bytes.byteOffset,bytes.byteLength);
 }
 get length(){return this.bytes.length}
 private need(n:number) {
  check(Number.isSafeInteger(n)&&n>=0&&n<=this.bytes.length-this.offset,this.field+".extent");
  const at=this.offset; this.offset+=n; return at;
 }
 u8(){return this.v.getUint8(this.need(1))}
 u16(){return this.v.getUint16(this.need(2),true)}
 u32(){return this.v.getUint32(this.need(4),true)}
 u64(){return this.v.getBigUint64(this.need(8),true).toString()}
 i64(){const n=this.v.getBigInt64(this.need(8),true);
  check(n>=BigInt(Number.MIN_SAFE_INTEGER)&&n<=BigInt(Number.MAX_SAFE_INTEGER),this.field+".integer");return Number(n)}
 bytesN(n:number){const at=this.need(n);return this.bytes.subarray(at,at+n)}
 bool(){const n=this.u8();check(n===0||n===1,this.field+".bool");return n===1}
 choice<T>(values:readonly T[]):T {
  const n=this.u8();check(n<values.length,this.field+".tag");return values[n]!;
 }
 string(n:number,max:number,min=0){
  check(n>=min&&n<=max,this.field+".stringExtent");
  try{return decoder.decode(this.bytesN(n));}catch{throw new InvalidWitness(this.field+".utf8")}
 }
 id(){return this.string(this.u16(),256,1)}
 text(){return this.string(this.u32(),maxSealedBytes)}
 // Small known fixture admission. Limits are verifier-local, not engine limits.
 list<T>(get:()=>T,max=1024){const n=this.u32();check(n<=max,this.field+".listCount"); return Array.from({length:n},get)}
 magic(value:string){check(this.string(4,4)===value,this.field+".magic")}
 end(){check(this.offset===this.bytes.length,this.field+".trailing")}
 part(n:number, name:string){return new Reader(this.bytesN(n),this.field+"."+name)}
}
function prefix(r:Reader, magic:string) {
 r.magic(magic);check(r.u16()===1&&r.u16()===0,r.field+".versionFlags");
 check(r.u32()===r.length,r.field+".total");
}
function context(r:Reader) {
 const stamp=r.u64();check(stamp!=="0",r.field+".stamp");
 return {stamp,documentId:r.id(),schema:{id:r.id(),version:r.u32()},validationProfile:r.id(),segmentationProfile:r.id(),revision:r.u64()};
}
function marks(r:Reader,allowEmpty=false){
 const n=r.u8();check(n<=3&&(n!==0||allowEmpty),r.field+".marks");
 return [...(n&1?["bold"]:[]),...(n&2?["emphasis"]:[])];
}
function runs(r:Reader,allowEmpty=false){
 return r.list(()=>{const startByte=r.u32(),endByte=r.u32();
  check(endByte>startByte,r.field+".markExtent");return {startByte,endByte,marks:marks(r,allowEmpty)};});
}
function body(r:Reader,withChildren:boolean){
 const type=r.choice(["group","paragraph","heading"] as const), level=r.u8();
 check(type==="heading"?level>=1&&level<=6:level===0,r.field+".headingLevel");
 const childIds=withChildren?r.list(()=>r.id()):[];
 const rawText=r.text(),markRuns=runs(r);
 check(type!=="group"||(rawText===""&&markRuns.length===0),r.field+".groupBody");
 check(type==="group"||childIds.length===0,r.field+".leafChildren");
 if(type!=="group"){
  const b=new TextEncoder().encode(rawText);
  let end=0;let previous:string[]|null=null;
  const scalar=(i:number)=>i<=b.length&&(i===b.length||((b[i]!&0xc0)!==0x80));
  for(const item of markRuns) {
   check(item.startByte>=end&&scalar(item.startByte)&&scalar(item.endByte),r.field+".markRange");
   check(!(previous&&item.startByte===end&&previous.join(",")===item.marks.join(",")),r.field+".markCoalesce");
   end=item.endByte;previous=item.marks;
  }
 }
 return {type,properties:type==="heading"?{level}:{},childIds,text:type==="group"?null:rawText,markRuns};
}
export function snapshot(raw:unknown,field:string){
 const r=new Reader(hexBytes(raw,field),field);prefix(r,"SPS1");const ctx=context(r);
 const rootChildIds=r.list(()=>r.id()),rows=r.list(()=>({id:r.id(),...body(r,true)}));
 r.end();
 const parent=new Map<string,string|null>();
 for(const id of rootChildIds){check(!parent.has(id),field+".roots");parent.set(id,null)}
 for(const row of rows)for(const id of row.childIds){check(!parent.has(id),field+".parent");parent.set(id,row.id)}
 const byId=new Map(rows.map(row=>[row.id,row]));
 check(byId.size===rows.length&&parent.size===rows.length,field+".membership");
 // Structural read-only verification: traverse captured references, check
 // actual preorder/reachability; neither reorder rows nor create model.
 const seen:string[]=[];const reached=new Set<string>();const pending=[...rootChildIds].reverse();
 while(pending.length){
  const id=pending.pop()!;
  check(seen.length<rows.length&&!reached.has(id),field+".reachability");reached.add(id);
  const row=byId.get(id);check(row,field+".reachableId");seen.push(id);
  pending.push(...[...row.childIds].reverse());
 }
 check(seen.length===rows.length&&rows.every((row,i)=>row.id===seen[i]),field+".preorder");
 return {context:ctx,rootChildIds,rows:rows.map(row=>({id:row.id,parent:parent.get(row.id),type:row.type,
  properties:row.properties,childIds:row.childIds,text:row.text,markRuns:row.markRuns})),projectionBytes:r.length};
}
function endpoint(r:Reader){
 return {blockId:r.id(),byteOffset:r.u32(),utf16CodeUnit:r.u32(),graphemeOrdinal:r.u32(),
         affinity:r.choice(["before","after"] as const),adjusted:r.bool(),lastMechanicalByte:r.u32()};
}
function role(r:Reader){return r.choice(["caret","anchor","focus"] as const)}
function unresolvedReason(r:Reader){return r.choice(["DeletedBlock","DeletedAncestor","SpecializedMappingUnavailable","HistoryRestoreUnavailable"] as const)}
function mapping(r:Reader,revision:string){
 const k=r.choice(["absent","caret","range","unresolved"] as const);
 switch(k){
 case "absent": return {kind:k,revision};
 case "caret": return {kind:k,revision,anchor:endpoint(r)};
 case "range":{
  const anchor=endpoint(r),focus=endpoint(r),direction=r.choice(["forward","backward","collapsed"] as const);
  // SPS/SCP carry the actual native direction and endpoints. Normalized order
  // in QA007 is a field projection of these observed roles, not anchor mapping.
  return {kind:k,revision,anchor,focus,direction,normalized:{start:direction==="backward"?focus:anchor,end:direction==="backward"?anchor:focus}};
 }
 case "unresolved":{
  const n=r.u8();check(n===1||n===2,r.field+".affectedCount");
  const affected=Array.from({length:n},()=>({role:role(r),reason:unresolvedReason(r)}));
  check(new Set(affected.map(x=>x.role)).size===n,r.field+".affectedRoles");
  const surviving=r.bool()?{role:role(r),endpoint:endpoint(r)}:null;
  return {kind:k,revision,affected,surviving};
 }
 }
}
export function selection(raw:unknown,rev:string,field:string){
 const r=new Reader(hexBytes(raw,field),field);const v=mapping(r,rev);r.end();return v;
}
export function normalized(raw:unknown,field:string){
 const r=new Reader(hexBytes(raw,field),field);const v={start:endpoint(r),end:endpoint(r)};r.end();return v;
}
export function adoption(raw:unknown,field:string){
 const r=new Reader(hexBytes(raw,field),field);r.magic("SDA1");
 check(r.u8()===1&&r.u8()===2&&r.u16()===r.length&&r.length<=4096,field+".header");
 const ctx=context(r);const revision=r.u64();check(revision===ctx.revision,field+".revision");r.end();
 return {context:ctx,revision,bytes:r.length};
}
export function diagnostic(raw:unknown,field:string){
 check(typeof raw==="string"&&new TextEncoder().encode(raw).length<=1024,field+".limit");
 const p=raw.split("|"); check(p.length===8&&p[0]==="dispatch-rejected"&&p[1]==="core",field+".kind");
 check(/^[a-z0-9-]+$/.test(p[2]!)&&/^[a-z0-9-]+$/.test(p[3]!)&&/^[a-z0-9-]+$/.test(p[4]!),field+".finite");
 const idx=p[5]===""?null:Number(p[5]);check(idx===null||(/^\d+$/.test(p[5]!)&&Number.isSafeInteger(idx)&&idx>=0&&idx<=1023&&String(idx)===p[5]),field+".index");
 // The sealed fixture has only core non-quota errors.
 check(p[6]=== ""&&p[7]==="",field+".quota");
 return {class:p[2],reason:p[3],profile:p[4],operationIndex:idx,quota:null};
}
function parent(r:Reader){return r.bool()?r.id():"root";}
function listText(values:readonly string[],sep=","){return values.length?values.join(sep):"-"}
function adjustment(r:Reader){
 const start=r.u32(),end=r.u32(); check(start<=end,r.field+".adjustmentExtent");
 const items=runs(r,true); let at=start;
 for(const run of items){check(run.startByte===at&&run.endByte<=end,r.field+".adjustmentCoverage");at=run.endByte;}
 check(at===end,r.field+".adjustmentCoverage");
 return `${start}..${end}:${listText(items.map(m=>`${m.startByte}..${m.endByte}:${listText(m.marks)}`),";")}`;
}
function record(r:Reader,tag:number){
 const id=r.id();
 switch(tag){
 case 1:{const p=parent(r),index=r.u32(),b=body(r,false);
  const markList=listText(b.markRuns.map(m=>`${m.startByte}..${m.endByte}:${listText(m.marks)}`),";");
  const prop=b.type==="heading"?`level=${b.properties.level}`:"-";
  return {kind:"insert",literal:`insert|${p}|${index}|${id}|${b.type}|${prop}|-|${b.text??"-"}|${markList}`};}
 case 2:{const oldP=parent(r),oldIndex=r.u32(),newP=parent(r),newIndex=r.u32();
  return {kind:"move",literal:`move|${id}|${oldP}|${oldIndex}|${newP}|${newIndex}`};}
 case 3:{const p=parent(r),index=r.u32(),removed=r.list(()=>r.id());check(removed[0]===id,r.field+".removedRoot");
  return {kind:"delete",literal:`delete|${id}|${p}|${index}|${listText(removed)}`};}
 case 4:{const start=r.u32(),end=r.u32(),text=r.text(),adj=r.list(()=>adjustment(r));
  check(start<=end,r.field+".spliceExtent");return {kind:"text-splice",literal:`splice|${id}|${start}..${end}|${text}|${listText(adj,";")}`};}
 case 5:return {kind:"mark-runs",literal:`marks|${id}|${adjustment(r)}`};
 case 6:{
  const entries=r.list(()=>{const k=r.id();
   // This sealed review-core fixture has only actual heading-level integer.
   check(k==="level"&&r.u8()===3,r.field+".knownProperty");return `${k}=${r.i64()}`;});
  check(entries.length===1,r.field+".propertyEntries");
  return {kind:"properties",literal:`properties|${id}|${listText(entries,";")}`};
 }
 default: throw new InvalidWitness(r.field+".recordTag");
 }
}
export function response(raw:unknown,field:string){
 const bytes=hexBytes(raw,field),r=new Reader(bytes,field);
 const magic=decoder.decode(bytes.subarray(0,4));
 if(magic==="SCR1"){
  r.magic("SCR1");check(r.u8()===1&&r.u8()===1&&r.u16()===r.length&&r.length<=4096,field+".recoveryHeader");
  const ctx=context(r),successor=r.u64(),causeTag=r.u8();
  check(causeTag>=1&&causeTag<=4&&BigInt(successor)===BigInt(ctx.revision)+1n,field+".recoveryContext");
  r.end();return {kind:"snapshot-required" as const,context:ctx,successor,cause:["delta-limit","compact-mapping-unavailable","compact-output-unavailable","compact-projection-inconsistent"][causeTag-1],bytes:r.length};
 }
 prefix(r,"SCP1");
 const kind=r.choice(["no-change","changed"] as const),ctx=context(r),successor=r.u64();
 check(BigInt(successor)===BigInt(ctx.revision)+(kind==="changed"?1n:0n),field+".successor");
 const rootListChanged=r.bool(),affectedBlockIds=r.list(()=>r.id());
 check(new Set(affectedBlockIds).size===affectedBlockIds.length,field+".affectedUnique");
 const actualSelection=mapping(r,successor);
 const records=r.list(()=>{const tag=r.u8(),sub=r.part(r.u32(),"record");const v=record(sub,tag);sub.end();return v});
 check(kind==="changed"?records.length>0:(!rootListChanged&&!affectedBlockIds.length&&!records.length),field+".kind");
 r.end();return {kind,context:ctx,successor,rootListChanged,affectedBlockIds,selection:actualSelection,records,bytes:r.length};
}
function requestedEndpoint(r:Reader){
 const blockId=r.id(),unit=r.choice(["utf8-byte","utf16-code-unit","grapheme-ordinal"] as const),position=r.i64(),affinity=r.choice(["before","after"] as const);
 return {blockId,unit,position,affinity};
}
function requestSelection(r:Reader){
 const kind=r.choice(["absent","caret","range"] as const);
 if(kind==="absent") return {kind};
 const anchor=requestedEndpoint(r);
 return kind==="caret"?{kind,anchor}:{kind,anchor,focus:requestedEndpoint(r)};
}
function parentId(r:Reader){return r.bool()?r.id():null}
function target(r:Reader){const id=parentId(r);check(id!==null,r.field+".knownBlockTarget");return id}
function inputEdit(r:Reader,tag:number){
 if(tag===1){
  const parentIdValue=parentId(r),index=r.u32(),id=r.id(),block=body(r,false);
  return {kind:"insert",parentId:parentIdValue,index,block:{id,...block}};
 }
 if(tag===2) return {kind:"delete",blockId:target(r)};
 if(tag===3) return {kind:"move",blockId:target(r),parentId:parentId(r),index:r.u32()};
 const blockId=r.id();
 if(tag===4) return {kind:"replace-text",blockId,startByte:r.i64(),endByte:r.i64(),text:r.text()};
 if(tag===5) return {kind:"set-mark",blockId,startByte:r.i64(),endByte:r.i64(),mark:r.id(),active:!r.bool()};
 if(tag===6){
  const properties:Record<string,number>=Object.create(null);
  const count=r.u32();check(count===1,r.field+".knownPropertyCount");
  check(r.u8()===0,r.field+".knownPropertySet");const key=r.id();
  check(key==="level"&&r.u8()===3,r.field+".knownProperty");properties[key]=r.i64();
  return {kind:"set-properties",blockId,properties};
 }
 throw new InvalidWitness(r.field+".operationTag")
}
export function request(raw:unknown,field:string){
 const r=new Reader(hexBytes(raw,field),field);prefix(r,"SDP1");const ctx=context(r);
 // Exactly the independently authored command-intent known synthetic trace.
 check(r.u8()===0,field+".intent");
 const selected=requestSelection(r),n=r.u16();check(n<=1024,field+".operationCount");
 const edits=Array.from({length:n},()=>{const tag=r.u8(),sub=r.part(r.u32(),"operation");const v=inputEdit(sub,tag);sub.end();return v});
 r.end();return {context:ctx,intent:{kind:"command",typingRun:null},selected,edits,bytes:r.length};
}
