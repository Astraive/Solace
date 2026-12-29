#!/usr/bin/env python3
"""CORE-031 original synthetic fixed expected history sequence.
An independent, finite reference of this fixture's tiny literal state, not
a Solace implementation. This outputs expected TSV bytes only; actual
observations come separately from the Rust production-driver test.
"""
import csv
import hashlib
import json
import sys
SEED = 20261228
MAX_GROUPS = 100
rng = SEED

def draw():
    global rng
    rng = (1664525 * rng + 1013904223) & 0xffffffff
    return rng

def digest(v):
    return hashlib.sha256(json.dumps(v, sort_keys=True, ensure_ascii=False, separators=(',', ':')).encode()).hexdigest()

# One stable tiny independent semantic state: ASCII P1 char and mark set,
# H1 typed heading level, P1 immediate parent. All other rows immutable.
INITIAL = {'char':'a','bold':False,'headingLevel':2,'parent':'G1'}
state = dict(INITIAL)
undo=[]; redo=[]; revision=0; created=0; evicted_through=None
rows=[]; stops=[]; initial_states=[dict(INITIAL)]

def ids(groups): return [g['id'] for g in groups]
def field_id(v):return v if v else '-'
def field_ids(v):return ','.join(v) if v else '-'

def visible(s):
    return {'documentId':'qa-history-long-doc','schema':'solace.review-core@1','rootChildIds':['G1','G2','H1'],
      'groups':{'G1':['P1'] if s['parent']=='G1' else [],'G2':['P2'] if s['parent']=='G1' else ['P1','P2']},
      'text':{'P1':s['char'],'P2':'keep','H1':'heading'},'properties':{'G1':{},'G2':{},'P1':{},'P2':{},'H1':{'level':s['headingLevel']}},
      'markRuns':{'P1':[{'startByte':0,'endByte':1,'marks':['bold','emphasis'] if s['bold'] else ['emphasis']}], 'P2':[{'startByte':0,'endByte':4,'marks':['emphasis']}], 'H1':[]},
      'logicalSelection':{'kind':'caret','blockId':'P1','byteOffset':1,'affinity':'after'}}

def checkpoint():
    u=ids(undo);r=ids(redo)
    assert len(u)+len(r)<=MAX_GROUPS and len(set(u+r))==len(u)+len(r)
    return {'revisionOrdinalFromInitial':revision,'modelState':dict(state),'modelSha256':digest(visible(state)),
            'undoIdsSha256':digest(u),'redoIdsSha256':digest(r),'undoCount':len(u),'redoCount':len(r),
            'undoOldest':u[0] if u else None,'undoTop':u[-1] if u else None,'redoOldest':r[0] if r else None,'redoTop':r[-1] if r else None,
            'evictedThroughGroup':evicted_through,'observedActualRetainedBytes':None}

def op(s,kind=None):
    c=draw()%4 if kind is None else kind
    if c==0:
        new=chr(ord('a')+(ord(s['char'])-ord('a')+1+draw()%25)%26);assert new!=s['char']
        return f'text:P1:0:1:{new}',dict(s,char=new)
    if c==1:
        return 'mark:P1:0:1:bold:'+('remove' if s['bold'] else 'apply'),dict(s,bold=not s['bold'])
    if c==2:
        level=1+(s['headingLevel']+draw()%5)%6;assert level!=s['headingLevel']
        return f'prop:H1:level:{level}',dict(s,headingLevel=level)
    target='G2' if s['parent']=='G1' else 'G1'
    return f'move:P1:{target}:0',dict(s,parent=target)

def record(phase,input,outcome,**extra):
    u=ids(undo);r=ids(redo)
    rows.append(dict(step=len(rows),phase=phase,outcome=outcome,input=input,revision=revision,char=state['char'],bold=int(state['bold']),heading_level=state['headingLevel'],parent=state['parent'],selection_block='P1',selection_byte=1,selection_affinity='after',undo_count=len(u),redo_count=len(r),combined_count=len(u)+len(r),undo_oldest=field_id(u[0] if u else None),undo_top=field_id(u[-1] if u else None),redo_oldest=field_id(r[0] if r else None),redo_top=field_id(r[-1] if r else None),evicted_through=field_id(evicted_through),created='-',transferred='-',redo_cleared='-',whole_groups_evicted='-',diagnostic_class='-',diagnostic_reason='-',diagnostic_index='-',accepted_transitions=int(outcome=='Changed'),unchanged_checkpoint=int(outcome!='Changed'),same_group_and_charge_required=0,prefix_stop_ids='-',observer_stop_after_accept=0)|extra)

def changed(phase,mixed=False):
    global state,revision,created,redo,evicted_through
    before=dict(state);token,new=op(before);tokens=[token]
    if mixed:
        extra,new=op(new,1 if token.startswith('prop:') else 2);tokens.append(extra)
    assert new!=before
    cleared=ids(redo);redo=[];created+=1;revision+=1
    g={'id':f'C{created:04d}','before':before,'after':dict(new),'operations':tuple(tokens),'firstAcceptedRevisionOrdinal':revision}
    undo.append(g);state=new;evicted=[]
    while len(undo)>MAX_GROUPS:
        old=undo.pop(0);evicted.append(old['id']);evicted_through=old['id']
    record(phase,';'.join(tokens),'Changed',created=g['id'],redo_cleared=field_ids(cleared),whole_groups_evicted=field_ids(evicted))

def transfer(which,phase):
    global state,revision
    source,destination=(undo,redo) if which=='undo' else (redo,undo)
    if not source:record(phase,which,'EmptyHistory');return
    g=source.pop();assert state==g['after' if which=='undo' else 'before'];destination.append(g)
    state=dict(g['before' if which=='undo' else 'after']);revision+=1
    record(phase,which,'Changed',transferred=g['id'],same_group_and_charge_required=1)

def nochange(phase):record(phase,'mark:P1:0:1:emphasis:apply','NoChange')
def rejected(phase):
    good,new=op(dict(state));assert new!=state
    record(phase,good+';insert:G1:0:P2:paragraph:synthetic','Rejected',diagnostic_class='invalid-target',diagnostic_reason='duplicate-block-id',diagnostic_index='1')
def interrupt(phase):
    candidate,new=op(dict(state));assert new!=state
    record(phase,'unsubmitted;'+candidate,'InterruptedBeforeSubmit')
def pin(label):
    stops.append({'id':label,'completedSteps':len(rows),'lastStepIndex':len(rows)-1 if rows else None,'status':'InterruptedPrefixNotComplete','expected':checkpoint(),'observed':None})
    if rows:
        old=rows[-1]['prefix_stop_ids'];rows[-1]['prefix_stop_ids']=label if old=='-' else old+','+label

pin('prefix-before-first')
for i in range(112):
    changed('initial-fill',mixed=(i%7==0));initial_states.append(dict(state))
    if i==0:pin('prefix-first-accepted')
    if i==98:pin('prefix-99-groups')
    if i==99:pin('prefix-100-groups')
    if i==100:pin('prefix-first-count-eviction')
pin('prefix-fill-112');rows[111]['observer_stop_after_accept']=1
assert len(undo)==100 and evicted_through=='C0012' and revision==112
for _ in range(100):transfer('undo','undo-retained')
assert state==initial_states[12] and len(undo)==0 and len(redo)==100
pin('prefix-all-retained-undone');transfer('undo','exhausted-undo');pin('prefix-empty-undo')
for _ in range(100):transfer('redo','redo-retained')
assert state==initial_states[112] and len(undo)==100 and not redo
pin('prefix-all-retained-redone');transfer('redo','exhausted-redo')
for cycle in range(32):
    phase=f'interleaved-cycle-{cycle:02d}'
    for j in range(3):changed(phase,mixed=(cycle+j)%5==0)
    transfer('undo',phase);transfer('undo',phase);nochange(phase);rejected(phase)
    if cycle%4==0:interrupt(phase);pin(f'prefix-interrupted-cycle-{cycle:02d}')
    transfer('redo',phase)
    if cycle%2==0:changed(phase,mixed=cycle%4==0)
    else:transfer('redo',phase)
    if cycle in (7,15,31):pin(f'prefix-cycle-{cycle:02d}-end')
assert len(rows)==610 and len(stops)==20 and revision==536 and created==224 and len(undo)==100 and not redo

# Compact expected TSV retains the complete per-step state/ordered group
# events, but no redundant full snapshots or 3 SHA strings for every row.
# Prefix checkpoints retain independent semantic/stack digests separately.
fields=list(rows[0]);assert len(fields)==32
# Emit the exact immutable reference bytes to stdout, never overwrite a
# tracked fixture. The caller compares the independent generation with
# the pinned input before running any actual native observation.
writer=csv.DictWriter(sys.stdout,fieldnames=fields,delimiter='\t',lineterminator='\n')
writer.writeheader()
writer.writerows(rows)
