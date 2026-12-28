"""SQA-S0 original synthetic benchmark semantic plan generator, revision 1.
Not a portable codec, app, load test or performance measurement.
Expected digests refer to normalized input plan bytes, not to a real runtime.
Use --output to generate the six JSON files in an operator-selected directory;
without --output, independently regenerate and verify their byte identities only.
"""
import argparse
import hashlib
import json
from pathlib import Path

SEED=20261228
COUNTS=(1000,10000,50000)
# CORE-002 exact scalar sequence, not normalization or an OS/input assumption.
unicode_bytes=bytes.fromhex("4165cc81f09f91a9e2808df09f92bbd790d7915a")
assert len(unicode_bytes)==20
assert hashlib.sha256(unicode_bytes).hexdigest()=="7f42f02580c9dd42a91aee05db0eb8c9b6f623b62096556ad0144cac52a2f863"
mixed=unicode_bytes.decode("utf-8")
def dump(o):
    return (json.dumps(o,ensure_ascii=False,sort_keys=True,separators=(',',':'))+'\n').encode('utf8')
def paragraph(idx,text,marks=None,heading=False):
    return {'blockId':f'p{idx:06d}','type':'heading' if heading else 'paragraph','properties':{'level':2} if heading else {},'childIds':[],'text':text,'expectedMarks':marks or []}
def make(n,profile):
    rows=[]
    root=[]
    groups=[]
    if profile=='rich':
        # 16 nested group nodes plus 16 wide top-level group nodes.
        # Group count is included in n; valid hierarchy per CORE-001.
        groups=[{'blockId':f'g{i:02d}','type':'group','properties':{},'childIds':[]} for i in range(32)]
        for i in range(15): groups[i]['childIds'].append(groups[i+1]['blockId'])
        root=[groups[0]['blockId']]+[x['blockId'] for x in groups[16:]]
        rows.extend(groups)
    texts=n-len(groups)
    append_index=texts//2
    for i in range(texts):
        text=f'Entry {i:06d} seed {SEED}'
        if profile=='rich':
            if i==0: text='x'*65536
            elif i==1: text=mixed
            elif i%11==0: text=f'Heading {i:06d}'
        heading=profile=='rich' and i>1 and i!=append_index and i%11==0
        marks=[]
        if profile=='rich' and i>1 and i!=append_index and not heading and i%3==0:
            marks=[{'startByte':0,'endByte':5,'marks':['bold']}] # ASCII 'Entry', no normalization
        if profile=='rich' and i==1:
            marks=[{'startByte':4,'endByte':15,'marks':['bold']}]
        r=paragraph(i,text,marks,heading)
        rows.append(r)
        if groups: groups[i%len(groups)]['childIds'].append(r['blockId'])
        else: root.append(r['blockId'])
    table={r['blockId']:r for r in rows}
    order=[]
    max_depth=0
    # Use a set so 50k entry membership checks are linear.
    seen=set()
    def walk(id,depth=1):
        nonlocal max_depth
        assert id not in seen and depth<=128
        seen.add(id);order.append(id);max_depth=max(max_depth,depth)
        for c in table[id]['childIds']:walk(c,depth+1)
    walk_roots=root
    for r in walk_roots:walk(r)
    assert len(table)==len(rows)==len(order)==n
    text_sizes=[len(x['text'].encode()) for x in rows if 'text' in x]
    assert max(text_sizes)<=1048576 and sum(text_sizes)<=67108864
    anchor=table[f'p{append_index:06d}']
    start=anchor['text']; offset=len(start.encode())
    assert not anchor['expectedMarks'] and anchor['type']=='paragraph'
    plan={'fixtureId':f's0-benchmark-{profile}-{n}','fixtureRevision':1,'definition':'Private semantic workload plan, not a portable encoding','seed':SEED,'profile':profile,'documentIdentity':f'doc-bench-{profile}-{n}','candidateStartingRevision':1,'rootChildIds':root,'blocks':[table[x] for x in order],
          'stats':{'totalBlocks':n,'groupBlocks':len(groups),'headingBlocks':sum(x['type']=='heading' for x in rows),'paragraphBlocks':sum(x['type']=='paragraph' for x in rows),'depth':max_depth,'textBytes':sum(text_sizes),'maxBlockTextBytes':max(text_sizes)},
          'referenceFirstEdit':{'blockId':anchor['blockId'],'sourceCaret':{'byteOffset':offset,'affinity':'after'},'insertText':'!','expectedText':start+'!','expectedCaret':{'byteOffset':offset+1,'affinity':'after'},'expectedSuccessorRevision':2,'unchanged':'All unrelated document content, IDs, marks and order; host focus/selection at declared target and actual correct render also required.'},
          'contrast':'Correct document text with wrong/unobserved caret or focus must fail timing eligibility. Handler-only timestamps are not actual presentation; mismatched baseline feature/target is non-comparable.'}
    return plan

EXPECTED = {'s0-benchmark-plain-1000': (136999, '88e1fd0cfc7f1afc0bb928d57d9efa81aef3422ea1e246ee660bab9e5af71c0f'), 's0-benchmark-plain-10000': (1361004, '1b253aa5874ff08b21d3ad4bd1ec4763b7af5cea4e4a729265d69c7126e03c4f'), 's0-benchmark-plain-50000': (6801005, 'e5432ddc7bb98abaad1521c285bf3d3ba451f09bdc18ec8bd7c8f7f636cf4ddf'), 's0-benchmark-rich-1000': (212812, 'e6417e264d217d9f3c3d0499f103ba6e9a8f37a11f41ca3debb914d78f2dd489'), 's0-benchmark-rich-10000': (1552730, '0b78822ad6c1be3e3986e3b763b09bf2d9d65edec7c724282dd2c4bfd187d262'), 's0-benchmark-rich-50000': (7507833, '9542c5ffcffae72f9b5d2cea3dd8091106e0ab426466c833dc213ab1ca535246')}

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="write six synthetic inputs into an explicit output directory (no overwrite)")
    args = parser.parse_args()
    if args.output is not None:
        args.output.mkdir(parents=True, exist_ok=True)
    for profile in ("plain", "rich"):
        for n in COUNTS:
            plan = make(n, profile)
            raw = dump(plan)
            name = plan["fixtureId"]
            observed = len(raw), hashlib.sha256(raw).hexdigest()
            assert observed == EXPECTED[name], (name, observed, EXPECTED[name])
            if args.output is not None:
                with (args.output / f"{name}-v1.json").open("xb") as out:
                    out.write(raw)
            print(name + "@1", *observed, plan["stats"], plan["referenceFirstEdit"])
    print("PASS: six generated design-input byte identities. Product/benchmark runs: Not run.")

if __name__ == "__main__":
    main()
