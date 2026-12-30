"""Independent small static fixture/transport review, no engine/generator."""
import argparse,hashlib,json,pathlib,struct,subprocess
if not __debug__:raise RuntimeError("optimized-python-refused")
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("--measured-source",type=pathlib.Path,required=True)
parser.add_argument("--materialized-fixtures",type=pathlib.Path,required=True)
args=parser.parse_args()
root=args.measured_source.resolve();bank=args.materialized_fixtures.resolve()
r=json.loads((root/'benchmarks/wasm/fixture-pins-v1.json').read_bytes())
old=json.loads((root/'benchmarks/codec/fixture-pins-v1.json').read_bytes())
sha=lambda b:hashlib.sha256(b).hexdigest()
pin=lambda b:dict(bytes=len(b),sha256=sha(b))
ep=lambda d:{k:d[k] for k in ('bytes','sha256')}
for path,want in r['sourcePins'].items():
 b=subprocess.check_output(['git','-C',str(root),'show',r['acceptedSourceRevision']+':'+path])
 assert pin(b)==want
def u16(n):return struct.pack('<H',n)
def u32(n):return struct.pack('<I',n)
def u64(n):return struct.pack('<Q',n)
def i64(n):return struct.pack('<q',n)
def id(s):b=s.encode();return u16(len(b))+b
def tx(s):b=s.encode();return u32(len(b))+b
def frame(magic,b):return magic+u16(1)+u16(0)+u32(12+len(b))+b
for p in r['fixtures']:
 n=p['size'];e=p['edit'];stats=p['stats'];b=e['blockId'];i=e['sourceByteOffset'];j=i+1
 prior=next(q for q in old['fixtures'] if q['id']==p['fixtureId'])
 assert prior['portableBytes']==p['initialPortable']['bytes'] and prior['portableSha256']==p['initialPortable']['sha256']
 assert prior['planBytes']==p['plan']['bytes'] and prior['planSha256']==p['plan']['sha256']
 assert stats['groupBlocks']==32 and stats['groupBlocks']+stats['headingBlocks']+stats['paragraphBlocks']==n
 context=u64(1)+id(p['documentId'])+id('solace.review-core')+u32(1)+id('core-validation-v1')+id('uax29-17.0.0-default-egc')+u64(0)
 header=12+len(context)+4+4
 projection=header+18*n+2*(32*3+(n-32)*7)+stats['textBytes']+9*p['markRuns']
 assert projection==p['initialSnapshot']['bytes'] and projection+1==p['editedSnapshot']['bytes']
 # Fixed exact actual input shape and independent literal response math.
 op=id(b)+i64(i)+i64(i)+tx('!')
 command=frame(b'SDP1',context+b'\0\1'+id(b)+b'\0'+i64(i)+b'\1'+u16(1)+b'\4'+u32(len(op))+op)
 endpoint=id(b)+u32(j)*3+b'\1\0'+u32(j)
 selection=b'\1'+endpoint
 record=id(b)+u32(i)+u32(i)+tx('!')+u32(0)
 response=frame(b'SCP1',b'\1'+context+u64(1)+b'\0'+u32(1)+id(b)+selection+u32(1)+b'\4'+u32(len(record))+record)
 for raw,key in ((command,'command'),(response,'response'),(selection,'selection')):
  assert raw.hex()==p[key]['hex'] and pin(raw)==ep(p[key])
 # One pass through actual predeclared materialized files; no regeneration.
 for key,name in [('initialPortable',f'portable-rich-{n}.json'),('editedPortable',f'portable-edited-rich-{n}.json'),('initialSnapshot',f'snapshot-initial-rich-{n}.bin'),('editedSnapshot',f'snapshot-edited-rich-{n}.bin'),('command',f'edit-rich-{n}.bin'),('response',f'response-rich-{n}.bin')]:
  raw=(bank/name).read_bytes();assert pin(raw)==ep(p[key])
  if 'chunks' in p[key]:
   assert [{"offset":start,**pin(raw[start:start+1048576])} for start in range(0,len(raw),1048576)]==p[key]['chunks']
 a=(bank/f'portable-rich-{n}.json').read_bytes();d=(bank/f'portable-edited-rich-{n}.json').read_bytes()
 # Selected block is exact known unmarked paragraph; the complete
 # canonical byte sequence differs at the single appended ! only.
 text=e['expectedText'][:-1]
 literal=json.dumps({"blockId":b,"childIds":[],"markRuns":[],"properties":{},"text":text,"type":"paragraph"},sort_keys=True,separators=(',',':'),ensure_ascii=False).encode()
 pos=a.find(literal);assert pos>=0 and a.find(literal,pos+1)<0 and text.isascii() and len(text.encode())==i
 insert=pos+literal.index(b'"text":"')+len(b'"text":"')+i
 assert d==a[:insert]+b'!'+a[insert:]
 print(json.dumps({"size":n,"sourcePins":9,"independentSelectedBlock":b,"knownType":"paragraph","insertByte":i,"caretAfter":j,"canonicalBytes":[len(a),len(d)],"projectionBytes":[projection,projection+1],"commandBytes":len(command),"responseBytes":len(response),"allSixMaterializedPinsAndChunkPins":"Pass","scope":"static independent literal review, not runtime or performance"}))
