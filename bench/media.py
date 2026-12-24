"""Replay the original camera preview decisions. No network or video decoding."""
import sys, subprocess, hashlib, statistics, datetime, os, json, pathlib
root=pathlib.Path('bench/results/013')
engine=sys.argv[1]
assert engine in ['original','rust','audit']
node=os.getenv('NODE','node')
values=[None,'','  ','  https://public.invalid/test  ']
data=json.dumps([dict(stream_type=k,stream_url=s,feed_url=f) for k in
                 [None,'jpg','HLS','mjpeg','mp4','iframe','invalid',' hls ',''] for f in values for s in values]).encode()
def run(name,action):
    cmd=[node,'--no-warnings','bench/media-reference.mjs'] if name=='original' else ['target/release/examples/media']
    return subprocess.check_output(cmd+[action],input=data,timeout=30)
def store(name,x):
    with (root/(name+'.json')).open('x') as out:json.dump(x,out,indent=2);out.write('\n')
def hashes(files):return {p:hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest() for p in files}
inputs=hashes(['bench/media.py','bench/media-reference.mjs','bench/reference/map/camera-preview.ts'])
original=json.loads(run('original','audit'))
if engine=='original':store('expected',original)
else:
    assert json.loads((root/'original.json').read_bytes())['inputs']==inputs
    assert original==json.loads((root/'expected.json').read_bytes())==json.loads(run('rust','audit'))
    print('Matched',len(original),'media decisions')
    if engine=='audit':sys.exit()
record={'inputs':inputs,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'runs_ms':[]}
if engine=='rust':
    record['implementation']=hashes(['src/media.rs','examples/media.rs'])
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
for _ in range(4):
    values=[]
    for line in run(engine,'measure').splitlines():
        t,n=line.split()
        assert float(t)>0 and int(n)>0
        values.append(float(t))
    assert len(values)==20
    record['runs_ms'].append(values)
times=sorted(sum(record['runs_ms'],[]))
print(engine,'median',statistics.median(times),'p95',times[75])
store(engine,record)
