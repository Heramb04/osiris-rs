import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import {previewMedia,refreshInterval,VIDEO_KINDS} from './reference/map/camera-preview.ts';
const inputs=JSON.parse(readFileSync(0));
const replay=()=>JSON.stringify(inputs.map(c=>{
 const media=previewMedia(c);
 return media?{...media,video:VIDEO_KINDS.has(media.kind),refresh:refreshInterval(media.kind)}:null;
}));
if(process.argv[2]==='audit')console.log(replay());
else for(let i=-5;i<20;i++){
  const start=performance.now();
  let size=0;
  for(let j=0;j<100;j++)size+=replay().length;
  if(i>=0)console.log(performance.now()-start,size);
}
