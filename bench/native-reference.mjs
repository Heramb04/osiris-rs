// Replay the installed route handlers with deterministic provider responses.
import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
const replies={
  'next/server':"export const NextResponse={json:(body,o)=>({status:o?.status??200,cache:o?.headers?.['Cache-Control']??null,body})}",
  '@/lib/geocoder':"export const geocoderStats=()=>({served:0,fromCache:0,sent:0,refused:0,failed:0,cached:0,active:0,queued:0,configured:false,shared:null})",
};
registerHooks({resolve(name,ctx,next){
  if(Object.hasOwn(replies,name))return {url:'data:text/javascript,'+encodeURIComponent(replies[name]),shortCircuit:true};
  return next(name,ctx);
}});
let row;
const OriginalDate=Date;
globalThis.Date=class extends OriginalDate {
  constructor(...args){if(args.length)super(...args);else super(row.now)}
  static now(){return row.now}
};
process.uptime=()=>12;
console.log=console.warn=console.error=()=>{};
globalThis.fetch=async address=>{
  const key=address.includes('planetary_k')?'kp':address.includes('alerts.json')?'alerts':
    address.includes('xray-flares')?'flares':'main';
  const input=row.sources[key];
  if(input===undefined)throw Error('offline');
  return {ok:input.status>=200&&input.status<300,status:input.status,json:async()=>input.body};
};
const data=JSON.parse(readFileSync(0,'utf8'));
const handlers={};
for(const name of new Set(data.map(r=>r.route)))handlers[name]=(await import('./reference/service/'+name+'.ts')).GET;
async function replay(print){
  let bytes=0;
  for(const item of data){
    row=item;
    const response=await handlers[row.route]();
    const json=JSON.stringify(response);
    bytes+=Buffer.byteLength(json);
    if(print)process.stdout.write(json+'\n');
  }
  return bytes;
}
if(process.argv[2]==='audit')await replay(true);
else for(let i=-4;i<15;i++){
  const t=performance.now();
  let bytes=0;
  for(let j=0;j<20;j++)bytes+=await replay(false);
  if(i>=0)process.stdout.write((performance.now()-t)+' '+bytes+'\n');
}
