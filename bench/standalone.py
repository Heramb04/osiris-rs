"""Linux smoke and timing check. Use a disposable copy with no environment files."""
import csv, datetime, hashlib, http.client, json, os, signal, socket, statistics, subprocess, sys, time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
mode,build,folder=sys.argv[1:]
assert mode in ('original','rust')
build=Path(build).resolve()
folder=Path(folder).resolve()
assert not list(build.glob('.env*'))
assert (build/'node').is_file() and (build/'server.js').is_file()
def digest(b):return hashlib.sha256(b).hexdigest()
manifest=build/'.next/server/app-paths-manifest.json'
routes=sorted(k[:-6] for k in json.loads(manifest.read_text()) if k.startswith('/api/') and k.endswith('/route'))
assert len(routes)==101
env=dict(HOSTNAME='127.0.0.1',PORT='3000',NODE_ENV='production',NEXT_TELEMETRY_DISABLED='1')
def get(path,method='GET'):
    client=http.client.HTTPConnection('127.0.0.1',3000,timeout=5)
    try:
        client.request(method,path)
        res=client.getresponse()
        return res.status,res.getheader('X-Osiris-Health'),res.read()
    finally:client.close()
def measure():
    with socket.socket() as check:
        check.setsockopt(socket.SOL_SOCKET,socket.SO_REUSEADDR,1)
        check.bind(('127.0.0.1',3000))
    launch=[build/'server.js'] if mode=='original' else [ROOT/'compat/launch.mjs',build]
    start=time.perf_counter()
    proc=subprocess.Popen([build/'node','--require',ROOT/'bench/isolated.cjs',*launch],
        cwd=build,env=env,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,start_new_session=True)
    def children():
        return list(map(int,Path(f'/proc/{proc.pid}/task/{proc.pid}/children').read_text().split()))
    def rss(pid):
        return int(Path(f'/proc/{pid}/status').read_text().split('VmRSS:')[1].split()[0])
    try:
        for _ in range(150):
            assert proc.poll() is None,'Standalone process exited'
            try:status,_,body=get('/api/health');break
            except ConnectionRefusedError:time.sleep(.025)
        else:raise TimeoutError('Startup')
        ready_ms=(time.perf_counter()-start)*1000
        assert status==200
        health=json.loads(body)
        assert health['status']=='serving'
        for key in ['timestamp','uptime_seconds']:health.pop(key)
        contract={'health':health,'routes':len(routes),'resources':{}}
        for path in ['/','/favicon.svg','/site.webmanifest','/dark-matter-style.json','/robots.txt']:
            status,header,body=get(path)
            assert status==200 and header is None and body,(path,status)
            contract['resources'][path]=digest(body)
        path='/api/health/feeds'
        def report(expect):
            status,engine,body=get(path)
            assert status==200 and engine==expect,(status,engine,expect)
            data=json.loads(body)
            assert len(data['checks'])==17
            return data
        expect='rust' if mode=='rust' else None
        def settled(engine):
            for _ in range(100):
                data=report(engine)
                if not data['running']:break
                time.sleep(.01)
            assert not data['running']
            rows=[{k:v for k,v in x.items() if k not in ('at','good')} for x in data['checks']]
            assert rows[0]['state']=='ok' and rows[3]['detail']=='HTTP 502',rows[:4]
            assert not data['network'] and not data['hosts']
            return rows
        contract['checks']=settled(expect)
        for method in ['HEAD','OPTIONS','POST']:
            status,engine,body=get(path,method)
            assert engine is None and status=={'HEAD':200,'OPTIONS':204,'POST':405}[method],(method,status,engine)
            contract[method]=status
        times=[]
        for i in range(35):
            before=time.perf_counter()
            assert not report(expect)['running']
            if i>=5:times.append((time.perf_counter()-before)*1000)
        kids=children()
        assert len(kids)==(1 if mode=='rust' else 0)
        if kids:assert Path(f'/proc/{kids[0]}/exe').resolve()==(ROOT/'target/release/osiris-health').resolve()
        usage=[rss(proc.pid),sum(rss(p) for p in kids)]
        if kids:
            os.kill(kids[0],signal.SIGKILL)
            for _ in range(100):
                if not children():break
                time.sleep(.01)
            assert not children()
            assert settled('original')==contract['checks']
            assert not children()
        return contract,ready_ms,usage,times
    except BaseException:
        if proc.poll() is not None:print(proc.stderr.read().decode()[-600:],file=sys.stderr)
        raise
    finally:
        if proc.poll() is None:
            os.killpg(proc.pid,signal.SIGTERM)
            try:proc.wait(timeout=4)
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid,signal.SIGKILL)
                proc.wait()
        proc.stderr.close()
assert not (folder/(mode+'.json')).exists()
metadata={'build':digest((build/'server.js').read_bytes()),'routes':digest(json.dumps(routes).encode()),
    'preload':digest((ROOT/'bench/isolated.cjs').read_bytes()),'script':digest(Path(__file__).read_bytes()),
    'node':subprocess.check_output([build/'node','--version'],text=True,env=env).strip()}
if mode=='rust':
    base=json.loads((folder/'original.json').read_text())
    assert base['inputs']==metadata
result={'inputs':metadata,'utc':datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds'),'runs':[]}
for i in range(3):
    contract,ready,usage,times=measure()
    if i:assert result['contract']==contract
    if mode=='rust':assert base['contract']==contract
    result['contract']=contract
    result['runs'].append(dict(ready_ms=ready,node_rss_kib=usage[0],worker_rss_kib=usage[1],cache_ms=times))
    print(mode,i+1,round(ready,1),usage,round(statistics.median(times),3),flush=True)
if mode=='rust':
    result['fallback_verified']=True
    result['adapter']={p:digest((ROOT/p).read_bytes()) for p in ['compat/health.mjs','compat/launch.mjs']}
with (folder/(mode+'.json')).open('x') as out:
    json.dump(result,out,ensure_ascii=False,indent=2)
    out.write('\n')
