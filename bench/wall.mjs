import {registerHooks} from 'node:module';
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
registerHooks({resolve(name,ctx,next){
  if(name==='./vision/detect'&&ctx.parentURL.endsWith('/wall/camera-wall.ts'))
    return {url:new URL('./reference/wall/vision/detect.ts',import.meta.url).href,shortCircuit:true};
  return next(name,ctx);
}});
const [which,mode]=process.argv.slice(2);
const reference=await import('./reference/wall/camera-wall.ts');
const api=which==='original'?reference:(await import('../web/wall/adapter.mjs')).createWall(
  readFileSync(new URL('../target/osiris-wall.wasm',import.meta.url)),reference,assert.fail);
if(which!=='original'){
  assert.notEqual(api.addToWall,reference.addToWall);
  assert.notEqual(api.wallTotals,reference.wallTotals);
}
const ids=['000','0','1','cam-A','cam-a','東京','left','right','next','10','11','A','B','C','D','E','F','G','H','19'];
const labels=['person','bicycle','car','motorcycle','airplane','bus','train','truck','boat'];
const colours=['white','silver','grey','black','red','orange','yellow','green','blue','purple','brown'];
const rows=[];
for(let i=0;i<1152;i++){
  const count=i%9;
  const wall=Array.from({length:count},(_,k)=>({id:ids[(i+k)%ids.length],from:'old-'+k}));
  const asked=Array.from({length:Math.floor(i/9)%16},(_,k)=>({
    id:ids[(i+Math.floor(i/144)+k*(i%5+1))%ids.length],from:'new-'+k}));
  const looks=wall.map((_,k)=>{
    const t=i*31+k*17;
    if(t%13===0)return null;
    const status=['done','working','error','working'][t%4];
    if(t%7===0)return {status};
    const counts={},palette={};
    for(let n=0;n<5;n++){
      counts[labels[(t+n*2)%9]]=(t+n)%11;
      palette[colours[(t+n*3)%11]]=(t+2*n)%8;
    }
    const moving=t%50,standing=t%9;
    return {status,analysis:{counts,colours:t%3?palette:null},
      watch:t%4?undefined:{count:{tally:{vehicles:moving+standing,people:t%10,moving,standing}}}};
  });
  rows.push({wall,asked,looks});
}
const hash=x=>createHash('sha256').update(JSON.stringify(x)).digest('hex');
function check(){
  const decisions=[],totals=[],grids=[];
  for(let n=0;n<=8;n++)grids.push([api.wallColumns(n),api.spotlightGrid(n)]);
  for(const {wall,asked,looks} of rows){
    const before=JSON.stringify([wall,asked,looks]);
    for(const makeRoom of [false,true]){
      const result=api.addToWall(wall,asked,makeRoom);
      assert.ok(result.wall.length<=8);
      assert.equal(new Set(result.wall.map(c=>c.id)).size,result.wall.length);
      for(const c of result.wall)assert.ok(wall.includes(c)||asked.includes(c));
      for(const list of [result.added,result.open,result.refused])
        for(const c of list)assert.ok(asked.includes(c));
      if(!makeRoom)assert.deepEqual(result.wall.slice(0,wall.length),wall);
      decisions.push(result);
    }
    totals.push(api.wallTotals(looks));
    assert.equal(JSON.stringify([wall,asked,looks]),before);
  }
  const full=ids.slice(0,8).map(id=>({id}));
  return {decisions:[decisions.length,hash(decisions)],totals:[totals.length,hash(totals)],grids,
    manual:api.addToWall(full,[{id:'ninth'}]),assistant:api.addToWall(full,[full[1],{id:'new'},{id:'next'}],true)};
}
if(mode==='audit')console.log(JSON.stringify(check()));
else{
  for(let round=-5;round<20;round++){
    let checkA=0,checkB=0;
    const start=performance.now();
    for(const {wall,asked} of rows){
      for(const makeRoom of [false,true]){
        const r=api.addToWall(wall,asked,makeRoom);
        checkA+=r.wall.length+r.added.length*3+r.open.length*7+r.refused.length*11;
      }
    }
    const mid=performance.now();
    for(const {looks} of rows){
      const t=api.wallTotals(looks);
      checkB+=t.vehicles+t.people+t.working+(t.busiest?.index??0)+(t.counted?.streams??0);
    }
    const end=performance.now();
    if(round>=0)console.log(mid-start,end-mid,checkA,checkB);
  }
}
