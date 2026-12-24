from pathlib import Path
import subprocess,os,statistics,json,hashlib,sys,datetime
engine=sys.argv[1]
assert engine in ['original','rust','audit']
folder=Path('bench/results/012')
node=os.getenv('NODE','node')
queries=[['search',q,8] for q in ['Tokyo','LyON','Par','São Paul','new york','MÜNCHEN','Delhi','sao','Lisbon','Berlin','canada','Cape','San José','Wroclaw','doha','Bengaluru','new zealand','x','Mexico','Kolkata','Côte','O’Fallon','the','Tirana','Delhi','buda','Tōkyō','Taipei','de janeiro']]
queries += [['near',lat,lng,50] for lat,lng in [(35.69,139.69),(45.73,4.89),(38.79,-77.15),(48.85,2.35),(0,0),(-17.8,179.99),(40.71,-74),(51.5,-.13),(-35,-15),(90,90),(-17.7,-179.9)]]
queries += [['name',q,cc] for q,cc in [('Springfield',['us']),('London',[]),('Paris',['GB','ca']),('Berlin',['DE']),('Lisbon',[]),('Santa Cruz',['Bo']),('Tokyo',[])]]
data=json.dumps(queries,ensure_ascii=False).encode()
def run(kind,mode):
    cmd=[node,'--no-warnings','--max-old-space-size=150','bench/places-reference.mjs'] if kind=='original' else ['target/release/examples/places']
    return subprocess.check_output(cmd+[mode],input=data,timeout=60)
def write(name,value):
    with (folder/name).open('x') as f:json.dump(value,f,indent=2,ensure_ascii=False);f.write('\n')
files=['assets/places.json','bench/reference/places.ts','bench/places.py','bench/places-reference.mjs']
def hashes(files):return {p:hashlib.sha256(Path(p).read_bytes()).hexdigest() for p in files}
ref=json.loads(run('original','audit'))
if engine=='original':write('expected.json',ref)
else:
    assert hashes(files)==json.loads((folder/'original.json').read_bytes())['inputs']
    assert ref==json.loads((folder/'expected.json').read_bytes())
    got=json.loads(run('rust','audit'))
    for i,(a,b) in enumerate(zip(ref,got,strict=True)):
        if a!=b:raise ValueError((queries[i],str(a)[:300],str(b)[:300]))
    print('Matched all',len(got),'place and coordinate queries')
    if engine=='audit':sys.exit()
record={'inputs':hashes(files),'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'build_ms':[],'runs_ms':[]}
if engine=='rust':
    record['implementation']=hashes(['src/places.rs','examples/places.rs'])
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
for _ in range(3):
    setup,*lines=run(engine,'measure').splitlines()
    record['build_ms'].append(float(setup))
    values=[]
    for line in lines:
        i,t,n=line.split()
        if int(i)>=0: values.append(float(t))
        assert int(n)>0
    assert len(values)==8
    record['runs_ms'].append(values)
times=sorted(sum(record['runs_ms'],[]))
print(engine,'setup',statistics.median(record['build_ms']),'batch',statistics.median(times),'p95',times[22])
write(engine+'.json',record)
