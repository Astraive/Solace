/** Research-only framing for exact admitted synthetic SDP1/SCP1 fixtures.
 * No product dispatch/export authority. Existing typed bytes stay authoritative. */
export const MAX_RAW = 4096, MAX_PACKED = 8192, HEADER = 16;
const MAGIC = [83,67,70,49]; // SCF1
const typedMagic = {1:[83,68,80,49],2:[83,67,80,49]};
const refuse = code => { throw new Error(code); };
export function typedShape(value, role) {
  if (!(value instanceof Uint8Array) || value.byteLength < 12 || value.byteLength > MAX_RAW)
    refuse("raw-extent");
  const expected = typedMagic[role];
  if (!expected || !expected.every((b,i)=>value[i]===b)) refuse("raw-role");
  const v = new DataView(value.buffer,value.byteOffset,value.byteLength);
  if (v.getUint16(4,true)!==1 || v.getUint16(6,true)!==0 || v.getUint32(8,true)!==value.byteLength) refuse("raw-header");
  return value;
}
export function baselineCopy(value,role) { return typedShape(value,role).slice(); }
export function admitExact(actual,expected) {
  if (!(actual instanceof Uint8Array) || !(expected instanceof Uint8Array) || actual.byteLength!==expected.byteLength ||
      !actual.every((byte,i)=>byte===expected[i])) refuse("semantic-drift");
  return actual;
}
async function streamBytes(bytes, ctor, max, extentCode, exact=null) {
  let transform;
  try { transform=new ctor("deflate-raw"); } catch { refuse("unsupported-compression"); }
  // No Response.arrayBuffer over an unbounded decompression. Stop reading
  // before storing a byte past the deliberately small research allowance.
  const reader=new Blob([bytes]).stream().pipeThrough(transform).getReader();
  const out=new Uint8Array(max);let at=0;
  try {
    for (;;) {
      let r;try {r=await reader.read();} catch {refuse("compression-stream");}
      if (r.done) break;
      if (!(r.value instanceof Uint8Array)||r.value.byteLength>max-at) {
        try {await reader.cancel();} catch { /* finite refusal */ }
        refuse(extentCode);
      }
      out.set(r.value,at);at+=r.value.byteLength;
    }
  } finally {reader.releaseLock();}
  if (exact!==null && at!==exact) refuse(extentCode);
  return out.slice(0,at);
}
export async function pack(value,role) {
  const raw=typedShape(value,role);
  const body=await streamBytes(raw,globalThis.CompressionStream,MAX_PACKED,"packed-extent");
  if (!body.byteLength) refuse("packed-extent");
  const frame=new Uint8Array(HEADER+body.byteLength), v=new DataView(frame.buffer);
  frame.set(MAGIC);v.setUint16(4,1,true);v.setUint8(6,role);v.setUint8(7,0);
  v.setUint32(8,raw.byteLength,true);v.setUint32(12,body.byteLength,true);frame.set(body,HEADER);
  return frame;
}
export async function unpack(frame,role) {
  if (!(frame instanceof Uint8Array)||frame.byteLength<=HEADER||frame.byteLength>HEADER+MAX_PACKED) refuse("frame-extent");
  if (!MAGIC.every((byte,i)=>frame[i]===byte)) refuse("frame-magic");
  const v=new DataView(frame.buffer,frame.byteOffset,frame.byteLength);
  if (v.getUint16(4,true)!==1) refuse("unsupported-version");
  if (!typedMagic[role]||v.getUint8(6)!==role) refuse("wrong-role");
  if (v.getUint8(7)!==0) refuse("frame-reserved");
  const rawLength=v.getUint32(8,true),packedLength=v.getUint32(12,true);
  if (rawLength<12||rawLength>MAX_RAW||packedLength!==frame.byteLength-HEADER) refuse("frame-extent");
  const decoded=await streamBytes(frame.subarray(HEADER),globalThis.DecompressionStream,rawLength,"unpacked-extent",rawLength);
  return typedShape(decoded,role);
}
