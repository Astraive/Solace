// Pure arithmetic over actual same-context monotonic timestamps. No clock
// synthesis, truncation, invented zero or negative clamping.
const finite=n=>typeof n==="number"&&Number.isFinite(n);
const serializable=n=>finite(n)?n:null;
export function clockCalibration(samples){
  const raw=Array.isArray(samples)?samples.map(serializable):[];
  const invalid=reason=>({kind:"inconclusive",reason,samplesMs:raw});
  if(raw.length!==513||raw.some(n=>!finite(n)||n<0))return invalid("clock-shape");
  let previous=raw[0],equalEndpoints=0,minPositive=Infinity,maxPositive=0;
  for(const current of raw.slice(1)){
    const delta=current-previous;
    if(!finite(delta)||delta<0)return invalid("clock-backwards");
    if(delta===0)equalEndpoints++;
    else{minPositive=Math.min(minPositive,delta);maxPositive=Math.max(maxPositive,delta);}
    previous=current;
  }
  if(!finite(minPositive))return invalid("clock-resolution-unobserved");
  return {kind:"ok",samplesMs:raw,equalEndpoints,minPositiveStepMs:minPositive,maxPositiveStepMs:maxPositive};
}
export function intervalEvidence(startMs,endMs,drain,expectedTags){
  const typed=drain instanceof Float64Array;
  const raw=typed&&drain.length<=3+3*128?Array.from(drain,serializable):null;
  const base={startMs:serializable(startMs),endMs:serializable(endMs),expectedTags};
  const invalid=reason=>({kind:"inconclusive",reason,...base,raw});
  if(!finite(startMs)||!finite(endMs)||startMs<0||endMs<startMs)return invalid("outer-clock");
  if(!typed||raw===null||raw.length<3||raw.some(n=>!finite(n)))return invalid("probe-shape");
  const [version,status,count]=raw;
  if(version!==1||status!==0||!Number.isInteger(count)||count<0||count>128||raw.length!==3+3*count)return invalid("probe-status");
  if(!Array.isArray(expectedTags)||count!==expectedTags.length)return invalid("probe-tag-count");
  let previous=startMs,sum=0,resolutionLimited=startMs===endMs;
  const intervals=[];
  for(let i=0;i<count;i++){
    const [tag,start,end]=raw.slice(3+i*3,6+i*3);
    if(!Number.isInteger(tag)||tag!==expectedTags[i]||tag<1||tag>21)return invalid("probe-tag");
    if(start<previous||start<startMs||end<start||end>endMs)return invalid("probe-owner-interval");
    const durationMs=end-start;
    if(durationMs===0)resolutionLimited=true;
    sum+=durationMs;previous=end;
    intervals.push({tag,startMs:start,endMs:end,durationMs});
  }
  const outerMs=endMs-startMs;
  if(count===0)return {kind:"host-only",...base,raw,intervals,outerMs,innerMs:null,residualMs:null,resolutionLimited};
  const residual=outerMs-sum;
  if(!finite(sum)||!finite(residual)||residual<0)return invalid("negative-residual");
  return {kind:"measured",...base,raw,intervals,outerMs,innerMs:sum,residualMs:residual,resolutionLimited};
}
export function ordinaryInterval(startMs,endMs){
  if(!finite(startMs)||!finite(endMs)||startMs<0||endMs<startMs)
    return {kind:"inconclusive",reason:"outer-clock",startMs:serializable(startMs),endMs:serializable(endMs)};
  return {kind:"ordinary-uninstrumented",startMs,endMs,outerMs:endMs-startMs,innerMs:null,residualMs:null,
    raw:null,intervals:[],resolutionLimited:startMs===endMs};
}
