// Keep HTTP I/O in the installed Node app so its existing provider observer stays authoritative.
// Rust receives compact observations over private pipes, never request headers, keys or URLs.
import {spawn} from 'node:child_process';
import {createInterface} from 'node:readline';
import {fileURLToPath} from 'node:url';
import {join} from 'node:path';

const fields={news:'news',weather:'events',earthquakes:'earthquakes',satellites:'satellites',fires:'fires',
  'gdelt-events':'events',rain:'frames','air-quality':'stations',maritime:'ships',radar:'outages',conflicts:'zones'};
const known=new Set([...Object.keys(fields),'intel','flights','markets','space-weather','cctv','cloudflare-radar']);
const root=fileURLToPath(new URL('../',import.meta.url));
const defaultBinary=join(process.env.CARGO_TARGET_DIR||join(root,'target'),'release','osiris-health');

export function normalize(id,d,now){
  if(!d||typeof d!=='object')return {invalid:true};
  const list=d[fields[id]];
  const count=id==='intel'?Number(d.sanctions_entries):id==='cctv'?Number(d.total):
    id==='markets'?d.count:id==='flights'?d.total:Array.isArray(list)?list.length:undefined;
  const source=String(d.source);
  // Only fixed labels needed by the classifier cross the boundary.
  return {
    error:!!d.error,stale:!!d.stale||/stale/i.test(source),degraded:!!d.degraded,
    source:['Unknown','NASA-EONET'].includes(source)?source:/offline/i.test(source)?'offline':'',
    count:Number.isSafeInteger(count)&&count>=0?count:undefined,
    age:now-Date.parse(String(d.timestamp)),ready:d.status==='ok',configured:!!d.configured,
    kp:d.kp_available&&typeof d.kp_index==='number'?d.kp_index:undefined,headlines:!!d.totalHeadlines,
    regions:Array.isArray(d.regions)?d.regions.length:undefined,
    pending:id==='cctv'&&Array.isArray(d.pendingRegions)?d.pendingRegions:undefined,
  };
}

function channel(binary,stop){
  const child=spawn(binary,[],{stdio:['pipe','pipe','ignore'],env:{},cwd:root});
  const queue=[];
  let closed=false;
  function close(){
    if(closed)return;
    closed=true;stop.abort();
    for(const item of queue.splice(0)){clearTimeout(item.timer);item.reject(Error('Health worker unavailable'));}
    child.stdin.destroy();
    if(child.exitCode===null && !child.signalCode)child.kill('SIGKILL');
  }
  child.once('error',close);child.once('exit',close);
  child.stdin.on('error',close);child.stdout.on('error',close);
  const reader=createInterface({input:child.stdout});
  reader.on('line',line=>{
    const item=queue[0];
    if(!item)return close();
    try{
      const reply=JSON.parse(line);
      if(reply?.error)throw Error('Rejected health update');
      clearTimeout(item.timer);queue.shift();item.resolve(reply);
    }catch{close()}
  });
  reader.once('close',close);
  function send(message){
    if(closed||queue.length>=128)return Promise.reject(Error('Health channel unavailable'));
    const line=JSON.stringify(message)+'\n';
    if(Buffer.byteLength(line)>=512*1024)return Promise.reject(Error('Health observation too large'));
    return new Promise((resolve,reject)=>{
      const timer=setTimeout(close,4000);
      queue.push({resolve,reject,timer});
      try{child.stdin.write(line)}catch{close()}
    });
  }
  return {send,close,pid:child.pid};
}

export function createHealth({monitor=()=>globalThis.__osirisHealth,fetch=globalThis.fetch,
  now=Date.now,ais=()=>Boolean(process.env.AIS_API_KEY),binary=defaultBinary}={}){
  const stop=new AbortController();
  const worker=channel(binary,stop);
  const hosts=()=>Array.from(monitor()?.hosts?.values()||[])
    .filter(h=>h.state!=='ok').slice(-500)
    .map(({name,state,at,good,detail})=>({name,state,at,good,detail}));
  let pending=Promise.resolve(),active,stable,sequence=0;
  // Drain results on each poll so a user can still see partial progress.
  function takeResults(){
    if(!active?.results.length)return {};
    return {generation:active.generation,results:active.results.splice(0)};
  }
  async function probe(id){
    if(!known.has(id))throw Error('Unknown feed');
    if(id==='maritime'&&!ais())return {failure:'no-ais'};
    const url=id==='intel'?'http://127.0.0.1:4000/health':'http://127.0.0.1:3000/api/'+id+
      (id==='cctv'?'?summary=1':id==='cloudflare-radar'?'?probe=1':'');
    try{
      const timeout=AbortSignal.timeout(id==='air-quality'?85000:id==='satellites'?65000:30000);
      const res=await fetch(url,{cache:'no-store',redirect:'error',signal:AbortSignal.any([stop.signal,timeout])});
      if(!res.ok){await res.body?.cancel();return {failure:'http',code:res.status}}
      return normalize(id,await res.json(),now());
    }catch(e){
      return {failure:e instanceof SyntaxError?'json':e?.name==='TimeoutError'?'timeout':'connection'};
    }
  }
  async function sweep(plan,generation){
    active={generation,results:[]};
    await Promise.all(Array.from({length:3},async()=>{
      while(plan.length&&!stop.signal.aborted){
        const id=plan.shift();
        const data=await probe(id);
        active.results.push({id,data,at:now()});
      }
    }));
    const finish=worker.send({op:'finish',generation,now:now(),hosts:hosts(),...takeResults()});
    active=undefined;
    await finish;
  }
  async function GET(request){
    const refresh=new URL(request.url).searchParams.get('refresh')==='1';
    if(stop.signal.aborted)throw Error('Health worker unavailable');
    const at=now(),errors=hosts();
    if(stable&&!refresh&&!errors.length&&at>=stable.at&&at<stable.next)
      return Response.json({...stable,at},{headers:{'Cache-Control':'no-store'}});
    const key=++sequence;
    stable=undefined;
    const {plan,report,generation}=await worker.send({op:'poll',now:at,hosts:errors,refresh,...takeResults()});
    // Never cache a running report or a host failure. The deadline is set by Rust.
    if(key===sequence&&!report.running&&!errors.length&&report.checks.every(
      row=>row.state!=='ok'||row.at+420000>=report.next))stable=report;
    if(plan){
      pending=sweep(plan,generation);
      pending.catch(worker.close);
    }
    return Response.json(report,{headers:{'Cache-Control':'no-store'}});
  }
  return {GET,done:()=>pending,close:worker.close,pid:worker.pid};
}
