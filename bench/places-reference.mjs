import {readFileSync} from 'node:fs';
import {indexPlaces,searchIndex,nearestTown,placesNamed,placeLabel} from './reference/places.ts';
import {performance} from 'node:perf_hooks';
const rows=JSON.parse(readFileSync(0));
const t=performance.now();
const index=indexPlaces(JSON.parse(readFileSync('assets/places.json')));
const setup=performance.now()-t;
const project=p=>p==null?null:[placeLabel(p),p.kind,p.lat,p.lng,p.population,p.capital];
function replay(){
 return rows.map(([op,...args])=>{
    if(op==='near')return project(nearestTown(index,...args));
    if(op==='name')return placesNamed(index,...args).map(project);
    return searchIndex(index,...args).map(project);
 });
}
if(process.argv[2]==='audit')console.log(JSON.stringify(replay()));
else{
  console.log(setup);
  for(let i=-2;i<8;i++){
    const start=performance.now();
    const n=JSON.stringify(replay()).length;
    console.log(i,performance.now()-start,n);
  }
}
