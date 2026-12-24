"""End-to-end Rust loopback checks. The providers stay disabled."""
import contextlib
import http.client
import json
import os
from pathlib import Path
import random
import re
import subprocess
import tempfile

root = Path(__file__).resolve().parents[1]
binary = root / 'target/release/osiris-local'

@contextlib.contextmanager
def server(*args):
    p = subprocess.Popen([binary, '--port', '0', *args], stdout=subprocess.PIPE, text=True)
    try:
        address = p.stdout.readline().strip()
        assert re.fullmatch(r'LISTEN http://127\.0\.0\.1:\d+', address), address
        port = int(address.rsplit(':', 1)[1])
        def request(path, status=200, method='GET', **headers):
            connection = http.client.HTTPConnection('127.0.0.1', port, timeout=5)
            try:
                connection.request(method, path, headers=headers)
                response = connection.getresponse()
                assert response.status == status, (response.status, path)
                assert response.getheader('Cache-Control') == 'no-store'
                assert "frame-ancestors 'none'" in response.getheader('Content-Security-Policy')
                assert response.getheader('Access-Control-Allow-Origin') is None
                body = response.read()
                if status==302:
                    assert not body
                    return response.getheader('Location')
                if method == 'HEAD':
                    assert body == b''
                    return None
                if response.getheader('Content-Type').startswith('text/html'):
                    return body.decode()
                return json.loads(body)
            finally:
                connection.close()
        yield request, p.pid
    finally:
        p.terminate()
        p.wait(timeout=5)

def region_reference():
    rand = random.Random(765)
    points = [[lat, lng] for lat,lng in [(45.73,4.89),(38.79,-77.15),(52,13),(51,0),
               (1,1),(-34,-70),(64,-22),(54,24),(35.67,139.65),(37,-122),(27,144.9)]]
    points += [[rand.uniform(-45,78),rand.uniform(-180,180)] for _ in range(275)]
    code = """import {getRegionsForBounds} from './bench/reference/regions.ts';
    import {readFileSync} from 'node:fs';
    console.log(JSON.stringify(JSON.parse(readFileSync(0)).map(([lat,lng])=>getRegionsForBounds(lat,lng,10))));"""
    expected = json.loads(subprocess.check_output(
        [os.getenv('NODE','node'),'--no-warnings','--input-type=module','-e',code],
        input=json.dumps(points).encode(), cwd=root, timeout=15))
    return list(zip(points, expected, strict=True))

def test():
    regions = region_reference()
    with server() as (get, _):
        assert 'Offline' in get('/')
        assert get('/api/health')['scope'] == 'process'
        get('/api/health', method='HEAD')
        checks = get('/api/health/feeds')['checks']
        assert len(checks) == 17 and all(row['state']=='off' for row in checks)
        for path in ['cctv','rain','earthquakes','radar','space-weather','weather']:
            assert get('/api/'+path,503)['error']
        get('/api/cctv/andorra?img=cam.gif',503)
        for route in ['stream','texas/snapshot','budapest/picture','sources','frame','proxy']:
            get('/api/cctv/'+route,503)
        get('/api/../health',404)
        get('/api/health',405,'POST')
        get('/',403,Host='unknown.test')
        get('/',403,Origin='https://other.test')
        get('/',403,**{'Sec-Fetch-Site':'cross-site'})
        get('/?'+'q'*4100,414)

    entry = dict(name='Test <script>',city='Lyon',source='Fixture',lat=2,lng=1,
                 stream_url='https://example.invalid/private',stream_type='hls',id=12)
    snapshot = dict(builtAt=1800000000000, version=2, regions={
        'uk':[entry,dict(entry,id=15,stream_type='jpg',lng=3,name='Test B')],
        'us-west':[dict(entry,id='12')], 'texas':[dict(entry,id=42,lng=8)],
        'unknown':[entry]})
    with tempfile.TemporaryDirectory() as directory:
        file = Path(directory)/'test.json'
        file.write_text(json.dumps(snapshot))
        with server('--catalog',file) as (get, _):
            summary = get('/api/cctv?summary=1')
            assert summary['total']==4 and 'cameras' not in summary
            assert len(summary['regions'])==135 and len(summary['pendingRegions'])==132
            assert get('/api/cctv?region=all')['sources']=={'Fixture':4}
            assert get('/api/cctv?region=uk,unknown')['total']==2
            assert get('/api/cctv?region=uk,uk')['total']==2
            assert get('/api/cctv?region=other')['total']==0
            for bad in ['1,2,3','0,-86,1,2','4,3,2,5','1,2,NaN,4','1,2,181,3']:
                assert get('/api/cctv?bbox='+bad,400)['total']==0
            assert get('/api/cctv?bbox=1,1,3,2')['cameras']==snapshot['regions']['uk']
            assert get('/api/health/feeds')['checks'][13]['state']=='partial'
            html=get('/?format=live&q=LyON')
            assert '&lt;script&gt;' in html and 'Test B' not in html and '3 matches' in html
            assert 'example.invalid' not in html and '<script>' not in html
            assert '1 matches' in get('/?format=jpg')
            for (lat,lng),expected in regions:
                assert get(f'/api/cctv?lat={lat}&lng={lng}')['regions']==expected, (lat,lng)
        snapshot['regions']['uk'][0]['feed_url']='/api/cctv/andorra?img=cam.gif'
        file.write_text(json.dumps(snapshot))
        with server('--pictures','--catalog',file) as (get,_):
            for route in ['stream?src=unknown','texas/snapshot?district=bad&id=10','budapest/picture?id=invalid']:
                get('/api/cctv/'+route,400)
            assert get('/api/cctv/sources')['checks']==[]
            get('/api/cctv/frame',400)
            get('/api/cctv/frame?id=unknown',404)
            get('/api/cctv/frame?id=12',422)
            get('/api/cctv/proxy?url=https%3A%2F%2Ffl511.com%2Fnot-in-catalogue',404)
            get('/api/cctv/proxy?url=http%3A%2F%2Flocalhost%2F',404)
            assert 'View picture' in get('/')
            assert 'Published loop' in get('/?picture=%2Fapi%2Fcctv%2Fandorra%3Fimg%3Dcam.gif')
            assert '<img' not in get('/?picture=https://example.invalid/')
            assert re.fullmatch(r'https://imgs[.]mobilitat[.]ad/prod/cam[.]gif[?]t=[0-9]+',
                                get('/api/cctv/andorra?img=cam.gif',302))
            checks=get('/api/cctv/providers')['checks']
            assert len(checks)==5 and checks[0]['state']=='resolved' and checks[0]['good']>0
            assert all(r['state']=='unchecked' for r in checks[1:])
            get('/api/cctv/andorra?img=../x.gif',400)
            for name in ['singapore','estonia','japan-roads','chile']:
                get('/api/cctv/'+name+'?id=../1',404)
        snapshot['version']=1
        file.write_text(json.dumps(snapshot))
        with server('--catalog',file) as (get,_):
            assert get('/api/cctv?summary=1')['total']==3
        snapshot['version']=99
        file.write_text(json.dumps(snapshot))
        result=subprocess.run([binary,'--port','0','--catalog',file],capture_output=True,timeout=5)
        assert result.returncode!=0 and not result.stdout
    print('Native HTTP checks passed, including',len(regions),'original geographic selections')

if __name__=='__main__':
    test()
