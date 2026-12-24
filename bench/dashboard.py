"""Exercise a keyless dashboard. No external provider requests."""
from pathlib import Path
from http.client import HTTPConnection
import json, socket, statistics, subprocess, sys, tempfile, time

ROOT = Path(__file__).resolve().parents[1]
PATHS = ['/api/live-news', '/api/maritime', '/api/cloudflare-radar?probe=1',
         '/api/cloudflare-radar', '/api/stats']


def run(mode, build, out):
    assert mode in ('original', 'rust', 'audit')
    with socket.socket() as sock:
        sock.bind(('127.0.0.1', 0))
        port = sock.getsockname()[1]
    env = dict(PORT=str(port), HOSTNAME='127.0.0.1', NODE_ENV='production', NEXT_TELEMETRY_DISABLED='1')

    def get(path):
        conn = HTTPConnection('127.0.0.1', port, timeout=5)
        try:
            conn.request('GET', path)
            response = conn.getresponse()
            data = json.loads(response.read())
            assert response.status == (503 if path=='/api/cloudflare-radar' else 200), (path,response.status)
            if path in (PATHS[0], PATHS[1], PATHS[4]):
                assert data.pop('timestamp').endswith('Z')
            return data
        finally:
            conn.close()

    with tempfile.TemporaryDirectory() as temp:
        cat = Path(temp)/'catalog.json'
        cat.write_text('{"version":2,"builtAt":1700000000000,"regions":{"uk":[{"id":1},{"id":2}]}}')
        if mode=='original':
            assert not list(build.glob('.env*'))
            command = [build/'node','--require', ROOT/'bench/dashboard.cjs',build/'server.js']
        else:
            command = [ROOT/'target/release/osiris-local','--catalog',cat,'--port',str(port)]
        with subprocess.Popen(command,cwd=build, env=env, stdout=subprocess.DEVNULL) as p:
            try:
                for _ in range(200):
                    assert p.poll() is None
                    try:
                        get('/api/health')
                        break
                    except ConnectionRefusedError:
                        time.sleep(.025)
                else:
                    raise TimeoutError()
                reference = {k:get(k) for k in PATHS}
                assert reference[PATHS[4]]['stats']['cctv']==2
                assert reference[PATHS[1]]['ships']==[]
                assert reference[PATHS[0]]['total']==15
                if mode=='original':
                    (out/'expected.json').write_text(json.dumps(reference,ensure_ascii=False,indent=2)+'\n')
                else:
                    expected=json.loads((out/'expected.json').read_text())
                    # The Rust service cannot load a token. Do not tell users to set one.
                    assert 'does not load' in reference[PATHS[3]]['hint']
                    expected[PATHS[3]]['hint']=reference[PATHS[3]]['hint']
                    assert reference==expected,[k for k in PATHS if reference[k]!=expected[k]]
                samples=[]
                for _ in range(3 if mode=='audit' else 35):
                    start=time.perf_counter()
                    reply={k:get(k) for k in PATHS}
                    samples.append(round((time.perf_counter()-start)*1000,4))
                    assert reply==reference
                if mode!='audit':
                    samples=samples[5:]
                    result=dict(mode=mode,median_ms=statistics.median(samples),samples_ms=samples)
                    (out/(mode+'.json')).write_text(json.dumps(result,indent=2)+'\n')
                    print(mode,result['median_ms'])
                print('Five dashboard replies verified')
            finally:
                p.terminate()
                p.wait(timeout=4)


if __name__=='__main__':
    mode=sys.argv[1]
    if mode=='audit':
        run(mode,ROOT,ROOT/'bench/results/016')
    else:
        run(mode,Path(sys.argv[2]).resolve(),Path(sys.argv[3]).resolve())
