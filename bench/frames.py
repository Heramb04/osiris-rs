"""Original still selection and image signatures. No images leave the test."""
from pathlib import Path
import json,os,statistics,subprocess,sys,time
root=Path(__file__).resolve().parents[1]
folder=root/'bench/results/019'
inputs=[{'bytes':x} for x in [[],[255,216],[255,216,255],[137,80,78,71,1,1,1,1],
    list(b'RIFF1234WEBP'),list(b'GIF89a'),list(b'<html>'),list(b'not an image')]]
for kind in ('jpg','mp4','mjpeg','hls','iframe',''):
    for url in ('','https://example.org/view.jpg','/api/cctv/proxy?url=https%3A%2F%2Fexample.org%2Fx',
                '/api/cctv/estonia?id=12','/api/cctv/chile?id=1','/api/cctv/singapore?id=A',
                '/api/cctv/japan-roads?id=a','/api/cctv/stream?src=wv','unavailable'):
        inputs.append(dict(stream_type=kind,feed_url=url))
mode=sys.argv[1]
assert mode in ('original','rust','audit')
cmd=[os.getenv('NODE','node'),'--no-warnings',root/'bench/frame-reference.mjs'] if mode=='original' else [root/'target/release/examples/frames']
samples=[]
for _ in range(1 if mode=='audit' else 12):
    start=time.perf_counter()
    result=list(map(json.loads,subprocess.check_output(cmd,input=json.dumps(inputs).encode(),timeout=15).splitlines()))
    samples.append(round(1000*(time.perf_counter()-start),3))
    assert len(result)==len(inputs)
    if mode!='original':assert result==json.loads((folder/'expected.json').read_text())
if mode=='original':(folder/'expected.json').write_text(json.dumps(result,indent=2)+'\n')
if mode!='audit':(folder/(mode+'.json')).write_text(json.dumps(dict(samples_ms=samples,median_ms=statistics.median(samples)),indent=2)+'\n')
print(mode,len(inputs),'responses',statistics.median(samples))
