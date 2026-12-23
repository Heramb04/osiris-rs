import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createHealth} from './health.mjs';

const request=new Request('http://localhost/api/health/feeds');
test('polling during a sweep exposes partial progress and preserves completion times',async t=>{
  const partial=Promise.withResolvers(), resume=Promise.withResolvers();
  let now=10_000_000,calls=0;
  const api=createHealth({now:()=>now,ais:()=>false,fetch:async()=>{
    if(++calls===4)partial.resolve();
    if(calls>1)await resume.promise;
    return Response.json({status:'ok',sanctions_entries:7});
  }});
  t.after(()=>{resume.resolve();api.close()});
  await api.GET(request);
  await partial.promise;
  now+=1000;
  const progress=await (await api.GET(request)).json();
  assert.equal(progress.running,true);
  assert.equal(progress.checks[0].good,now-1000);
  assert.equal(progress.checks.filter(x=>x.state==='waiting').length,16);
  resume.resolve();await api.done();
  const result=await api.GET(request);
  assert.equal(result.headers.get('cache-control'),'no-store');
  assert.equal((await result.json()).running,false);
  assert.equal(calls,16);
});
test('settled reports track host failures, recovery, time, expiry and worker loss',async t=>{
  let now=10_000_000,calls=0;
  const hosts=new Map();
  const api=createHealth({monitor:()=>({hosts}),now:()=>now,ais:()=>false,
    fetch:async()=>{calls++;return Response.json({news:[]})}});
  t.after(api.close);
  const get=async()=> (await api.GET(request)).json();
  await get();await api.done();const settled=await get();
  now++;
  assert.deepEqual(await get(),{...settled,at:now});
  hosts.set('edge.example',{state:'down',detail:'HTTP 502',name:'edge.example',at:now});
  assert.equal((await get()).hosts.length,1);
  hosts.clear();
  assert.equal((await get()).hosts.length,0);
  now=settled.next;
  assert.equal((await get()).running,true);
  await api.done();
  assert.equal(calls,32);
  api.close();
  await assert.rejects(get,/unavailable/);
});
test('shutdown cancels exactly the three pending requests',async()=>{
  let cancelled=0;
  const api=createHealth({fetch:async(_url,{signal})=>new Promise((_,reject)=>{
    signal.addEventListener('abort',()=>{cancelled++;reject(signal.reason)},{once:true});
  })});
  try {
    await api.GET(request);api.close();
    await assert.rejects(api.done(),/unavailable/);
    assert.equal(cancelled,3);
  } finally {api.close()}
});
