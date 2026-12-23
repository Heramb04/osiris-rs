"""Reference first. Compare the web interface before accepting timing measurements."""
from pathlib import Path
import datetime, hashlib, json, math, os, statistics, subprocess, sys
root = Path(__file__).resolve().parents[1]
engine, folder = sys.argv[1:]
folder = Path(folder)
assert engine in ('original','wasm','audit')
node = os.environ.get('NODE','node')
def run(name,action):
    return subprocess.check_output([node,'--no-warnings',root/'bench/map.mjs',name,action],timeout=45,text=True)
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def write(name,value):
    with (folder/name).open('x') as f:
        json.dump(value,f,indent=2)
        f.write('\n')
expected=json.loads(run('original','audit'))
inputs={str(p.relative_to(root)):sha(p) for p in sorted([Path(__file__).resolve(),root/'bench/map.mjs',
    *(root/'bench/reference/map').glob('*.ts')])}
if engine=='original':
    write('expected.json',expected)
else:
    base=json.loads((folder/'original.json').read_text())
    assert base['inputs']==inputs
    assert expected==json.loads((folder/'expected.json').read_text())
    actual=json.loads(run('wasm','audit'))
    for key in expected:
        if expected[key]!=actual[key]:
            if key=='moves':
                for i,(a,b) in enumerate(zip(expected[key],actual[key])):
                    if a!=b:raise ValueError((i,a,b))
            raise ValueError((key,expected[key],actual[key]))
    print('Matched',len(actual['moves']),'control traces and',
          *(actual[k][0] for k in ('geometry','media','selection')),'geometry, media and selection cases')
    if engine=='audit':sys.exit(0)
record={'inputs':inputs,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'runs_ms':[]}
if engine=='wasm':
    assert record['node']==base['node']
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
    record['candidate']={p:sha(root/p) for p in ['src/map.rs','web/bindings.rs','web/map.mjs','web/build.sh','target/osiris-map.wasm']}
    record['bytes']=(root/'target/osiris-map.wasm').stat().st_size
for trial in range(5):
    times=[]
    for line in run(engine,'measure').splitlines():
        elapsed,total=line.split()
        assert record.setdefault('signature',int(total))==int(total)>0
        assert math.isfinite(float(elapsed)) and float(elapsed)>0
        times.append(float(elapsed))
    assert len(times)==15
    record['runs_ms'].append(times)
if engine=='wasm':assert record['signature']==base['signature']
times=sorted(sum(record['runs_ms'],[]))
print(engine,statistics.median(times),times[math.ceil(.95*len(times))-1])
write(engine+'.json',record)
