"""Compare browser wall operations against the frozen reference before timing."""
import datetime, hashlib, json, math, os, statistics, subprocess, sys
from pathlib import Path
root = Path(__file__).resolve().parents[1]
engine, folder = sys.argv[1:]
folder = Path(folder)
assert engine in ('original','wasm','audit')
node = os.environ.get('NODE','node')
def run(name, action):
    return subprocess.check_output([node,'--no-warnings',root/'bench/wall.mjs',name,action],text=True,timeout=30)
def hashes(paths):
    return {p:hashlib.sha256((root/p).read_bytes()).hexdigest() for p in paths}
def save(name, record):
    with (folder/name).open('x') as f:
        json.dump(record,f,indent=2,ensure_ascii=False)
        f.write('\n')
inputs=hashes(['bench/wall.mjs','bench/wall.py','bench/reference/wall/camera-wall.ts',
               'bench/reference/wall/vision/detect.ts'])
expected=json.loads(run('original','audit'))
if engine=='original':
    save('expected.json',expected)
else:
    base=json.loads((folder/'original.json').read_text())
    assert base['inputs']==inputs
    assert expected==json.loads((folder/'expected.json').read_text())
    actual=json.loads(run('wasm','audit'))
    assert actual==expected, [k for k in expected if actual.get(k)!=expected[k]]
    print('Matched 2304 wall decisions, 1152 totals and 9 grids')
    if engine=='audit':sys.exit(0)
record={'inputs':inputs,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'decision_ms':[],'total_ms':[]}
if engine=='wasm':
    assert record['node']==base['node']
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
    record['candidate']=hashes(['src/wall.rs','web/wall/bindings.rs','web/wall/adapter.mjs',
                                'web/wall/build.sh','target/osiris-wall.wasm'])
    record['bytes']=(root/'target/osiris-wall.wasm').stat().st_size
for trial in range(5):
    a,b=[],[]
    for line in run(engine,'measure').splitlines():
        first,second,*signature=line.split()
        assert len(signature)==2 and record.setdefault('signature',signature)==signature
        a.append(float(first))
        b.append(float(second))
    assert len(a)==len(b)==20
    assert all(math.isfinite(v) and v>0 for v in a+b)
    record['decision_ms'].append(a)
    record['total_ms'].append(b)
if engine=='wasm':assert base['signature']==record['signature']
for key in ['decision_ms','total_ms']:
    values=sorted(sum(record[key],[]))
    print(engine,key,statistics.median(values),values[94])
save(engine+'.json',record)
