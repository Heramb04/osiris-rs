// Produce a source overlay in a NEW directory. No writes to the installed app.
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

const base=fileURLToPath(new URL('../',import.meta.url));
const expected={
  'components/MapControls.tsx':'a4d6877b1871c65cf24641bcf8f2b2acb6ff5c8d9a746d67c07ec031212ac962',
  'components/CctvPreviews.tsx':'6f56a9a6f57814dbe4d8f263542becacbec2d75bcec53e52592a377a9e6ea99c',
  'lib/map-camera-controls.ts':'949e9b2d025e6cecb155b3969cc91582778d0e89073280f60edc788d721d4f1b',
  'lib/map-tile-layout.ts':'d81e2739397509a8286af39be046cdcffcc97c857fa18383d57e0cfa1170bd4e',
  'lib/camera-preview.ts':'469daa1bd0b67f5c4a0ad272abf1bb7420fcebf4174d16c866215e9845cc9444',
};
if(process.argv.length!==4)throw Error('Expected an Osiris source root and a new output folder');
const source=resolve(process.argv[2]),out=resolve(process.argv[3]);
const files={};
for(const [name,hash] of Object.entries(expected)){
  const bytes=readFileSync(join(source,'src',name));
  if(createHash('sha256').update(bytes).digest('hex')!==hash)throw Error('Unsupported source revision for '+name);
  files[name]=bytes.toString('utf8');
}
const wasm=readFileSync(join(base,'target/osiris-map.wasm'));
const {createEngine}=await import('./map.mjs');
const check={};
if(createEngine(wasm,check)===check)throw Error('Please rebuild the map module');
const adapter=readFileSync(join(base,'web/map.mjs'),'utf8');
const bridge=`import {createEngine} from './osiris-map.mjs';
import {createMapCameraControls} from './map-camera-controls';
import {layoutTile} from './map-tile-layout';
import {previewMedia} from './camera-preview';
import type {PreviewCamera} from '../components/CctvPreviews';
import type {Map as MlMap} from 'maplibre-gl';

const fallback = {
  createMapCameraControls, layoutTile, previewMedia,
  selectPreviews(_map:MlMap, _active:boolean, _previous:PreviewCamera[] | null): PreviewCamera[] | null | undefined {
    return undefined;
  },
};
function initialize():typeof fallback {
  if(typeof window==='undefined'||typeof WebAssembly==='undefined')return fallback;
  try {
    const raw=atob('${wasm.toString('base64')}');
    return createEngine(Uint8Array.from(raw,c=>c.charCodeAt(0)),fallback);
  }catch{
    return fallback;
  }
}
export const mapEngine=initialize();
`;
const controls=files['components/MapControls.tsx']
  .replace("import { createMapCameraControls, type CameraMove } from '@/lib/map-camera-controls';",
    "import type { CameraMove } from '@/lib/map-camera-controls';\nimport {mapEngine} from '@/lib/map-engine';\nconst {createMapCameraControls}=mapEngine;");
const previews=files['components/CctvPreviews.tsx']
  .replace("import { Maximize2 }", "import {mapEngine} from '@/lib/map-engine';\nimport { Maximize2 }")
  .replace('return layoutTile(pt,','return mapEngine.layoutTile(pt,')
  .replace('    let feats;',`    const selected = mapEngine.selectPreviews(map, active, null);
    if (selected === null) return;
    if (selected !== undefined) {
      setCams(prev => prev.length === selected.length && prev.every((p,i) => p.id === selected[i].id) ? prev : selected);
      return;
    }
    let feats;`);
if(!controls.includes('=mapEngine;')||!previews.includes('mapEngine.selectPreviews(')||
    !previews.includes('mapEngine.layoutTile('))throw Error('Unknown component structure');
mkdirSync(out,{mode:0o700});
for(const sub of ['components','lib'])mkdirSync(join(out,'src',sub),{recursive:true});
for(const [name,data] of Object.entries({'components/MapControls.tsx':controls,
  'components/CctvPreviews.tsx':previews,'lib/map-engine.ts':bridge,'lib/osiris-map.mjs':adapter})){
  writeFileSync(join(out,'src',name),data,{flag:'wx'});
}
console.log('Staged two components and their local runtime. Original files retained.');
