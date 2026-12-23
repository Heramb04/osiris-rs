"""Compare every synthetic watch frame before timing the tracking kernel."""
import datetime, hashlib, json, math, os, statistics, subprocess, sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
node = os.getenv('NODE', 'node')
engine, directory = sys.argv[1:]
directory = Path(directory)
assert engine in ('original', 'rust', 'audit')

def generate():
    # 12 independent watches. Duplicate media timestamps are filtered in the store.
    for scene in range(12):
        for i in range(121):
            at = i * (1000 if scene == 10 else 250)
            row = [at]
            if scene == 11 and i % 20 in range(6, 16):
                yield row
                continue
            for lane in range(1 + scene):
                if (i + lane * 7) % 31 < 2:
                    continue
                x = (i * (19 + lane) + lane * 117) % 1100
                if lane % 2:
                    x = 1100 - x
                label = [2, 7, 5, 3, 0, 2][lane % 6]
                if i % 17 == 3 and label == 2:
                    label = 7
                row.extend([label, 65 + (i * 3 + lane) % 35, x, 32 + lane * 43, 56, 28])
            if i % 31 < 14:
                row.extend([2, 88, 800 + i % 2, 640, 60, 30])
            if i % 7 == 0:
                row.extend([8, 99, 3, 4, 24, 15])
            if i % 17 == 0:
                row.extend([0, 69, 100, 700, 16, 30])
            yield row

data = ''.join(' '.join(map(str, row))+'\n' for row in generate()).encode()
def sha(b):
    return hashlib.sha256(b).hexdigest()
def run(which, action):
    cmd = [node, '--no-warnings', root/'bench/video-reference.mjs'] if which=='original' else [root/'target/release/examples/video']
    return subprocess.check_output([*cmd, action], input=data, timeout=30)
def record(name, obj):
    with (directory/name).open('x') as f:
        json.dump(obj, f, indent=2)
        f.write('\n')

reference = run('original','audit')
expected = json.loads(run('original','playback'))
inputs = dict(frames=len(data.splitlines()), fixture=sha(data), replies=sha(reference),
              sources={str(p.relative_to(root)):sha(p.read_bytes()) for p in sorted([
                  root/'bench/video-reference.mjs', Path(__file__).resolve(), *(root/'bench/reference/vision').glob('*.ts')])})
assert inputs['frames']==len(reference.splitlines())==1452
if engine=='original':
    record('playback.json',expected)
else:
    base=json.loads((directory/'original.json').read_text())
    assert base['inputs']==inputs
    assert expected==json.loads((directory/'playback.json').read_text())
    candidate=run('rust','audit')
    if candidate!=reference:
        for i,(a,b) in enumerate(zip(reference.splitlines(),candidate.splitlines())):
            if a!=b: raise ValueError((i,a,b))
        raise ValueError('Output length or delimiter mismatch')
    assert json.loads(run('rust','playback'))==expected
    print('Matched all 1452 tracking rows and 5 playback traces')
    if engine=='audit': sys.exit(0)
result=dict(inputs=inputs,utc=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
            node=subprocess.check_output([node,'-v'],text=True).strip(),trials_ms=[])
if engine=='rust':
    assert result['node']==base['node']
    result['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
    result['implementation']={p:sha((root/p).read_bytes()) for p in ('src/video.rs','examples/video.rs')}
for trial in range(5):
    rows=[line.split() for line in run(engine,'measure').splitlines()]
    assert len(rows)==12
    times=[]
    for duration,signature in rows:
        assert math.isfinite(float(duration)) and float(duration)>0
        assert result.setdefault('signature',int(signature))==int(signature)
        times.append(float(duration))
    result['trials_ms'].append(times)
if engine=='rust': assert result['signature']==base['signature']
times=sorted(sum(result['trials_ms'],[]))
print(engine,'median',statistics.median(times),'p95',times[math.ceil(.95*len(times))-1])
record(engine+'.json',result)
