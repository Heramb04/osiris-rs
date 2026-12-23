import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {createEngine} from './map.mjs';
import * as legacy from '../bench/reference/map/selection.ts';
import {previewMedia} from '../bench/reference/map/camera-preview.ts';
const bytes=readFileSync(new URL('../target/osiris-map.wasm',import.meta.url));
const original={...legacy,previewMedia};
function ready(){
  const engine=createEngine(bytes,original,assert.fail);
  assert.notEqual(engine,original);
  return engine;
}
const feature=(id,x,kind='hls')=>({properties:{id,stream_type:kind,stream_url:'fixture'},geometry:{coordinates:[x,450]}});
function view(rows){
  return {getZoom:()=>13,getCanvas:()=>({clientWidth:3000,clientHeight:1000}),
    project:([x,y])=>({x,y}),queryRenderedFeatures:()=>rows};
}
test('real module loads without imports and the adapter actually uses Rust',()=>{
  assert.deepEqual(WebAssembly.Module.imports(new WebAssembly.Module(bytes)),[]);
  assert.notEqual(ready().selectPreviews,original.selectPreviews);
});
test('absent, truncated and incompatible modules preserve original functions',()=>{
  for(const b of [undefined,bytes.slice(0,17),new Uint8Array([0,97,115,109,1,0,0,0])]){
    let warnings=0;
    assert.equal(createEngine(b,original,()=>warnings++),original);
    assert.equal(warnings,1);
  }
});
test('tied positions, video limits, duplicate ids and skipped streams retain priority',()=>{
  const rows=[feature('a',1400),feature('b',1600),feature('c',1200),feature('d',1800),
    feature('e',1000),feature('f',2000),feature('c',800),feature('g',800,'jpeg'),
    feature('g',800,'jpg'),feature('h',2200,'mjpeg'),feature('i',600,'jpg'),feature('j',2400,'jpg')];
  const engine=ready(),map=view(rows);
  const cams=engine.selectPreviews(map,true,[]);
  assert.deepEqual(cams,original.selectPreviews(map,true,[]));
  assert.deepEqual(cams.map(c=>c.id),['a','b','c','d','g','h','i','j']);
  assert.equal(engine.selectPreviews(map,true,cams),cams);
  assert.deepEqual(engine.selectPreviews(view([]),true,cams),[]);
});
test('layer unavailable preserves current tile objects',()=>{
  const engine=ready(),map=view([feature('a',500)]);
  const prev=engine.selectPreviews(map,true,[]);
  map.queryRenderedFeatures=()=>{throw Error('layer missing')};
  assert.equal(engine.selectPreviews(map,true,prev),prev);
});
test('nested selection cannot corrupt the in-progress tile set',()=>{
  const engine=ready(),map=view([feature('a',1050),feature('b',1550)]);
  const project=map.project;
  map.project=coords=>{
    assert.equal(engine.selectPreviews(view([feature('inner',1200)]),true,[])[0].id,'inner');
    return project(coords);
  };
  assert.deepEqual(engine.selectPreviews(map,true,[]).map(c=>c.id),['b','a']);
});
test('React adapter can distinguish a missing layer from a valid empty viewport',()=>{
  const engine=ready(),map=view([]);
  assert.deepEqual(engine.selectPreviews(map,true,null),[]);
  map.queryRenderedFeatures=()=>{throw Error('loading')};
  assert.equal(engine.selectPreviews(map,true,null),null);
});
