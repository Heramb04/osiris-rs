import type { Check } from './feed-health';
type Store = { checks: Map<string,Check>; hosts: Map<string,Check>; running:boolean; retry:number; next:number; last:number };
const root = globalThis as typeof globalThis & { __osirisHealth?:Store };
export const monitor:Store = root.__osirisHealth ??= { checks:new Map(), hosts:new Map(), running:false, retry:0, next:0, last:0 };
export function record(map: Map<string,Check>, name:string, state:Check['state'], detail:string) {
  const at = Date.now();
  const good = state==='ok'? at : map.get(name)?.good;
  map.delete(name);
  map.set(name,{name,state,detail,at,good});
  if(map.size>500) map.delete(map.keys().next().value!);
}
