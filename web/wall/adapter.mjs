// Numeric decisions only. JavaScript keeps camera objects, IDs, media and sparse keys.
export function createWall(bytes,original,warn=console.warn){
  let w;
  try{
    const module=new WebAssembly.Module(bytes);
    if(WebAssembly.Module.imports(module).length)throw Error('Unexpected imports');
    w=new WebAssembly.Instance(module).exports;
    if(!['version','capacity','admit','grid','add','reset','total'].every(k=>typeof w[k]==='function')
      ||w.version()!==1||w.capacity()!==original.WALL_MAX)throw Error('Version mismatch');
  }catch{
    warn('Camera wall module unavailable. Keeping the original camera wall.');
    return original;
  }
  function addToWall(wall,cameras,makeRoom=false){
    if(wall.length>8)return original.addToWall(wall,cameras,makeRoom);
    const seen=new Set(),open=[],fresh=[];
    let wanted=0;
    for(const c of cameras){
      if(seen.has(c.id))continue;
      seen.add(c.id);
      let present=false;
      for(let i=0;i<wall.length;i++){
        if(c.id===wall[i].id){wanted|=1<<i;present=true}
      }
      if(present)open.push(c);else fresh.push(c);
    }
    const mask=w.admit(wall.length,wanted,fresh.length,Boolean(makeRoom));
    const count=mask>>>8,added=fresh.slice(0,count),next=[];
    for(let i=0;i<wall.length;i++)if(mask&(1<<i))next.push(wall[i]);
    for(const c of added)next.push(c);
    return {wall:next,added,open,refused:fresh.slice(count)};
  }
  function wallColumns(n){return n>=0&&n<=8?w.grid(n)&15:original.wallColumns(n)}
  function spotlightGrid(n){
    if(n<0||n>8)return original.spotlightGrid(n);
    const grid=w.grid(n);
    return {columns:'minmax(0,3fr) repeat('+((grid>>>4)&15)+',minmax(0,1fr))',
      rows:'repeat('+(grid>>>8)+',minmax(0,1fr))'};
  }
  let busy=false;
  const valid=n=>Number.isSafeInteger(n)&&n>=0&&n<=Number.MAX_SAFE_INTEGER/8;
  function wallTotals(looks){
    if(busy||looks.length>8)return original.wallTotals(looks);
    busy=true;
    try{
      w.reset();
      const kinds={},colours={};
      for(let i=0;i<looks.length;i++){
        const look=looks[i],a=look?.analysis,working=look?.status==='working';
        if(!a){w.add(i,working,false,0,0,false,0,0,0,0);continue}
        const counts=a.counts;
        let vehicles=0;
        for(const k in counts)if(Object.hasOwn(counts,k)){
          const n=counts[k];
          if(!valid(n))return original.wallTotals(looks);
          kinds[k]=(kinds[k]??0)+n;
          if(k==='car'||k==='truck'||k==='motorcycle'||k==='bus')vehicles+=n;
        }
        for(const k in a.colours)if(Object.hasOwn(a.colours,k))
          colours[k]=(colours[k]??0)+a.colours[k];
        const t=look.watch?.count?.tally;
        if(!valid(vehicles)||(t&&(!valid(t.vehicles)||!valid(t.people)||!valid(t.moving)||!valid(t.standing))))
          return original.wallTotals(looks);
        w.add(i,working,true,vehicles,counts.person??0,!!t,t?.vehicles??0,t?.people??0,t?.moving??0,t?.standing??0);
      }
      const get=w.total,streams=get(4),index=get(9);
      const counted=streams?{vehicles:get(5),people:get(6),moving:get(7),standing:get(8),streams}:null;
      const busiest=index<0?null:{index,vehicles:get(10)};
      return {analysed:get(0),cameras:looks.length,working:get(1),vehicles:get(2),people:get(3),kinds,colours,counted,busiest};
    }catch(e){
      if(!(e instanceof WebAssembly.RuntimeError))throw e;
      warn('Camera wall calculation failed. Using the original totals.');
      return original.wallTotals(looks);
    }finally{busy=false}
  }
  return {WALL_MAX:original.WALL_MAX,addToWall,wallColumns,spotlightGrid,wallTotals};
}
