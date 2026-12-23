// A caller supplies the trusted local module and the installed functions.
// Keep URL metadata and the MapLibre instance in JavaScript.
const required=['version','hold_ms','tick_ms','minimum_zoom','duration','pan','zoom',
  'reset','add','pick','picked','layout','left','top','overlap'];
const tag={osirisCameraControl:true};
function controls(w,map,onInteract=()=>{},reducedMotion=()=>false){
  let target=null,disposed=false,issuing=false,owns=false,delay,repeat;
  const release=(stop=true)=>{
    clearTimeout(delay);
    const held=repeat!==undefined;
    clearInterval(repeat);delay=repeat=undefined;
    if(held&&stop&&owns&&!disposed)map.stop();
    if(held)target=null;
  };
  const end=()=>{
    if(!issuing){target=null;owns=false}
  };
  const start=event=>{
    if(issuing||event.osirisCameraControl)return;
    release(false);end();
  };
  function issue(move,held){
    if(disposed)return;
    if(held)target=null;
    else onInteract();
    const reduced=reducedMotion();
    const options={duration:w.duration(held,reduced)};
    if(held)options.easing=t=>t;
    let offset;
    if(move.kind==='zoom'){
      const base=target??map.getZoom();
      const zoom=w.zoom(base,move.dir,map.getMinZoom(),map.getMaxZoom(),held,reduced);
      if(zoom===base){if(held)release();return}
      if(!held)target=zoom;
      options.zoom=zoom;
    }else{
      target=null;
      offset=[w.pan(move.dx,held,reduced),w.pan(move.dy,held,reduced)];
    }
    issuing=owns=true;
    try{
      if(offset)map.panBy(offset,options,tag);
      else map.easeTo(options,tag);
    }finally{issuing=false}
    if(!map.isMoving())end();
  }
  function press(move){
    if(disposed)return;
    release();issue(move,false);
    if(disposed)return;
    delay=setTimeout(()=>{
      delay=undefined;
      repeat=setInterval(()=>issue(move,true),w.tick_ms());
      issue(move,true);
    },w.hold_ms());
  }
  function dispose(){
    if(disposed)return;
    release();disposed=true;
    map.off('movestart',start);map.off('moveend',end);map.off('remove',remove);
  }
  function remove(){owns=false;dispose()}
  map.on('movestart',start);map.on('moveend',end);map.on('remove',remove);
  return {step:move=>issue(move,false),press,release:()=>release(),dispose};
}
const str=v=>v?String(v):undefined;
function camera(f,media){
  const p=f.properties;
  const [lng,lat]=f.geometry.coordinates;
  return {id:String(p.id),name:String(p.name??'CAMERA'),lng,lat,feed_url:String(p.feed_url??''),
    city:str(p.city),country:str(p.country),source:str(p.source),stream_url:str(p.stream_url),
    stream_type:str(p.stream_type),external_url:str(p.external_url),media};
}
export function createEngine(bytes,original,warn=console.warn){
  let w;
  try{
    const module=bytes instanceof WebAssembly.Module?bytes:new WebAssembly.Module(bytes);
    if(WebAssembly.Module.imports(module).length)throw Error('Unexpected imports');
    w=new WebAssembly.Instance(module).exports;
    if(required.some(name=>typeof w[name]!=='function')||w.version()!==1)throw Error('Incompatible map module');
  }catch{
    warn('Map module unavailable. Keeping the installed map functions.');
    return original;
  }
  let selecting=false;
  function selectPreviews(map,active,prev){
    if(!map||!active||map.getZoom()<w.minimum_zoom())return prev?.length===0?prev:[];
    if(selecting)return original.selectPreviews(map,active,prev);
    let features;
    try{features=map.queryRenderedFeatures({layers:['cctv-dots']})}catch{return prev}
    // Bound the reusable workspace. Very large views keep the installed path.
    if(features.length>100000)return original.selectPreviews(map,active,prev);
    selecting=true;
    try{
      const {clientWidth,clientHeight}=map.getCanvas();
      w.reset(clientWidth,clientHeight);
      const seen=new Set(),media=[];
      for(let i=0;i<features.length;i++){
        const f=features[i],p=f.properties??{},id=String(p.id??'');
        if(!id||seen.has(id)||!f.geometry?.coordinates)continue;
        const m=original.previewMedia({stream_type:str(p.stream_type),feed_url:str(p.feed_url),stream_url:str(p.stream_url)});
        if(!m)continue;
        seen.add(id);
        const {x,y}=map.project(f.geometry.coordinates);
        if(!Number.isFinite(x)||!Number.isFinite(y))return original.selectPreviews(map,active,prev);
        media[i]=m;
        w.add(i,x,y,m.kind==='mp4'||m.kind==='hls');
      }
      const count=w.pick();
      const out=[];
      for(let i=0;i<count;i++){
        const k=w.picked(i);
        out.push(camera(features[k],media[k]));
      }
      return out.length===prev?.length&&prev.every((c,i)=>out[i].id===c.id)?prev:out;
    }catch(e){
      if(!(e instanceof WebAssembly.RuntimeError))throw e;
      warn('Map preview calculation failed. Using the installed selector.');
      return original.selectPreviews(map,active,prev);
    }finally{selecting=false}
  }
  function layoutTile(p,viewport,g){
    const flags=w.layout(p.x,p.y,viewport.width,viewport.height,g.width,g.imageHeight+g.labelHeight,g.gap);
    return {x:w.left(),y:w.top(),flipped:Boolean(flags&1),anchored:Boolean(flags&2)};
  }
  function tilesOverlap(a,b,g){
    return Boolean(w.overlap(a.x,a.y,b.x,b.y,g.width,g.imageHeight+g.labelHeight,g.gap));
  }
  return {...original,layoutTile,tilesOverlap,selectPreviews,
    createMapCameraControls:(...args)=>controls(w,...args)};
}
