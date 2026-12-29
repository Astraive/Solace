#!/usr/bin/env python3
"""Deterministic original synthetic CORE027 seed bank, no runtime dependency."""
import csv
import io
import sys
MASK=(1<<64)-1
SEEDS=[0x51A7A11CE2D34091,0xC0DEF17ECA5E9001,0xB0A2DCA5E2026007]
# Explicit expected outcome classifications, independent of product results.
# case kind, class, reason, operation index (- means envelope or admission),
# limit id/maximum (- means no applicable quota).
TEMPLATES=[
("tree-nonempty-insert","invalid-target","invalid-parent","1","-","-"),
("tree-missing-parent","invalid-target","missing-block","1","-","-"),
("tree-text-parent","invalid-target","invalid-parent","1","-","-"),
("tree-duplicate-id","invalid-target","duplicate-block-id","1","-","-"),
("schema-duplicate-key","malformed-data","duplicate-property-key","1","-","-"),
("schema-unsafe-number","malformed-data","invalid-field-shape","1","-","-"),
("schema-unknown-mark","schema-mismatch","unknown-mark","1","-","-"),
("schema-version","schema-mismatch","unsupported-schema","-","-","-"),
("schema-profile","schema-mismatch","unsupported-validation-profile","-","-","-"),
("unicode-scalar-interior","invalid-range","not-scalar-boundary","1","-","-"),
("unicode-egc-interior","invalid-range","not-grapheme-boundary","1","-","-"),
("unicode-negative","invalid-range","offset-outside-text","1","-","-"),
("unicode-overflow","invalid-range","offset-overflow","1","-","-"),
("unicode-reversed","invalid-range","invalid-interval","1","-","-"),
("property-depth-plus-one","quota-rejected","limit-exceeded","1","property-depth","32"),
("property-depth-at-bound-incompatible","schema-mismatch","invalid-property","1","-","-"),
("admit-duplicate-record","admission-model","DuplicateBlockId","-","-","-"),
("admit-dangling","admission-model","MissingBlock","-","-","-"),
("admit-cycle","admission-model","Cycle","-","-","-"),
("admit-orphan-cycle","admission-model","Cycle","-","-","-"),
("admit-conflicting-parent","admission-model","InvalidParent","-","-","-"),
("admit-unknown-type","admission-schema","UnknownBlockType","-","-","-"),
("admit-invalid-property","admission-schema","InvalidProperty","-","-","-"),
("unicode-valid-boundary","changed","exact-scalar-sequence","-","-","-"),
]
SPECIAL=[
("quota-operation-count-precedence","quota-rejected","limit-exceeded","-","batch-operations","1024"),
("quota-batch-payload-plus-one","quota-rejected","limit-exceeded","-","batch-payload-bytes","8388608"),
("quota-multibyte-block-at-bound","changed","block-at-bound-then-plus-one-refused","-","block-text-bytes","1048576"),
]
def advance(x):
    x ^= (x << 13) & MASK
    x ^= x >> 7
    x ^= (x << 17) & MASK
    return x & MASK
def generate():
    out=io.StringIO(newline="")
    w=csv.writer(out,delimiter="\t",lineterminator="\n")
    w.writerow(["case_id","seed_hex","template","nonce","class","reason","index","limit","maximum"])
    for n,seed in enumerate(SEEDS,1):
        state=seed
        order=list(TEMPLATES)
        for i in range(len(order)-1,0,-1):
            state=advance(state)
            j=state%(i+1)
            order[i],order[j]=order[j],order[i]
        for template, *expected in order:
            state=advance(state)
            w.writerow([f"core027-{template}-s{n}",f"{seed:016x}",template,str(state%1000),*expected])
    for template,*expected in SPECIAL:
        w.writerow([f"core027-{template}-s1",f"{SEEDS[0]:016x}",template,"0",*expected])
    return out.getvalue().encode("utf-8")
sys.stdout.buffer.write(generate())
