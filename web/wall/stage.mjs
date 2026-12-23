// Emit an overlay for a separate source copy without changing an installation.
import {mkdirSync,readFileSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {createWall} from './adapter.mjs';

if(process.argv.length!==4)throw Error('Expected a trusted source root and a new destination');
const source=resolve(process.argv[2]),out=resolve(process.argv[3]);
const root=fileURLToPath(new URL('../../',import.meta.url));
const prior=readFileSync(join(source,'src/lib/camera-wall.ts'));
if(!prior.equals(readFileSync(join(root,'bench/reference/wall/camera-wall.ts'))))
  throw Error('Unexpected camera wall source. No files written.');
const bytes=readFileSync(join(root,'target/osiris-wall.wasm'));
const test={WALL_MAX:8};
if(createWall(bytes,test)===test)throw Error('Build the local camera wall module first');
const bridge=`import * as installed from './wall-original';
import {createWall} from './wall-adapter.mjs';
export type {WallCamera,Added,WallMode,WallTotals} from './wall-original';
export {WALL_MAX} from './wall-original';

function load(){
  if(typeof window==='undefined'||typeof WebAssembly==='undefined')return installed;
  try{
    const bytes=Uint8Array.from(atob('${bytes.toString('base64')}'),c=>c.charCodeAt(0));
    return createWall(bytes,installed);
  }catch{return installed}
}
const engine=load();
export const addToWall:typeof installed.addToWall=engine.addToWall;
export const wallColumns:typeof installed.wallColumns=engine.wallColumns;
export const spotlightGrid:typeof installed.spotlightGrid=engine.spotlightGrid;
export const wallTotals:typeof installed.wallTotals=engine.wallTotals;
`;
mkdirSync(out,{mode:0o700});
const lib=join(out,'src/lib');
mkdirSync(lib,{recursive:true});
for(const [file,data] of Object.entries({'wall-original.ts':prior,
  'wall-adapter.mjs':readFileSync(join(root,'web/wall/adapter.mjs')),'camera-wall.ts':bridge})){
  writeFileSync(join(lib,file),data,{flag:'wx'});
}
console.log('Staged the camera wall with its original TypeScript fallback.');
