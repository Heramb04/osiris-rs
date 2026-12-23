// Wrapper around the two frozen reference modules. See bench/README.md.
import {readFileSync} from 'node:fs';
import {performance} from 'node:perf_hooks';
import {cameraFormat, countFormats, filterCameras, FORMATS, LIVE_FORMATS} from './reference/camera-formats.ts';
import {haversine} from './reference/geo.ts';

const [path, mode, warm, samples] = process.argv.slice(2);
const rows = readFileSync(path, 'utf8').trimEnd().split('\n').map((line, id) => {
  const [kind, flags, lng, lat] = line.split('\t');
  return { id, stream_type: kind || undefined, feed_url: flags.includes('f') || undefined,
    stream_url: flags.includes('s') || undefined, external_url: flags.includes('e') || undefined,
    point: [Number(lng), Number(lat)] };
});
const origin = [139.6917,35.6895];
const live = () => filterCameras(rows, LIVE_FORMATS);
if (mode === 'audit') {
  const ids = new Set(live().map(r => r.id));
  for (const r of rows) console.log([r.id, cameraFormat(r), Number(ids.has(r.id)), haversine(origin,r.point)].join('\t'));
} else {
  function run() {
    const start = performance.now();
    const counts = countFormats(rows);
    const afterCount = performance.now();
    const selected = live();
    const afterFilter = performance.now();
    let km = 0;
    for (const r of rows) km += haversine(origin,r.point);
    const afterDistance = performance.now();
    // Touch every selected ID outside the timed region. Both wrappers emit the same signature.
    let sum = 0;
    for (const r of selected) sum += r.id;
    return [afterCount-start,afterFilter-afterCount,afterDistance-afterFilter,afterDistance-start,
      ...FORMATS.map(k=>counts[k]),selected.length,sum,Math.round(km)];
  }
  for(let i=0;i<Number(warm);i++) run();
  for(let i=0;i<Number(samples);i++) console.log(run().join(','));
}
