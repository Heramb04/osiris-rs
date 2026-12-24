"""Replay latest-picture handlers against synthetic publisher data."""
from pathlib import Path
import datetime, hashlib, json, os, statistics, subprocess, sys
root=Path(__file__).resolve().parents[1]
which=sys.argv[1]
assert which in ['original','rust','audit']
folder=root/'bench/results/011'
node=os.getenv('NODE','node')
now=1800000000000
rows=[]
def add(provider, key, data=None):
    rows.append(dict(provider=provider,id=key,input=data,now=now))
for filename in ['cam01.gif','road_A-1.GIF','../road.gif','cam.gif?x=1','','.gif','a.jpg']:
    add('andorra',filename)
def iso(ms,offset=0):
    zone=datetime.timezone(datetime.timedelta(hours=offset))
    return datetime.datetime.fromtimestamp(ms/1000,zone).isoformat()
sg=dict(camera_id=2701,image='https://images.data.gov.sg/api/traffic-images/test.jpg',
        location=dict(latitude=1.3,longitude=103.8),timestamp=iso(now))
for change in [{},{'timestamp':iso(now-3600000)},{'timestamp':iso(now-3601000)},
               {'image':'https://example.invalid/photo.jpg'},{'image':sg['image']+'?test'},
               {'location':{'latitude':42,'longitude':1}},{'camera_id':'02701'}]:
    add('singapore','2701',{'items':[{'cameras':[sg|change]}]})
for path,age in [('12/12_202701010130.jpg',0),('12/12_202701010130.jpg',10800000),
                 ('12/12_202701010130.jpg',10800001),('12/14_202701010130.jpg',0),('12/photo.jpg',0)]:
    add('estonia','12',{'features':[{'attributes':{'image_path':path,'image_time':now-age},'geometry':{'x':24.2,'y':58}}]})
for age,picture in [(120,'one.jpg'),(10800,'old.jpg'),(30,'test folder/a.jpg'),(0,'file.png')]:
    t=now//1000-age
    add('chile','19',"{'fecha':'"+str(t)+"', 'imagen':'https://aipchile.dgac.gob.cl/camara/ftp/"+picture+"'}")
for age,state,identifier in [(0,1,'81AB99'),(10800,1,'81AB99'),(12,0,'81AB99'),(15,1,'82AB98')]:
    shot={'file':f'20270101000000/s_{identifier}.jpg','kiki_jotai_cd':state,
          'get_datetime':iso(now-age*1000,9)[:19].replace('T',' ')}
    item={'doro_gazo_joho_kanri_id':'81AB99','gis_point':['139.1','35.6'],'fileList':[shot]}
    value=json.dumps({'road':[{'R_1':item}]}).replace('"','&quot;')
    add('japan-roads','81AB99','<input id="kokudoJson" value="'+value+'">')
for name in ['singapore','estonia','chile','japan-roads']:
    for bad in ['0','../1','invalid','1234567890']:
        add(name,bad)
data=json.dumps(rows,separators=(',',':')).encode()
def run(engine,mode):
    cmd=([node,'--no-warnings','bench/pictures-reference.mjs'] if engine=='original' else
         ['target/release/examples/pictures'])
    return subprocess.check_output(cmd+[mode],input=data,cwd=root,timeout=30).splitlines()
def write(name,value):
    with (folder/name).open('x') as file:json.dump(value,file,indent=2);file.write('\n')
expected=list(map(json.loads,run('original','audit')))
assert len(expected)==len(rows) and {r['status'] for r in expected}=={302,400,404}
fingerprint=hashlib.sha256(data)
for path in sorted([Path(__file__).resolve(),root/'bench/pictures-reference.mjs',*(root/'bench/reference/pictures').rglob('*.ts')]):
    fingerprint.update(path.read_bytes())
if which=='original':
    write('expected.json',expected)
else:
    assert json.loads((folder/'expected.json').read_text())==expected
    assert json.loads((folder/'original.json').read_text())['inputs']==fingerprint.hexdigest()
    actual=list(map(json.loads,run('rust','audit')))
    for i,(a,b) in enumerate(zip(expected,actual,strict=True)):
        assert a==b,(i,rows[i],a,b)
    print('Matched',len(rows),'picture lookups')
    if which=='audit':sys.exit()
record={'inputs':fingerprint.hexdigest(),'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),
        'node':subprocess.check_output([node,'-v'],text=True).strip(),'runs_ms':[]}
if which=='rust':
    record['rustc']=subprocess.check_output(['rustc','-V'],text=True).strip()
    record['implementation']={p:hashlib.sha256((root/p).read_bytes()).hexdigest() for p in ['src/pictures.rs','examples/pictures.rs']}
for _ in range(5):
    times=[]
    for line in run(which,'measure'):
        t,n=line.split()
        assert float(t)>0 and int(n)>0
        times.append(float(t))
    assert len(times)==12
    record['runs_ms'].append(times)
values=sorted(sum(record['runs_ms'],[]))
print(which,len(rows),statistics.median(values),values[56])
write(which+'.json',record)
