// Project a synthetic row into the existing dashboard's input shape.
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import {feeds, classify} from './reference/feed-health.ts';
const now = Date.UTC(2026,0,1);
const arrays={news:'news',weather:'events',earthquakes:'earthquakes',satellites:'satellites',fires:'fires',
    'gdelt-events':'events',rain:'frames','air-quality':'stations',maritime:'ships',radar:'outages',conflicts:'zones'};
const rows = readFileSync(process.argv[2],'utf8').split(/\r?\n/).filter(x=>x&&!x.startsWith('#')).map(line=>{
  const parts=line.split('|');
  if(parts.length!==8||!Object.hasOwn(feeds,parts[0])) throw Error('Invalid fixture row '+line);
  const [id,n,source,age,tags,kp,regions,pending]=parts;
  const has=t=>tags.split(',').includes(t);
  const data={source,stale:has('stale'),error:has('error'),degraded:has('degraded'),configured:has('configured'),
    status:has('ready')?'ok':'down',kp_available:has('available'),totalHeadlines:has('headlines')?1:0};
  if(age)data.timestamp=new Date(now-Number(age)).toISOString();
  if(kp)data.kp_index=Number(kp);
  if(n){
    if(arrays[id])data[arrays[id]]=Array(Number(n));
    else data[id==='intel'?'sanctions_entries':id==='markets'?'count':'total']=Number(n);
  }
  if(regions){data.regions=regions.split(',');data.pendingRegions=pending?pending.split(','):[];}
  return [id,has('invalid')?null:data];
});
if(new Set(rows.map(([id])=>id)).size!==Object.keys(feeds).length)throw Error('Incomplete coverage');
if(process.argv[3]==='audit'){
  for(const [id,obj] of rows){
    const {state,detail}=classify(id,obj,now);
    console.log([id,state,detail].join('|'));
  }
}else{
  for(let i=-3;i<10;i++){
    let sum=0;
    const start=performance.now();
    for(let j=0;j<100;j++)for(const [id,obj] of rows){
      const {state,detail}=classify(id,obj,now);
      sum+=state.length+detail.length;
    }
    const elapsed=performance.now()-start;
    if(i>=0)console.log(elapsed+','+sum);
  }
}
