// Run the original weather route and cache with isolated provider recordings.
import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
const virtual={
  'next/server':"export const NextResponse={json:(body,o)=>({status:o?.status??200,cache:o?.headers?.['Cache-Control']??null,body})}",
  '@/lib/stealthFetch':"export const stealthFetch=(...args)=>fetch(...args)"
};
registerHooks({resolve(name,ctx,next){
  if(name==='@/lib/sourceCache')return {url:new URL('./reference/weather/sourceCache.ts',import.meta.url).href,shortCircuit:true};
  if(Object.hasOwn(virtual,name))return {url:'data:text/javascript,'+encodeURIComponent(virtual[name]),shortCircuit:true};
  return next(name,ctx);
}});
let row;
const OriginalDate=Date;
globalThis.Date=class extends OriginalDate {
  constructor(...args){if(args.length)super(...args);else super(row.now)}
  static now(){return row.now}
};
console.log=console.warn=console.error=()=>{};
globalThis.fetch=async address=>{
  const key=address.includes('eonet')?'eonet':address.includes('weather.gov')?'nws':'gdacs';
  const input=row.sources[key];
  if(!input)throw Error('offline');
  return {ok:input.status>=200&&input.status<300,status:input.status,json:async()=>input.body,text:async()=>input.body};
};
const data=JSON.parse(readFileSync(0,'utf8'));
const {GET}=await import('./reference/weather/route.ts');
for(row of data) process.stdout.write(JSON.stringify(await GET())+'\n');
