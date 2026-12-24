"""Compare locally supplied production assets. Never copy them into a record."""
import hashlib
import http.client
import json
from pathlib import Path
import socket
import statistics
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[1]


def resources(build):
    yield '/api/basemap/style', {}
    for page in ('/', '/docs', '/privacy'):
        yield page, {}
        yield page+'?_rsc=', {'RSC': '1'}
    for folder, prefix in [('public', '/'), ('.next/static', '/_next/static/')]:
        base = build / folder
        for path in sorted(base.rglob('*')):
            if path.is_file() and path.suffix not in ('.map', ''):
                yield prefix + path.relative_to(base).as_posix(), {}


def measure(mode, build):
    assert mode in ('original', 'rust')
    assert not list(build.glob('.env*'))
    with socket.socket() as check:
        check.bind(('127.0.0.1', 0))
        port = check.getsockname()[1]
    args = ([build/'node', '--require', ROOT/'bench/isolated.cjs', build/'server.js']
            if mode == 'original' else
            [ROOT/'target/release/osiris-local', '--ui', build, '--port', str(port)])
    env = dict(HOSTNAME='127.0.0.1', PORT=str(port), NODE_ENV='production', NEXT_TELEMETRY_DISABLED='1')

    def get(path, headers):
        client = http.client.HTTPConnection('127.0.0.1', port, timeout=8)
        try:
            client.request('GET', path, headers=headers)
            res = client.getresponse()
            data = res.read()
            assert res.status == 200 and data, (path, res.status, res.getheader('Location'))
            return data
        finally:
            client.close()

    with subprocess.Popen(args, cwd=build, env=env, stdout=subprocess.DEVNULL) as server:
        try:
            for _ in range(200):
                assert server.poll() is None
                try:
                    get('/api/health', {})
                    break
                except ConnectionRefusedError:
                    time.sleep(.025)
            else:
                raise TimeoutError('UI startup')
            digests = {}
            for path, headers in resources(build):
                body = get(path, headers)
                if path == '/api/basemap/style':
                    body = json.dumps(json.loads(body), sort_keys=True).encode()
                digests[path + ('#RSC' if headers else '')] = hashlib.sha256(body).hexdigest()
            times = []
            for _ in range(35):
                start = time.perf_counter()
                body = get('/', {})
                times.append(round(1000 * (time.perf_counter() - start), 4))
                assert hashlib.sha256(body).hexdigest() == digests['/']
            times = times[5:]
            return dict(mode=mode, resources=len(digests),
                        digest=hashlib.sha256(json.dumps(digests, sort_keys=True).encode()).hexdigest(),
                        median_ms=statistics.median(times), samples_ms=times), digests
        finally:
            server.terminate()
            server.wait(timeout=5)


if __name__ == '__main__':
    mode, build, folder = sys.argv[1:]
    folder = Path(folder)
    result, hashes = measure(mode, Path(build).resolve())
    if mode == 'rust':
        prior = json.loads((folder/'original.hashes').read_text())
        assert hashes == prior, [k for k in hashes.keys() | prior.keys() if hashes.get(k) != prior.get(k)]
    (folder/f'{mode}.hashes').write_text(json.dumps(hashes, indent=2))
    (folder/f'{mode}.json').write_text(json.dumps(result, indent=2)+'\n')
    print(mode, result['resources'], result['digest'], result['median_ms'])
