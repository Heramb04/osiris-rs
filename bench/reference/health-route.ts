import { connectionIssue, classify, feeds, problem, type Feed, type Report } from '@/lib/feed-health';
import { monitor, record } from '@/lib/health-store';
export const dynamic = 'force-dynamic';
const interval = 300_000;
// Fixed loopback destinations only. Never derive probe targets from a Host header or URL.
const base = 'http://127.0.0.1:3000/api/';
async function probe(id:Feed) {
  const name=feeds[id];
  if(id==='maritime' && !process.env.AIS_API_KEY) return record(monitor.checks,name,'off','Needs an AIS key · ports remain available');
  const url=id==='intel'?'http://127.0.0.1:4000/health':base+id+(id==='cctv'?'?summary=1':id==='cloudflare-radar'?'?probe=1':'');
  try {
    const res=await fetch(url,{cache:'no-store',redirect:'error',signal:AbortSignal.timeout(id==='air-quality'?85000:id==='satellites'?65000:30000)});
    if(!res.ok) { await res.body?.cancel(); return record(monitor.checks,name,'down','HTTP '+res.status); }
    const data=await res.json();
    const result=classify(id,data);
    record(monitor.checks,name,result.state,result.detail);
  } catch(error) {
    record(monitor.checks,name,'down',error instanceof SyntaxError?'Invalid JSON':error instanceof Error && error.name==='TimeoutError'?'Request timed out':'Connection failed');
  }
}
async function run() {
  monitor.running=true;
  monitor.last=Date.now();
  monitor.next=monitor.last+interval;
  try {
    const queue=Object.keys(feeds) as Feed[];
    await Promise.all(Array.from({length:3},async()=>{while(queue.length) await probe(queue.shift()!);}));
  } finally {
    // A sweep can race Wi-Fi on resume. Retry quickly, then back off while offline.
    monitor.retry = connectionIssue(monitor.hosts.values(),monitor.last) ? Math.min(60000,monitor.retry*2 || 15000) : 0;
    if(monitor.retry) monitor.next=Date.now()+monitor.retry;
    monitor.running=false;
  }
}
export function GET(request:Request) {
  const now=Date.now();
  if(!monitor.running && (now>=monitor.next || (new URL(request.url).searchParams.get('refresh')==='1' && now-monitor.last>=60000))) void run();
  const checks=Object.values(feeds).map(name=>{
    const row=monitor.checks.get(name);
    if(!row) return {name,state:'waiting' as const,detail:'Checking…',at:0};
    if(row.state==='ok' && now-row.at>interval+120000) return {...row,state:'stale' as const,detail:'Check overdue'};
    return row;
  });
  const hosts=[...monitor.hosts.values()].filter(x=>problem(x) && now-x.at<600000).reverse();
  const report:Report={checks,hosts,running:monitor.running,next:monitor.next,manualAt:monitor.last+60000,network:monitor.retry>0,at:now};
  return Response.json(report,{headers:{'Cache-Control':'no-store'}});
}
