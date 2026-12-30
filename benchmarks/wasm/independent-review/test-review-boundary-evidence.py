#!/usr/bin/env python3
"""Lightweight calibration of the independent reader, no measured runs."""
import argparse
import sys
sys.dont_write_bytecode=True
if not __debug__:raise RuntimeError("optimized-python-refused")
import copy
import importlib.util
import json
from pathlib import Path
spec=importlib.util.spec_from_file_location("review",Path(__file__).with_name("review-boundary-evidence.py"))
review=importlib.util.module_from_spec(spec);spec.loader.exec_module(review)

def line(kind,label,**data):
    print(json.dumps({"controlScope":kind,"label":label,"status":"Pass",**data},sort_keys=True,separators=(",",":"),allow_nan=False))

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--measured-source",type=Path,required=True)
    p.add_argument("--equivalence",type=Path,required=True)
    p.add_argument("--negative-profile",type=Path,required=True)
    p.add_argument("--negative-corpus",type=Path,required=True)
    a=p.parse_args()
    actual,ctx,rows=review.audit_campaign(a.measured_source,a.equivalence)
    assert actual["comparisonStatus"]=="Pass" and actual["eligibleAttempts"]==36
    line("actual retained equivalence receipt review","actual-36-equivalence",raw=actual["actualRaw"],eligible=actual["eligibleAttempts"],semantic=actual["semanticStatuses"])
    specs=review.schedule_specs("equivalence",ctx["plan"])
    def mutate_row(label,index,mutate,reason,semantic,comparison="Inconclusive"):
        r=copy.deepcopy(rows[index]);mutation=mutate(r)
        d=review.actual_disposition(r,specs[index],ctx)
        assert (d["reason"],d["semanticStatus"],d["comparisonStatus"])==(reason,semantic,comparison),(label,d)
        line("disposable copy of actual observed receipt; not new runtime",label,attemptId=d["attemptId"],
             producerReportedStatus=d["producerReportedStatus"],semanticStatus=d["semanticStatus"],comparisonStatus=d["comparisonStatus"],reason=d["reason"])
    native_edit=next(i for i,r in enumerate(rows) if r["attemptId"]=="equiv-rich-1000-edit-native")
    browser_edit=next(i for i,r in enumerate(rows) if r["attemptId"]=="equiv-rich-1000-edit-browser")
    def changed_output(r):r["actualOutputs"]["portable"]["sha256"]="0"*64
    mutate_row("actual-output-pin-drift",native_edit,changed_output,"actual-output-oracle","Fail")
    def alter_raw(r,f):
        raw=review.strict(r["rawReceipt"]);f(raw);b=json.dumps(raw,separators=(",",":"),allow_nan=False).encode()+b"\n"
        r["rawReceipt"]=b.decode();r["receipt"]=review.pin(b)
        if r["target"]=="native":r["process"]["stdout"]=review.pin(b)
    def missing_probe(r):
        def f(x):
            selected=x["selectedCalls"][0];selected["probe"]=None;selected["evidence"]["raw"]=None
            next(o for o in x["observation"]["intervals"] if o["phase"]=="selected")["raw"]=None
        alter_raw(r,f)
    mutate_row("required-probe-unavailable",browser_edit,missing_probe,"required-probe-unavailable","Pass")
    def invalid_probe(r):
        def f(x):
            q=x["selectedCalls"][0];q["probe"][1]=1;q["evidence"]["raw"]=q["probe"]
            next(o for o in x["observation"]["intervals"] if o["phase"]=="selected")["raw"]=q["probe"]
        alter_raw(r,f)
    mutate_row("invalid-probe-status",browser_edit,invalid_probe,"probe-status","Pass")
    def overlap(r):
        def f(x):
            q=x["selectedCalls"][0];q["probe"][7]=q["probe"][4]-0.001
            q["evidence"]["raw"]=q["probe"]
            next(o for o in x["observation"]["intervals"] if o["phase"]=="selected")["raw"]=q["probe"]
        alter_raw(r,f)
    mutate_row("overlapping-owner-interval",browser_edit,overlap,"probe-order-containment","Pass")
    def unresolved(r):
        def f(x):
            row=x["selectedCalls"][0];v=row["startMs"];row["endMs"]=v
            for i in range(3,len(row["probe"]),3):row["probe"][i+1]=v;row["probe"][i+2]=v
        alter_raw(r,f)
    mutate_row("no-resolvable-selected-aggregate",native_edit,unresolved,"unresolved-selected-aggregate","Pass")
    def no_clock(r):
        def f(x):
            c=x["clockCalibration"];c["samplesMs"]=[c["samplesMs"][0]]*513;c["equalEndpoints"]=512
            c["minPositiveStepMs"]=0;c["maxPositiveStepMs"]=0;x["observation"]["clock"]=c
        alter_raw(r,f)
    mutate_row("clock-no-positive-tick",browser_edit,no_clock,"browser-clock-resolution","Pass")
    def artifact(r):alter_raw(r,lambda x:x.update(sourceTree="0"*40))
    mutate_row("wrong-artifact-source-identity",browser_edit,artifact,"browser-sourceTree","Not run")
    def missing(r):r.pop("rawReceipt")
    mutate_row("missing-actual-receipt",browser_edit,missing,"absent-actual-receipt","Not run")
    def duplicate_key(r):
        b=r["rawReceipt"].replace('{"schema":','{"schema":"duplicate","schema":',1).encode()
        # Browser JSON is pretty; use native raw compact syntax.
        assert b!=r["rawReceipt"].encode();r["rawReceipt"]=b.decode();r["receipt"]=review.pin(b);r["process"]["stdout"]=review.pin(b)
    mutate_row("duplicate-raw-receipt-key",native_edit,duplicate_key,"duplicate-json-key","Not run")
    # Actual positive equal endpoints are counted, not silently dropped or
    # turned into evidence for zero-cost effects.
    quant=next(x for x in actual["attempts"] if x["metrics"]["resolutionLimitedIntervals"]>0)
    assert quant["comparisonStatus"]=="Eligible" and quant["metrics"]["ownerMs"]>0
    line("actual retained equivalence observation","equal-tick-retention",attemptId=quant["attemptId"],equalOwnerIntervals=quant["metrics"]["resolutionLimitedIntervals"],ownerAggregatePositive=True)
    overlapping=copy.deepcopy(rows[:2])+rows[2:]
    overlapping[1]["process"]["startedUtc"]=overlapping[0]["process"]["startedUtc"]
    for label,changed,inv in (
        ("overlapped-process-chronology",overlapping,"Fail"),
        ("duplicate-scheduled-id",rows[:2]+[rows[1]]+rows[2:],"Fail"),
        ("unexpected-scheduled-id",rows+[{"attemptId":"unexpected"}],"Fail"),
        ("reordered-scheduled-arms",[rows[1],rows[0]]+rows[2:],"Fail"),
        ("missing-final-scheduled-arm",rows[:-1],"Incomplete")):
        d=review.audit_rows(changed,"equivalence",ctx);assert d["inventoryStatus"]==inv and d["comparisonStatus"]=="Inconclusive"
        line("disposable copy of actual retained attempt inventory; not runtime",label,inventoryStatus=d["inventoryStatus"],
            duplicates=d["duplicateAttemptIds"],unexpected=d["unexpectedRowCount"],missing=d["missingAttemptIds"],sequentialProcessTimes=d["actualSequentialProcessTimesVerified"])
    # Pure schedule-only calibration: one unattempted slot is not a valid pair,
    # and the stopped partial campaign cannot manufacture missing target data.
    f=review.schedule_specs("formal",ctx["plan"])
    d=review.audit_rows([{**f[0],"status":"Not run","reason":"synthetic-unattempted"}],"formal",ctx)
    assert d["comparisonStatus"]=="Inconclusive" and len(d["missingAttemptIds"])==719 and len(d["cells"])==12 and all(x["validPairs"]==0 and x["status"]=="Incomplete" for x in d["cells"])
    line("pure schedule-only checker calibration; no measured attempts","formal-missing-arm-no-replacement",missing=719,validPairs=0,cellCount=12)
    for path,reason in [(a.negative_profile,"expected-record-shape"),(a.negative_corpus,"fixture-digest")]:
        raw=path.read_bytes();r=review.strict(raw)
        assert r["actualStatus"]=="Inconclusive" and r["browserExecuted"] is False and r["reason"]==reason
        # Actual explicit target preflight refusal; this adapter only feeds
        # its preserved raw text to the classifier, not another attempt.
        specrow={k:r[k] for k in ("attemptId","scenario","size")}
        specrow.update(target="browser",pairId=None,pairSequence=None,armOrder=None)
        wrapper={**specrow,"status":"Inconclusive","rawReceipt":raw.decode(),"receipt":review.pin(raw),"process":{"timedOut":False}}
        d=review.actual_disposition(wrapper,specrow,ctx)
        assert d["attemptStatus"]=="Not run" and d["semanticStatus"]=="Not run" and d["comparisonStatus"]=="Inconclusive" and d["reason"]==reason
        line("actual separately retained owning preflight refusal, classifier calibration",r["attemptId"],raw=review.pin(raw),producerReportedStatus=r["actualStatus"],browserExecuted=False,semanticStatus=d["semanticStatus"],comparisonStatus=d["comparisonStatus"],reason=d["reason"])
if __name__=="__main__":main()
