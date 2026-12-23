// Deterministic MapLibre substitute. No renderer, network, real feeds or wall clock.
import {performance} from 'node:perf_hooks';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import * as controls from './reference/map/map-camera-controls.ts';
import * as geometry from './reference/map/map-tile-layout.ts';
import * as media from './reference/map/camera-preview.ts';
import * as selection from './reference/map/selection.ts';

const [engine,mode]=process.argv.slice(2);
const original={...controls,...geometry,...media,...selection};
const api=engine==='original'?original:
  (await import('../web/map.mjs')).createEngine(readFileSync(new URL('../target/osiris-map.wasm',import.meta.url)),original);
const digest=x=>createHash('sha256').update(JSON.stringify(x)).digest('hex');
const zoom=dir=>({kind:'zoom',dir}),pan=(dx,dy)=>({kind:'pan',dx,dy});
const plus=zoom(1),minus=zoom(-1);
const traces=[
  [plus,6.9,plus,7.2,plus,'settle',minus],
  [plus,plus,minus,'settle',minus],
  [17.6,plus,plus,'settle',1.7,minus,minus],
  [['press',plus],['advance',279],'release',['advance',500]],
  [['press',plus],['advance',280],7.5,['advance',400],'release',['advance',600]],
  [['press',pan(-1,1)],['advance',500],'external',['advance',600],4,plus],
  ['reduced',plus,plus,['press',minus],['advance',800],'release',pan(1,0)],
  [['press',plus],['advance',500],'remove',['advance',500],minus],
  [['press',pan(0,-1)],['advance',600],'dispose',['advance',500],plus],
  [18,['press',plus],['advance',600],'release'],
  [['press',minus],['advance',290],['press',pan(1,0)],['advance',800],'release'],
  [plus,'external',3.5,minus,pan(0,1),plus],
  [['press',plus],['advance',300],'settle','release',minus],
  [['press',plus],['advance',270],'reduced',['advance',410],'release'],
];
function actions(sequence){
  let now=0,serial=0,value=6.5,moving=false,reduced=false,endpoint=value;
  const listeners=new Map(),events=[],timers=new Map();
  const schedule=(fn,delay,repeat)=>{timers.set(++serial,{fn,at:now+delay,repeat});return serial};
  const saved={};
  for(const [k,v] of Object.entries({setTimeout:(fn,d)=>schedule(fn,d,0),setInterval:(fn,d)=>schedule(fn,d,d),
    clearTimeout:id=>timers.delete(id),clearInterval:id=>timers.delete(id)})){saved[k]=globalThis[k];globalThis[k]=v}
  function advance(ms){
    const end=now+ms;
    for(;;){
      const first=[...timers].sort((a,b)=>a[1].at-b[1].at)[0];
      if(!first||first[1].at>end)break;
      const [id,job]=first;now=job.at;
      if(job.repeat)job.at+=job.repeat;else timers.delete(id);
      job.fn();
    }
    now=end;
  }
  const emit=(name,event={})=>listeners.get(name)?.(event);
  function move(kind,xy,options,event){
    if(moving)emit('moveend');
    events.push([now,kind,xy,options.duration,options.easing?.(.375)??null,event.osirisCameraControl]);
    moving=options.duration!==0;
    if(kind==='zoom'){endpoint=xy;if(!moving)value=xy}
    emit('movestart',event);
  }
  const map={getZoom:()=>value,getMinZoom:()=>1.5,getMaxZoom:()=>18,isMoving:()=>moving,
    on:(n,fn)=>listeners.set(n,fn),off:(n,fn)=>{assert.equal(listeners.get(n),fn);listeners.delete(n)},
    easeTo:(opts,e)=>move('zoom',opts.zoom,opts,e),panBy:(xy,opts,e)=>move('pan',xy,opts,e),
    stop:()=>{events.push([now,'stop']);moving=false;emit('moveend')}};
  try{
    const c=api.createMapCameraControls(map,()=>events.push([now,'interact']),()=>reduced);
    for(const item of sequence){
      if(typeof item==='number')value=item;
      else if(Array.isArray(item))item[0]==='advance'?advance(item[1]):c.press(item[1]);
      else if(item==='remove')emit('remove');
      else if(item==='settle'){value=endpoint;moving=false;emit('moveend')}
      else if(item==='external')emit('movestart',{external:true});
      else if(item==='reduced')reduced=!reduced;
      else if(typeof item==='string')c[item]();
      else c.step(item);
    }
    c.dispose();c.dispose();
    assert.equal(timers.size,0);assert.equal(listeners.size,0);
    return events;
  }finally{Object.assign(globalThis,saved)}
}
const kinds=['hls','mjpeg','jpg','MP4','iframe','unknown',undefined,'HLS',' jpg ',''];
function scene(n,seed){
  const width=[320,1440,1920,1280,2560][seed%5],height=[420,900,1080,720,1440][seed%5];
  const rows=Array.from({length:n},(_,i)=>{
    const id=i%43===0?'':String(i%41===0?i-1:i);
    const props={id,stream_type:kinds[(i+seed)%kinds.length],
      stream_url:i%9?' stream-'+id+' ':undefined,feed_url:i%7?' still-'+id+' ':' ',
      name:'Tile '+id,source:'fixture',city:'City',country:'Region'};
    return {properties:props,geometry:i%47?{coordinates:[(i*137+seed*17)%(width+80)-40,(i*59+seed*13)%(height+40)-20]}:{}};
  });
  return {getZoom:()=>13,queryRenderedFeatures:()=>rows,getCanvas:()=>({clientWidth:width,clientHeight:height}),
    project:([x,y])=>({x,y})};
}
const geom={width:176,imageHeight:99,labelHeight:20,gap:26};
function audit(){
  const moves=traces.map(actions);
  const all=[];
  for(const width of [225,390,1280,1920])for(const height of [260,420,1080]){
    for(const x of [-200,0,147,147.5,148,320,1192,1920])for(const y of [-20,0,240,241,242,450,1080]){
      const box=api.layoutTile({x,y},{width,height},geom);
      all.push([box.x,box.y,box.flipped,box.anchored,...[183.9,184,185].map(d=>api.tilesOverlap(box,{x:box.x+d,y:box.y},geom))]);
    }
  }
  const previews=[];
  for(const stream_type of kinds)for(const feed_url of [undefined,'   ',' feed '])
    for(const stream_url of [undefined,'',' stream ']){
      const m=api.previewMedia({stream_type,feed_url,stream_url});
      previews.push(m?[m.kind,m.url,api.refreshInterval(m.kind)]:null);
    }
  const views=[];
  for(let i=0;i<100;i++){
    const map=scene(i*11,i),cams=api.selectPreviews(map,true,[]);
    assert.ok(cams.length<=8);
    assert.ok(cams.filter(c=>['hls','mp4'].includes(c.media.kind)).length<=4);
    assert.equal(api.selectPreviews(map,true,cams),cams);
    assert.equal(api.selectPreviews({...map,queryRenderedFeatures(){throw Error('loading')}},true,cams),cams);
    assert.deepEqual(api.selectPreviews(map,false,cams),[]);
    assert.deepEqual(api.selectPreviews({...map,getZoom:()=>12.99},true,cams),[]);
    views.push(cams);
  }
  return {moves,geometry:[all.length,digest(all)],media:[previews.length,digest(previews)],
    selection:[views.length,digest(views)],maxTiles:Math.max(...views.map(x=>x.length))};
}
if(mode==='audit')console.log(JSON.stringify(audit()));
else{
  const maps=Array.from({length:20},(_,i)=>scene(1000,i));
  for(let i=-4;i<15;i++){
    let total=0;
    const start=performance.now();
    for(const map of maps){
      const picked=api.selectPreviews(map,true,[]);
      for(const cam of picked)total+=Number(cam.id);
    }
    console.assert(total>0);
    if(i>=0)console.log(performance.now()-start,total);
  }
}
