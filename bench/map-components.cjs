// Optional local test using a trusted standalone source tree and its staged overlay.
// These are hook and event doubles. No DOM, player, GPU or third-party requests.
const {readFileSync}=require('node:fs');
const {join,resolve}=require('node:path');
const assert=require('node:assert/strict');
const [source,staged]=process.argv.slice(2).map(p=>resolve(p));
const ts=require(join(staged,'node_modules/typescript'));
function run(root,wasm){
  const calls=[],cleanups=[],hooks=[],cache=new Map();
  let current,missing=false,features=[],zoom=13;
  const events=new Map();
  const on=(type,fn)=>{if(!events.has(type))events.set(type,new Set());events.get(type).add(fn)};
  const off=(type,fn)=>assert.ok(events.get(type).delete(fn));
  const emit=(type,event={})=>events.get(type)?.forEach(f=>f(event));
  const window={addEventListener:on,removeEventListener:off,matchMedia:()=>({matches:true})};
  const map={on,off,getZoom:()=>zoom,getMinZoom:()=>1.5,getMaxZoom:()=>18,isMoving:()=>false,
    easeTo:(options,data)=>{zoom=options.zoom;calls.push([zoom,options.duration]);emit('movestart',data)},
    getCanvas:()=>({clientWidth:1440,clientHeight:900}),project:([x,y])=>({x,y}),
    queryRenderedFeatures:()=>{if(missing)throw Error('no layer');return features}};
  const react={memo:f=>f,useRef:x=>({current:x}),useCallback:f=>f,
    useEffect:f=>hooks.push(f),useSyncExternalStore:()=> 'off',
    useState:value=>{
      if(Array.isArray(value))current=value;
      return [value,next=>{if(Array.isArray(value))current=typeof next==='function'?next(current):next}];
    }};
  const jsx=(type,props)=>({type,props});
  const modules={
    react,'react/jsx-runtime':{jsx,jsxs:jsx,Fragment:'fragment'},
    'framer-motion':{motion:{div:'div'}},'lucide-react':{},
    '@/lib/aircraft-follow':{attachAircraftFollow:()=>{}},'@/lib/aircraft-view':{},
    '@/components/CockpitHud':{},
  };
  function load(name){
    if(Object.hasOwn(modules,name))return modules[name];
    const file=name.startsWith('./')?'lib/'+name.slice(2):name.replace(/^@\//,'');
    if(cache.has(file))return cache.get(file);
    const ext=file.endsWith('.mjs')?'':file.startsWith('components/')?'.tsx':'.ts';
    const text=readFileSync(join(root,'src',file+ext),'utf8');
    const js=ts.transpileModule(text,{fileName:file+(ext||'.js'),compilerOptions:{
      module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText;
    const out={};
    cache.set(file,out);
    new Function('require','exports','window','document','WebAssembly',js)(load,out,window,window,wasm);
    return out;
  }
  const mapRef={current:map};
  const tree=load('@/components/MapControls').default({mapRef});
  load('@/components/CctvPreviews').default({mapRef,active:true,onOpen(){}});
  for(const effect of hooks){const finish=effect();if(finish)cleanups.push(finish)}
  if(root===staged){
    const bridge=load('@/lib/map-engine').mapEngine;
    assert.equal(bridge.createMapCameraControls!==load('@/lib/map-camera-controls').createMapCameraControls,!!wasm);
  }
  function find(node){
    if(!node||typeof node!=='object')return;
    if(Array.isArray(node))return node.map(find).find(Boolean);
    if(node.props?.label==='Zoom in')return node;
    return find(node.props?.children);
  }
  const button=find(tree);
  const click=button.type(button.props).props;
  click.onClick({detail:0});
  click.onPointerDown({button:0,pointerId:1,preventDefault(){},currentTarget:{setPointerCapture(){}}});
  emit('blur');
  assert.deepEqual(calls,[[14,0],[15,0]]);
  const snapshots=[];
  function record(){snapshots.push(current.map(x=>[x.id,x.media.kind,x.media.url]))}
  features=[{properties:{id:42,stream_type:'hls',stream_url:' example '},geometry:{coordinates:[500,500]}}];
  emit('sourcedata',{sourceId:'cctv',isSourceLoaded:true});record();
  const saved=current;
  assert.equal(saved.length,1);
  missing=true;emit('moveend');record();assert.equal(current,saved);
  missing=false;emit('idle');assert.equal(current,saved);
  features=[];emit('zoomend');record();assert.equal(current.length,0);
  for(const fn of cleanups.reverse())fn();
  for(const set of events.values())assert.equal(set.size,0);
  return {calls,snapshots};
}
const baseline=run(source,WebAssembly);
assert.deepEqual(run(staged,WebAssembly),baseline);
assert.deepEqual(run(staged,undefined),baseline);
console.log('Installed TSX, staged WebAssembly and disabled-WebAssembly fallback matched',JSON.stringify(baseline));
