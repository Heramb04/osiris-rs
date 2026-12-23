export type State = 'ok' | 'partial' | 'down' | 'stale' | 'off' | 'waiting';
export type Check = { name: string; state: State; detail: string; at: number; good?: number };
export type Report = { checks: Check[]; hosts: Check[]; running: boolean; next: number; manualAt: number; network: boolean; at: number };
export const problem = (c: Check) => ['partial','down','stale'].includes(c.state);
export function connectionIssue(hosts:Iterable<Check>, since:number) {
  const affected = new Set<string>();
  for(const row of hosts) {
    if(row.state==='down' && row.at>=since && ['Temporary DNS lookup failure','Network unreachable'].includes(row.detail)) affected.add(row.name);
  }
  return affected.size>=3;
}
export const feeds = {
  intel: 'Entity service', news: 'News', weather: 'Weather alerts', earthquakes: 'Earthquakes',
  flights: 'Aircraft', satellites: 'Satellites', fires: 'Wildfires', 'space-weather': 'Space weather',
  markets: 'Market quotes', 'gdelt-events': 'Global events', rain: 'Rain radar', 'air-quality': 'Air quality',
  maritime: 'Ship positions', cctv: 'Camera catalogue', radar: 'Internet outages', conflicts: 'Conflict headlines',
  'cloudflare-radar': 'Cloudflare Radar',
} as const;
export type Feed = keyof typeof feeds;
export function classify(id: Feed, raw: unknown, now = Date.now()): Pick<Check,'state'|'detail'> {
  const down = (detail: string) => ({ state: 'down' as const, detail });
  const ok = (detail: string) => ({ state: 'ok' as const, detail });
  const partial = (detail: string) => ({ state: 'partial' as const, detail });
  if (!raw || typeof raw !== 'object') return down('Invalid reply');
  const d = raw as Record<string,unknown>;
  if (d.error) return down('The source reported an error');
  const age = now - Date.parse(String(d.timestamp));
  if (d.stale || /stale/i.test(String(d.source)) || (id !== 'cctv' && age > 3600000))
    return { state:'stale', detail: 'Showing an older response' };
  if (id === 'intel') return d.status === 'ok' && Number(d.sanctions_entries)>0 ? ok(Number(d.sanctions_entries).toLocaleString('en-US')+' indexed entries') : partial('Index unavailable or refresh failed');
  if (id === 'space-weather') return d.kp_available && typeof d.kp_index==='number' ? ok('Kp '+d.kp_index) : partial('Missing NOAA Kp reading');
  if (id === 'cctv') {
    if (!Number(d.total) || !Array.isArray(d.regions) || !Array.isArray(d.pendingRegions)) return down('No camera catalogue');
    const n = d.pendingRegions.length;
    const detail = Number(d.total).toLocaleString('en-US')+' entries · '+(d.regions.length-n)+'/'+d.regions.length+' regions';
    return n ? partial(detail+' · Missing: '+d.pendingRegions.join(', ')) : ok(detail);
  }
  if (id === 'cloudflare-radar') return d.configured ? ok('Credentials configured only') : {state:'off', detail:'Needs a Radar API token'};
  const field = ({news:'news', weather:'events', earthquakes:'earthquakes', satellites:'satellites', fires:'fires',
    'gdelt-events':'events', rain:'frames', 'air-quality':'stations', maritime:'ships', radar:'outages', conflicts:'zones'} as Record<string,string>)[id];
  const list = d[field];
  const count = id==='markets' ? d.count : id==='flights' ? d.total : Array.isArray(list) ? list.length : undefined;
  if(typeof count !== 'number' || !Number.isFinite(count) || count<0) return down('Unexpected response format');
  if (id==='fires' && (!count || d.source==='Unknown' || d.source==='NASA-EONET')) return partial('FIRMS unavailable · no verified wildfire data');
  if (id==='radar' && /offline/i.test(String(d.source))) return down('IODA offline');
  if (!count && !['weather','earthquakes','radar','fires'].includes(id)) return partial('No records returned');
  if (id==='conflicts' && !d.totalHeadlines) return partial('Reference zones only · no headlines');
  if (id==='flights' && count<100) return partial(count+' aircraft · limited coverage');
  if (d.degraded) return partial('Some providers did not respond');
  return ok(count.toLocaleString('en-US')+' records'+(id==='air-quality'?' · Sensor.Community':''));
}
