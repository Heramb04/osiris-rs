"""Compare fixed publisher decisions. Never contact a camera or submit a URL."""
from pathlib import Path
import json,os,subprocess,sys,statistics,time

root=Path(__file__).resolve().parents[1]
folder=root/'bench/results/018'
cases=[]
def add(kind,params,body='',status=200):
    cases.append(dict(kind=kind,query=params,body=body if isinstance(body,str) else json.dumps(body),status=status))

ms='https://streaming1.mdottraffic.com/thumbnail?application=map&amp;streamname=abc.stream'
wv='https://vtc2.roadsummary.com/rtplive/CAM007/playlist.m3u8'
kr='https://topiscctv1.eseoul.go.kr/CAM/name/playlist.m3u8'
for extra in [{},{'still':'1'}]:
    for site,cam in [('2','abc'),('3','other'),('','abc'),('2',''),('000000','a')]:
        add('stream',dict(src='ms',site=site,cam=cam,**extra),ms)
    for cam in ['CAM007','CAM001','']:
        add('stream',dict(src='wv',cam=cam,**extra),wv)
    for url in [kr,'https://strm2.spatic.go.kr:443/live/playlist.m3u8','https://example.org/playlist.m3u8','']:
        add('stream',dict(src='seoul',cam='17',**extra),{'rows':[{'cctvId':17,'hlsUrl':url}]})
add('stream',{'src':'seoul','cam':'abc'})
add('stream',{'src':'wv','cam':'CAM007'},wv,503)
add('stream',{'src':'missing','cam':'abc'})
for district,id in [('DAL','south 10'),('HOU','12'),('DAL',''),('DAL','x'*257),('INVALID','2')]:
    for body in [{'snippet':'/9j/2Q=='},{'snippet':'AAEC'},{}]:
        add('texas',dict(district=district,id=id),body)
add('texas',dict(district='DAL',id='2'),'unavailable',503)
for id in ['2','','1234567','invalid']:
    for image in ['/9j/2Q==','AAEC','']:
        add('budapest',dict(id=id),{'success':True,'data':{'image':image}})
mode=sys.argv[1]
assert mode in ('original','rust','audit')
command=[os.getenv('NODE','node'),'--no-warnings',root/'bench/sources-reference.mjs'] if mode=='original' else [root/'target/release/examples/sources']
samples=[]
data=json.dumps(cases).encode()
for _ in range(1 if mode=='audit' else 12):
    start=time.perf_counter()
    results=list(map(json.loads,subprocess.check_output(command,input=data,timeout=10).splitlines()))
    samples.append(round((time.perf_counter()-start)*1000,3))
    assert len(results)==len(cases)
    if mode!='original':
        expected=json.loads((folder/'expected.json').read_text())
        for i,(a,b) in enumerate(zip(results,expected)):
            assert a==b,(i,a,b)
if mode=='original':
    (folder/'expected.json').write_text(json.dumps(results,indent=2)+'\n')
if mode!='audit':
    (folder/(mode+'.json')).write_text(json.dumps(dict(samples_ms=samples,median_ms=statistics.median(samples)),indent=2)+'\n')
print(mode,len(cases),'cases',statistics.median(samples))
