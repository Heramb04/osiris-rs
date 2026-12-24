"""Record provider transformations with the installed routes first. No network."""
import datetime, hashlib, json, math, os, statistics, subprocess, sys
from pathlib import Path
root=Path(__file__).resolve().parents[1]
engine,folder=sys.argv[1:]
folder=Path(folder)
assert engine in ('original','rust','audit')
node=os.getenv('NODE','node')
now=1800000000000
rows=[]
def ok(value):return {'status':200,'body':value}
def case(route,**sources):rows.append(dict(route=route,now=now,sources=sources))
case('health')
for route in ['earthquakes','radar','rain']:
    case(route)
    case(route,main={'status':503,'body':{}})
    case(route,main=ok({}))
case('earthquakes',main=ok({'features':[{'id':'event-1','geometry':{'coordinates':[1,2,3]},
    'properties':{'mag':2.7,'place':'Test','time':now,'url':'https://example.org','tsunami':0,'type':'earthquake','felt':None,'alert':None}},
    {'id':'event-2','properties':{'mag':5}},{'id':'event-3','geometry':{'coordinates':[5,8]}}]}))
case('earthquakes',main=ok({'features':'invalid'}))
case('radar',main=ok({'data':[{'location':'country/ZZ'}, {'location':'country/IN','score':0},
    {'location':'country/GB','score':13,'severity':'major','start':100,'duration':50,'datasource':'one_two_three'},
    {'location':'country/US','score':3,'start':800},{}]}))
case('space-weather')
for value in ['bad',0,2.8,'3','4.0',5,6,'7.5',8,9]:
    case('space-weather',kp=ok([{'Kp':9},{'kp_index':value,'time_tag':'sample'}]),
         alerts=ok([{'message':'Test'},{'product_id':'id','issue_datetime':'today','message':'a'*250}]),
         flares=ok([{}, {'max_class':'M','begin_time':'yesterday','max_time':'now'}]))
case('space-weather',kp=ok([{'Kp':'6.25'}]),alerts=ok([{'message':'x'}]*14),flares=ok([{'max_class':'C'}]*9))
case('rain',main=ok({'host':'http://example.org','radar':{'past':[{'path':'/v2/radar/a','time':12}]}}))
def radar(t):
    return ok({'host':'https://example.org','radar':{'past':[{'path':'/v2/radar/Ab12','time':t},
        {'path':'/v2/radar/100','time':'bad'},{'path':'/v2/radar/../private','time':9},{'path':'/v2/radar/a','time':t+1}]}})
case('rain',main=radar(10))
now+=120000
case('rain',main=radar(20))
now+=1
case('rain')
now+=1
case('rain',main=radar(30))
data=json.dumps(rows,separators=(',',':')).encode()
def digest(data):return hashlib.sha256(data).hexdigest()
def run(which,action):
    command=[node,'--max-old-space-size=96','--no-warnings',root/'bench/native-reference.mjs'] if which=='original' else [root/'target/release/examples/native']
    return subprocess.check_output([*command,action],input=data,timeout=40).splitlines()
def save(name,value):
    with (folder/name).open('x') as f:
        json.dump(value,f,indent=2)
        f.write('\n')
expected=list(map(json.loads,run('original','audit')))
inputs={str(p.relative_to(root)):digest(p.read_bytes()) for p in sorted([
    Path(__file__).resolve(),root/'bench/native-reference.mjs',*(root/'bench/reference/service').glob('*.ts')])}
inputs['fixture']=digest(data)
if engine=='original':save('expected.json',expected)
else:
    base=json.loads((folder/'original.json').read_text())
    assert base['inputs']==inputs and expected==json.loads((folder/'expected.json').read_text())
    full=list(map(json.loads,run('rust','audit')))
    assert len(full)==len(expected)
    for i,(a,b) in enumerate(zip(expected,full)):
        if a!=b:raise ValueError((i,rows[i]['route'],a,b))
    print('Matched',len(expected),'responses across',len({r['route'] for r in rows}),'routes')
    if engine=='audit':sys.exit(0)
record={'inputs':inputs,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'runs_ms':[]}
if engine=='rust':
    assert record['node']==base['node']
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
    record['implementation']={p:digest((root/p).read_bytes()) for p in ('src/providers.rs','examples/native.rs')}
for trial in range(5):
    values=[]
    for line in run(engine,'measure'):
        duration,size=line.split()
        assert record.setdefault('bytes',int(size))==int(size)>0
        values.append(float(duration))
    assert len(values)==15 and all(math.isfinite(t) and t>0 for t in values)
    record['runs_ms'].append(values)
pooled=sorted(sum(record['runs_ms'],[]))
print(engine,len(rows),'cases',statistics.median(pooled),pooled[71])
save(engine+'.json',record)
