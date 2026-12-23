// Exercise the generated application module with the exact reference implementation.
import {registerHooks} from 'node:module';
import {test} from 'node:test';
import assert from 'node:assert/strict';
import {cpSync,mkdirSync,mkdtempSync,rmSync} from 'node:fs';
import {join} from 'node:path';
import {pathToFileURL} from 'node:url';
import {tmpdir} from 'node:os';
import {execFileSync} from 'node:child_process';

test('source overlay uses Rust when available and the original during SSR or disablement',async t=>{
  const temp=mkdtempSync(join(tmpdir(),'osiris-wall-'));
  t.after(()=>rmSync(temp,{recursive:true,force:true}));
  const source=join(temp,'source'),dest=join(temp,'overlay');
  mkdirSync(join(source,'src'),{recursive:true});
  cpSync('bench/reference/wall',join(source,'src/lib'),{recursive:true});
  const stage=()=>execFileSync(process.execPath,['web/wall/stage.mjs',source,dest],{stdio:'pipe'});
  stage();
  assert.throws(stage); // Never replace an existing directory.
  const dir=pathToFileURL(join(dest,'src/lib/'));
  const hooks=registerHooks({resolve(specifier,context,next){
    if(specifier==='./vision/detect')
      return {url:new URL('../../bench/reference/wall/vision/detect.ts',import.meta.url).href,shortCircuit:true};
    if(specifier==='./wall-original')return {url:new URL('wall-original.ts',dir).href,shortCircuit:true};
    return next(specifier,context);
  }});
  const wasm=globalThis.WebAssembly;
  t.after(()=>{hooks.deregister();delete globalThis.window;globalThis.WebAssembly=wasm});
  const original=await import(new URL('wall-original.ts',dir));
  for(const mode of ['server','browser','disabled']){
    if(mode!=='server')globalThis.window={};
    if(mode==='disabled')globalThis.WebAssembly=undefined;
    const app=await import(new URL('camera-wall.ts?mode='+mode,dir));
    assert.equal(app.addToWall===original.addToWall,mode!=='browser');
    assert.equal(app.wallTotals===original.wallTotals,mode!=='browser');
    const wall=Array.from({length:8},(_,i)=>({id:String(i)}));
    const asked=[{id:'9'},wall[1],{id:'10'}];
    const looks=[{status:'working',analysis:{counts:{car:7,person:2},colours:{white:5}}},null];
    assert.deepEqual(app.addToWall(wall,asked),original.addToWall(wall,asked));
    assert.deepEqual(app.addToWall(wall,asked,true),original.addToWall(wall,asked,true));
    assert.deepEqual(app.wallTotals(looks),original.wallTotals(looks));
    assert.deepEqual(app.spotlightGrid(8),original.spotlightGrid(8));
  }
});
