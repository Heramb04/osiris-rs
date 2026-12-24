import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
const stubs={
  'next/server':"export const NextResponse=class extends Response{static redirect(path,init){return new Response(null,{status:init.status,headers:{Location:path}})}}",
  '../../texas':"export const TEXAS_DISTRICTS={DAL:'Dallas',HOU:'Houston'},TXDOT_BASE='https://its.txdot.gov/its/DistrictIts/'",
  '../../budapest':"export const fetchBudapestPicture=async id=>globalThis.picture(id)"
};
registerHooks({resolve(name,ctx,next){
  if(Object.hasOwn(stubs,name))return {url:'data:text/javascript,'+encodeURIComponent(stubs[name]),shortCircuit:true};
  return next(name,ctx);
}});
const data=JSON.parse(readFileSync(0,'utf8'));
const modules={};
for(const k of ['stream','texas','budapest'])modules[k]=await import('./reference/camera-sources/'+k+'.ts');
for(const item of data){
  const mod=modules[item.kind];
  mod.clearStreamCache?.();
  mod.clearBudapestPictureCache?.();
  globalThis.fetch=async()=>new Response(item.body,{status:item.status});
  globalThis.picture=async()=>{
    const d=JSON.parse(item.body);
    if(!d.success||!d.data?.image)return null;
    const b=Buffer.from(d.data.image,'base64');
    return b.length>2&&b[0]===255&&b[1]===216?b:null;
  };
  const r=await mod.GET(new Request('http://localhost/?'+new URLSearchParams(item.query)));
  process.stdout.write(JSON.stringify([r.status,r.headers.get('location'),r.status===200?Buffer.from(await r.arrayBuffer()).toString('hex'):null])+'\n');
}
