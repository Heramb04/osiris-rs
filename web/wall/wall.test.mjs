import {test} from 'node:test';
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {createWall} from './adapter.mjs';
const wasm=readFileSync(new URL('../../target/osiris-wall.wasm',import.meta.url));
const installed={WALL_MAX:8,wallTotals:()=> 'fallback',addToWall:()=> 'fallback'};
const wall=createWall(wasm,installed,assert.fail);
const full=Array.from({length:8},(_,id)=>({id:String(id),active:true}));
test('original object identity survives a duplicate or a refused ninth click',()=>{
  const another={id:'0'},extra={id:'9'};
  const r=wall.addToWall(full,[another,extra,extra]);
  assert.equal(r.open[0],another);
  assert.equal(r.refused[0],extra);
  assert.equal(r.refused.length,1);
  full.forEach((cam,i)=>assert.equal(r.wall[i],cam));
});
test('assistant only makes room for new cameras and preserves existing requests',()=>{
  const r=wall.addToWall(full,[{id:'1'},{id:'x'},{id:'y'}],true);
  assert.deepEqual(r.wall.map(c=>c.id),['1','3','4','5','6','7','x','y']);
  const keep=wall.addToWall(full,[...full,{id:'z'}],true);
  assert.deepEqual(keep.wall,full);
  assert.equal(keep.refused[0].id,'z');
});
test('working with no frame, tied counts and all-zero views',()=>{
  const look={status:'working',analysis:{counts:{car:2,person:1,boat:3},colours:null}};
  const t=wall.wallTotals([null,{status:'working'},look,look]);
  assert.equal(t.vehicles,4);
  assert.equal(t.working,3);
  assert.equal(t.busiest.index,2);
  assert.equal(t.counted,null);
  assert.equal(wall.wallTotals([{analysis:{counts:{car:0}}}]).busiest,null);
});
test('invalid module, unexpected capacity and invalid counts keep the existing path',()=>{
  for(const bytes of [new Uint8Array(0),wasm.subarray(0,8)])
    assert.equal(createWall(bytes,installed,()=>{}),installed);
  const other={WALL_MAX:10};
  assert.equal(createWall(wasm,other,()=>{}),other);
  assert.equal(wall.wallTotals([{analysis:{counts:{car:-1}}}]),'fallback');
  assert.equal(wall.addToWall([...full,{id:'9'}],[]),'fallback');
});
