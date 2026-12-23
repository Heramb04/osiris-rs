// Loopback-only route comparison. No live fetches, cameras or credentials.
import {registerHooks} from 'node:module';
import {createServer} from 'node:http';
import {once} from 'node:events';
import {performance} from 'node:perf_hooks';
import {setImmediate as turn} from 'node:timers/promises';
import assert from 'node:assert/strict';
import {feeds} from './reference/feed-health.ts';
import {monitor,record} from './reference/health-store.ts';

const [engine,mode]=process.argv.slice(2);
assert.ok(['original','rust'].includes(engine));
assert.ok(['audit','measure'].includes(mode));
const localFetch=globalThis.fetch.bind(globalThis);
let now=1_800_000_000_000, profile='ok', calls=0, active=0, peak=0, ais=false, gate;
const bodies={
  intel:{status:'ok',sanctions_entries:20618},news:{news:[1]},weather:{events:[]},
  earthquakes:{earthquakes:[]},flights:{total:6554},satellites:{satellites:[1]},
  fires:{fires:[1],source:'FIRMS'},'space-weather':{kp_available:true,kp_index:0},markets:{count:33},
  'gdelt-events':{events:[1]},rain:{frames:[1]},'air-quality':{stations:[1]},maritime:{ships:[1]},
  cctv:{total:77762,regions:['north','south'],pendingRegions:[]},radar:{outages:[]},
  conflicts:{zones:[1],totalHeadlines:1},'cloudflare-radar':{configured:false},
};
const destinations=new Map(Object.keys(feeds).map(id=>[
  id==='intel'?'http://127.0.0.1:4000/health':'http://127.0.0.1:3000/api/'+id+
    (id==='cctv'?'?summary=1':id==='cloudflare-radar'?'?probe=1':''),id]));
const seen=[];
async function fake(url,init){
  const id=destinations.get(String(url));
  if(!id||init.redirect!=='error'||init.cache!=='no-store'||!init.signal)throw Error('Invalid probe');
  calls++;active++;peak=Math.max(peak,active);seen.push(id);
  try {
    await gate;
    await turn();
    if(profile==='mixed'){
      if(id==='earthquakes')return new Response(null,{status:500});
      if(id==='rain')return new Response('{');
      if(id==='news')throw new DOMException('test','TimeoutError');
      if(id==='radar')throw Error('offline');
      if(id==='air-quality')return Response.json({...bodies[id],timestamp:new Date(now-3_600_001).toISOString()});
      if(id==='space-weather')return Response.json({kp_available:false});
      if(id==='cctv')return Response.json({...bodies[id],pendingRegions:['south']});
      if(id==='fires')return Response.json({fires:[],source:'Unknown'});
      if(id==='conflicts')return Response.json({zones:[1]});
      if(id==='flights')return Response.json({total:76});
      if(id==='weather')return Response.json({events:[1],degraded:true});
    }
    return Response.json(bodies[id]);
  } finally {active--;}
}
delete process.env.AIS_API_KEY;
Date.now=()=>now;
globalThis.fetch=fake;
const hook=registerHooks({resolve(spec,ctx,next){
  if(spec==='@/lib/feed-health'||spec==='@/lib/health-store')
    return next(new URL('./reference/'+spec.split('/').at(-1)+'.ts',import.meta.url).href,ctx);
  return next(spec,ctx);
}});
let api;
if(engine==='original'){
  const {GET}=await import('./reference/health-route.ts');
  api={GET,async done(){while(monitor.running)await turn()},close(){}};
}else{
  const {createHealth}=await import('../compat/health.mjs');
  api=createHealth({monitor:()=>monitor,fetch:fake,now:()=>now,ais:()=>ais});
}
hook.deregister();
const server=createServer(async(req,res)=>{
  try {
    const response=await api.GET(new Request('http://127.0.0.1'+req.url));
    res.writeHead(response.status,Object.fromEntries(response.headers));
    res.end(Buffer.from(await response.arrayBuffer()));
  } catch(e){console.error(e.message);res.writeHead(500);res.end()}
});
server.listen(0,'127.0.0.1');await once(server,'listening');
const url='http://127.0.0.1:'+server.address().port+'/api/health/feeds';
async function get(force=false){
  const r=await localFetch(url+(force?'?refresh=1':''));
  assert.equal(r.status,200);assert.equal(r.headers.get('cache-control'),'no-store');
  const data=await r.json();
  assert.deepEqual(data.checks.map(x=>x.name),Object.values(feeds));
  return data;
}
async function sweep(force=false){
  const before=calls;seen.length=0;
  assert.equal((await get(force)).running,true);
  await api.done();
  assert.equal(calls-before,ais?17:16);
  assert.deepEqual([...seen].sort(),Object.keys(feeds).filter(id=>ais||id!=='maritime').sort());
  const report=await get();assert.equal(report.running,false);
  return report;
}
async function audit(){
  const out={};
  let resume;
  gate=new Promise(done=>{resume=done});
  out.start=await get();
  const burst=await Promise.all(Array.from({length:12},()=>get(true)));
  for(const row of burst)assert.deepEqual(row,out.start);
  assert.equal(calls,3);resume();await api.done();gate=undefined;
  out.settled=await get();
  now+=59999;
  out.throttled=await get(true);assert.equal(calls,16);
  now++;
  profile='mixed';ais=true;process.env.AIS_API_KEY='synthetic';
  record(monitor.hosts,'provider.example','ok','HTTP 200');
  record(monitor.hosts,'provider.example','down','HTTP 403');
  out.partial=await sweep(true);
  profile='ok';
  now+=300000;
  out.recovered=await sweep();
  now+=300000;
  // Very old results are rendered stale while the next sweep is waiting.
  gate=new Promise(done=>{resume=done});
  now+=120001;
  out.overdue=await get();
  resume();await api.done();gate=undefined;
  for(const [i,delay] of [15000,30000,60000,60000,300000].entries()){
    now=i===0?now+300000:out['network'+(i-1)].next;
    for(const host of ['a.example','b.example','c.example'])
      record(monitor.hosts,host,i===4?'ok':'down',i===4?'HTTP 200':'Temporary DNS lookup failure');
    const report=await sweep();
    assert.equal(report.next-now,delay);out['network'+i]=report;
  }
  record(monitor.hosts,'edge.example','down','HTTP 502');
  now+=599999;out.beforeExpiry=await sweep();
  now++;out.expired=await get();
  assert.equal(out.expired.hosts.length,0);assert.equal(peak,3);
  console.log(JSON.stringify({calls,peak,out}));
}
async function measure(){
  await sweep();
  for(let i=-5;i<60;i++){
    const start=performance.now();const result=await get();
    const elapsed=performance.now()-start;
    assert.equal(result.running,false);assert.equal(calls,16);
    if(i>=0)console.log('cache,'+i+','+elapsed);
  }
  for(let i=-3;i<12;i++){
    now+=300000;const start=performance.now();await sweep();
    const elapsed=performance.now()-start;
    if(i>=0)console.log('refresh,'+i+','+elapsed);
  }
}
try {await (mode==='audit'?audit():measure())}
finally {server.close();server.closeAllConnections();api.close()}
