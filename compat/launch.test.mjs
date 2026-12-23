import {test} from 'node:test';
import assert from 'node:assert/strict';
import {install} from './launch.mjs';

const pathname='/api/health/feeds';
function fixture(path=pathname){
  const fallback=()=>Response.json({fallback:true});
  const route={definition:{kind:'APP_ROUTE',pathname:path},resolveHandler(){return fallback}};
  return {route,fallback};
}
const get=route=>route.resolveHandler('GET')(new Request('http://localhost'+pathname+'?refresh=1'));

test('only the exact GET reaches the worker',async()=>{
  const {route,fallback}=fixture();
  let opened=0;
  assert.ok(install(route,()=>{opened++;return {GET:req=>Response.json({url:req.url})}}));
  for(const method of ['HEAD','OPTIONS','POST','DELETE'])assert.equal(route.resolveHandler(method),fallback);
  assert.equal((await route.resolveHandler('GET')(new Request('http://localhost/other'))).headers.has('X-Osiris-Health'),false);
  assert.equal(opened,0);
  const reply=await get(route);
  assert.equal(reply.headers.get('X-Osiris-Health'),'rust');
  assert.equal((await reply.json()).url,'http://localhost'+pathname+'?refresh=1');
  await get(route);
  assert.equal(opened,1);
});

test('a broken worker is closed once and the same request reaches the real handler',async()=>{
  const {route}=fixture();
  let starts=0,closed=0,warnings=0;
  install(route,()=>{starts++;return {GET(){throw Error('fixture')},close(){closed++}}},()=>warnings++);
  for(let i=0;i<2;i++){
    const reply=await get(route);
    assert.equal(reply.headers.get('X-Osiris-Health'),'original');
    assert.deepEqual(await reply.json(),{fallback:true});
  }
  assert.deepEqual([starts,closed,warnings],[1,1,1]);
});

test('unknown builds and other routes stay untouched',()=>{
  for(const entry of [null,{},fixture('/api/health').route,fixture('/api/health/feeds/extra').route]){
    const before=entry?.resolveHandler;
    assert.equal(install(entry),false);
    assert.equal(entry?.resolveHandler,before);
  }
});

test('all 101 installed routes retain their declared methods except the selected GET',async()=>{
  const {default:routes}=await import('../fixtures/routes.json',{with:{type:'json'}});
  assert.equal(Object.keys(routes).length,101);
  let changed=0;
  for(const [path,methods] of Object.entries(routes)){
    const {route,fallback}=fixture(path);
    assert.equal(install(route),path===pathname);
    for(const method of methods){
      const delegated=route.resolveHandler(method)===fallback;
      assert.equal(delegated,path!==pathname||method!=='GET');
      if(!delegated)changed++;
    }
  }
  assert.equal(changed,1);
});
