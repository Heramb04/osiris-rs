"""Record original first, then require complete JSON parity before timing Rust."""
from pathlib import Path
import csv,datetime,hashlib,json,math,os,platform,statistics,subprocess,sys
ROOT=Path(__file__).resolve().parents[1]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    engine,folder=sys.argv[1:3]
    folder=Path(folder)
    if engine not in ('original','rust','audit'):raise ValueError('Unknown engine')
    node=os.environ.get('NODE','node')
    def run(which,mode):
        return subprocess.check_output([node,'--no-warnings',ROOT/'bench/route.mjs',which,mode],text=True,timeout=40)
    if engine=='original':
        reference=json.loads(run('original','audit'))
        with (folder/'responses.json').open('x') as file:json.dump(reference,file,indent=2,ensure_ascii=False);file.write('\n')
    else:
        reference=json.loads((folder/'responses.json').read_text())
        for target in ('original','rust'):
            observed=json.loads(run(target,'audit'))
            if reference!=observed:
                print('different reports:',[k for k,v in reference['out'].items() if v!=observed['out'].get(k)])
                raise ValueError('HTTP behavior changed on '+target)
    print('Reports',len(reference['out']),'probes',reference['calls'],'peak',reference['peak'])
    if engine=='audit':return
    sources=['bench/route.py','bench/route.mjs','bench/reference/health-route.ts','bench/reference/health-store.ts','bench/reference/feed-health.ts']
    common={'node':subprocess.check_output([node,'-v'],text=True).strip(),'platform':platform.system()+' '+platform.machine(),
            'sha256':{p:digest(ROOT/p) for p in sources},'contract':digest(folder/'responses.json')}
    if engine=='rust':
        orig=json.loads((folder/'original.json').read_text())
        if any(orig[k]!=v for k,v in common.items()):raise ValueError('Mismatched baseline')
        common.update(rustc=subprocess.check_output(['rustc','-V'],text=True).strip(),
                      implementation={p:digest(ROOT/p) for p in ['src/service.rs','src/bin/osiris-health.rs','src/health.rs','compat/health.mjs']})
    common['start_utc']=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
    rows=[]
    for trial in range(1,6):
        values=list(csv.reader(run(engine,'measure').splitlines()))
        if len(values)!=72:raise ValueError('Incomplete trial')
        rows.extend([[trial,*row] for row in values])
    for key,size in [('cache',300),('refresh',60)]:
        vals=sorted(float(row[3]) for row in rows if row[1]==key)
        if len(vals)!=size or not all(math.isfinite(v) and v>0 for v in vals):raise ValueError('Invalid time')
        print(key,'median',statistics.median(vals),'p95',vals[math.ceil(.95*len(vals))-1])
    with (folder/(engine+'.csv')).open('x',newline='') as f:
        w=csv.writer(f,lineterminator='\n');w.writerow(['trial','operation','iteration','ms']);w.writerows(rows)
    with (folder/(engine+'.json')).open('x') as f:json.dump(common,f,indent=2);f.write('\n')
if __name__=='__main__':main()
