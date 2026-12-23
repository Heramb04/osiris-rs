// Run the production store excerpt using a virtual clock and local grayscale frames.
// The detector is deliberately a test double. It never opens an inference runtime.
import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {performance} from 'node:perf_hooks';
import {LABELS} from './reference/vision/detect.ts';
import {sourceOf} from './reference/vision/source.ts';
registerHooks({resolve(name,ctx,next){
  if(name==='./detect'&&ctx.parentURL.endsWith('/vision/track.ts'))
    return {url:new URL('./reference/vision/detect.ts',import.meta.url).href,shortCircuit:true};
  return next(name,ctx);
}});
const {Tracker}=await import('./reference/vision/track.ts');
const [mode]=process.argv.slice(2);
if(mode==='playback'){
  const fixture=new URL('./reference/vision/look.ts',import.meta.url);
  const prefix=`const {Tracker,sourceOf,grabVideo,grabStill,analyseBitmap,setTimeout,Date}=globalThis.fixture;
const forgetSession=()=>{},describeFrame=()=>'',summariseWatch=()=>({}),useSyncExternalStore=(_,get)=>get();\n`;
  registerHooks({load(url,ctx,next){
    if(url===fixture.href)return {format:'module-typescript',source:prefix+readFileSync(fixture,'utf8'),shortCircuit:true};
    return next(url,ctx);
  }});
  let now=0, frames=[], samples=[], delay=40, stall=false;
  // 25 fps, 96 by 48 luma plane. A bright rectangle moves on a dark road.
  function paint(i){
    const pixels=new Uint8Array(96*48);
    for(let y=20;y<26;y++)pixels.fill(220,y*96+i%84,y*96+i%84+12);
    return pixels;
  }
  const index=()=>stall?0:Math.floor(now/40);
  function advance(ms){
    const start=index();now+=ms;
    for(let i=start+1;i<=index();i++)frames.push(paint(i).indexOf(220));
  }
  function grab(){
    const i=index();
    return {image:{width:96,height:48,pixels:paint(i),close(){}},media:i/25,url:'blob:fixture-'+i};
  }
  globalThis.fixture={Tracker,sourceOf,Date:{now:()=>now},setTimeout:(fn,ms)=>{advance(ms);queueMicrotask(fn)},
    grabVideo:grab,grabStill:grab,analyseBitmap(image,id,camera,options){
      samples.push([now,index(),options.tiles]);
      const x=image.pixels.indexOf(220)%96;advance(delay);
      return {detections:[{label:'car',score:1,box:[x,20,12,6]}]};
    }};
  const {registerVideo,look,useLook,clearLook}=await import(fixture.href);
  const out={};
  for(const [name,type,watch,latency,frozen] of [
    ['snapshot','hls',0,40,false],['watch','hls',3,40,false],['slow','hls',3,410,false],
    ['stalled','hls',3,40,true],['still','jpg',10,40,false]]){
    now=0;frames=[];samples=[];delay=latency;stall=frozen;
    registerVideo('cam',{readyState:4,videoWidth:96});
    await look({id:'cam',stream_type:type,stream_url:'fixture',feed_url:'fixture'},{watch});
    const state=useLook('cam');
    const held=state.frame;advance(1000);
    assert.equal(useLook('cam').frame,held);
    out[name]={samples,held,status:state.status,mode:state.mode,elapsed_ms:now-1000,decoded:frames.length};
    clearLook('cam');assert.equal(useLook('cam'),null);
  }
  assert.deepEqual(Object.values(out).map(x=>x.samples.length),[1,13,8,1,3]);
  console.log(JSON.stringify(out));
  process.exit(0);
}
const rows=readFileSync(0,'utf8').trim().split('\n').map(line=>{
  const [at,...parts]=line.split(' ').map(Number);
  const detections=[];
  for(let n=0;n<parts.length;n+=6){
    detections.push({label:LABELS[parts[n]],score:parts[n+1]/100,box:parts.slice(n+2,n+6)});
  }
  return {at,detections};
});
function run(print){
  let tracker,signature=0;
  for(const {at,detections} of rows){
    if(at===0)tracker=new Tracker();
    const {numbers,fresh}=tracker.update(detections,at);
    const {counts,vehicles,people,moving,standing}=tracker.tally();
    signature+=vehicles+people+moving+standing+fresh.length+numbers.length;
    if(print)console.log([numbers.map(x=>x??0).join(','),fresh.join(','),
      [vehicles,people,moving,standing,...LABELS.map(k=>counts[k]??0)].join(',')].join('|'));
  }
  return signature;
}
if(mode==='audit')run(true);
else {
  for(let i=-3;i<12;i++){
    const t=performance.now(),sum=run(false),elapsed=performance.now()-t;
    if(i>=0)console.log(elapsed,sum);
  }
}
