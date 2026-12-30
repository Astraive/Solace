import {expect,test} from "bun:test";
import {intervalEvidence,clockCalibration} from "./boundary-cost-intervals.mjs";

test("actual measured intervals retain outer, native owners and unclamped residual",()=>{
  const raw=new Float64Array([1,0,2,2,11,12,4,13,16]);
  const r=intervalEvidence(10,20,raw,[2,4]);
  expect(r).toMatchObject({kind:"measured",outerMs:10,innerMs:4,residualMs:6,raw:Array.from(raw)});
  expect(r.intervals.map(x=>x.tag)).toEqual([2,4]);
});

test("host-only call does not fabricate a zero engine timing",()=>{
  const result=intervalEvidence(10,11,new Float64Array([1,0,0]),[]);
  expect(result).toMatchObject({kind:"host-only",outerMs:1,innerMs:null,residualMs:null,raw:[1,0,0]});
});

test("invalid, missing, overlapping, wrong-owner, outside or backwards intervals refuse",()=>{
  const cases=[
    [1,1,0], [1,0,1], [1,0,1,5,11,12], [1,0,1,4,9,11],
    [1,0,1,4,12,11], [1,0,1,4,11,21], [1,0,1,4,NaN,12],
    [1,0,2,4,12,14,4,13,15],
  ];
  for(const data of cases)expect(intervalEvidence(10,20,new Float64Array(data),[4]).kind).toBe("inconclusive");
  expect(intervalEvidence(20,10,new Float64Array([1,0,0]),[]).kind).toBe("inconclusive");
  expect(intervalEvidence(10,20,null,[4]).kind).toBe("inconclusive");
});

test("equal clock endpoints are observed resolution-limited, not proven zero cost",()=>{
  const r=intervalEvidence(3,3,new Float64Array([1,0,1,4,3,3]),[4]);
  expect(r).toMatchObject({kind:"measured",outerMs:0,innerMs:0,residualMs:0,resolutionLimited:true});
  expect(clockCalibration(Array(513).fill(2)).kind).toBe("inconclusive");
  const samples=Array.from({length:513},(_,i)=>Math.floor(i/5)/10);
  const c=clockCalibration(samples);
  expect(c.kind).toBe("ok");
  expect(c.equalEndpoints).toBeGreaterThan(0);
  expect(c.minPositiveStepMs).toBeGreaterThan(0);
  expect(clockCalibration([...samples.slice(0,512),0]).kind).toBe("inconclusive");
});
