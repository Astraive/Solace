"""Deterministic original known portable documents and literal SDP1 commands.
No production codec/encoder invoked. The independent provenance pins exact
bytes, avoiding tracked multi-megabyte generated fixture snapshots.
"""
import json
import struct

def ident(s):
    b=s.encode("utf-8")
    return struct.pack("<H",len(b))+b

def text(s):
    b=s.encode("utf-8")
    return struct.pack("<I",len(b))+b

def command(doc,rev,target,caret,insert=None):
    scope=struct.pack("<Q",1)+ident(doc)+ident("solace.review-core")+struct.pack("<I",1)+ident("core-validation-v1")+ident("uax29-17.0.0-default-egc")+struct.pack("<Q",rev)
    intent=b"\x00"
    selection=b"\x01"+ident(target)+b"\x00"+struct.pack("<q",caret)+b"\x01"
    if insert is None:
        ops=struct.pack("<H",0)
    else:
        body=ident(target)+struct.pack("<qq",caret,caret)+text(insert)
        ops=struct.pack("<HBI",1,4,len(body))+body
    tail=scope+intent+selection+ops
    return b"SDP1"+struct.pack("<HHI",1,0,12+len(tail))+tail

def canonical(rows,doc):
    return json.dumps({"blocks":rows,"documentId":doc,"encoding":"utf8-json","format":"solace.document","formatVersion":1,"optionalFeatures":[],"requiredFeatures":[],"rootChildIds":[r["blockId"] for r in rows],"schema":{"id":"solace.review-core","version":1},"segmentationProfile":"uax29-17.0.0-default-egc","validationProfile":"core-validation-v1"},ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf-8")

def paragraph(identity,body):
    return {"blockId":identity,"childIds":[],"markRuns":[],"properties":{},"text":body,"type":"paragraph"}

def generate():
    result={}
    for key,n,t,doc in [("small",1000,500,"doc-patch-01k"),("large",5000,2500,"doc-patch-05k")]:
        target=f"p{t:06d}"
        rows=[paragraph(f"p{i:06d}",f"Entry {i:06d} seed 20261228") for i in range(1,n+1)]
        result[f"{key}-before.json"]=canonical(rows,doc)
        rows[t-1]["text"]+="!"
        result[f"{key}-after.json"]=canonical(rows,doc)
        rows[t-1]["text"]+="?"
        result[f"{key}-second.json"]=canonical(rows,doc)
        result[f"{key}-first.bin"]=command(doc,0,target,26,"!")
        result[f"{key}-same.bin"]=command(doc,1,target,27)
        result[f"{key}-second.bin"]=command(doc,1,target,27,"?")
    target="\ufeffP1"; doc="doc-patch-bom"
    result["bom-text-before.json"]=canonical([paragraph(target,"\ufeffink")],doc)
    result["bom-text-after.json"]=canonical([paragraph(target,"\ufeff\ufeffink")],doc)
    result["bom-text-command.bin"]=command(doc,0,target,3,"\ufeff")
    result["dense-empty.json"]=canonical([],"doc-patch-cap")
    return result
