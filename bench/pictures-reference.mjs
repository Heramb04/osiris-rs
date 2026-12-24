// Original handlers. No network, disk cache or camera requests.
import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
registerHooks({resolve(s,c,next){
  if(s==='@/lib/sourceCache'||s==='./queensland')
    return {url:'data:text/javascript,export const cachedSource=()=>null,currentOnly=()=>null',shortCircuit:true};
  if(/^\.\.\/[a-z-]+$/.test(s))return next(s+'.ts',c);
  return next(s,c);
}});
let row;
Date.now=()=>row.now;
globalThis.fetch=async()=>({ok:true,status:200,json:async()=>row.input,text:async()=>row.input});
console.warn=()=>{};
const rows=JSON.parse(readFileSync(0,'utf8'));
const modules={};
for(const name of new Set(rows.map(r=>r.provider))){
  const {GET}=await import('./reference/pictures/'+name+'/route.ts');
  const mod=await import('./reference/pictures/'+name+'.ts');
  modules[name]={GET,reset:Object.entries(mod).find(([k])=>k.startsWith('reset'))?.[1]};
}
async function replay(audit){
  let size=0;
  for(const r of rows){
    row=r;
    const {GET,reset}=modules[r.provider];
    reset?.();
    const key=r.provider==='andorra'?'img':'id';
    const res=await GET({url:'http://localhost/?'+new URLSearchParams({[key]:r.id})});
    const out=JSON.stringify({status:res.status,location:res.headers.get('location'),error:res.ok||res.status===302?null:(await res.json()).error});
    size+=out.length;
    if(audit)process.stdout.write(out+'\n');
  }
  return size;
}
if(process.argv[2]==='audit')await replay(true);
else for(let i=-3;i<12;i++){
  const start=performance.now();
  let n=0;
  for(let j=0;j<6;j++)n+=await replay(false);
  if(i>=0)process.stdout.write((performance.now()-start)+' '+n+'\n');
}
