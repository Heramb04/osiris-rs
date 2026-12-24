"""Offline loopback regression checks. The fixture has no third-party assets."""
from http.client import HTTPConnection
from pathlib import Path
from tempfile import TemporaryDirectory
import subprocess

BINARY = Path(__file__).resolve().parents[1]/'target/release/osiris-local'


def run(build, online):
    args = [BINARY, '--port', '0', '--ui', build]
    if online:
        args.append('--online-ui')
    with subprocess.Popen(args, stdout=subprocess.PIPE, text=True) as proc:
        try:
            port = int(proc.stdout.readline().strip().rsplit(':', 1)[1])

            def fetch(path, code=200, method='GET', **headers):
                conn = HTTPConnection('127.0.0.1', port, timeout=4)
                try:
                    conn.request(method, path, headers=headers)
                    response = conn.getresponse()
                    assert response.status == code, (path, response.status)
                    assert response.getheader('X-Content-Type-Options') == 'nosniff'
                    policy = response.getheader('Content-Security-Policy')
                    assert "frame-ancestors 'none'" in policy
                    if code == 200 and not path.startswith('/api/'):
                        assert (' https:' in policy) == online
                    return response.read(), response.getheader('Content-Type').split(';')[0]
                finally:
                    conn.close()

            assert fetch('/?layers=cctv') == (b'dashboard', 'text/html')
            assert fetch('/docs') == (b'docs', 'text/html')
            assert fetch('/privacy') == (b'privacy', 'text/html')
            assert fetch('/?_rsc=x', RSC='1') == (b'payload', 'text/x-component')
            assert fetch('/docs', RSC='1', **{'Next-Router-Segment-Prefetch':'/docs/__PAGE__'}) == (b'segment', 'text/x-component')
            assert fetch('/api/basemap/style') == (b'{}', 'application/json')
            assert fetch('/_next/static/chunks/app.js?v=1') == (b'script', 'text/javascript')
            assert fetch('/_next/static/media/a.wasm') == (b'\0asm', 'application/wasm')
            assert fetch('/vendor/maplibre/v/worker.mjs') == (b'worker', 'text/javascript')
            assert fetch('/local-fonts/example.woff2') == (b'font', 'font/woff2')
            assert fetch('/', method='HEAD')[0] == b''
            assert fetch('/api/health')[1] == 'application/json'
            for url in ['/server.js','/.env','/src/lib/basemap/dark-matter-backup.json',
                        '/../server.js','/%2e%2e/server.js','//server.js','/alias.js',
                        '/_next/static/../server/app/page.js','/_next/static/chunks/app.js.map',
                        '/_next/static/chunks/alias.js','/vendor/../alias.js','/vendor/out/file.js',
                        '/_next/static/%2fetc/passwd','/api/no-such-endpoint']:
                fetch(url, 404)
            fetch('/', 404, RSC='1', **{'Next-Router-Segment-Prefetch':'/../server'})
            fetch('/', 403, Host='example.invalid')
            fetch('/', 403, Origin='https://example.invalid')
            fetch('/_next/static/chunks/app.js', 403, **{'Sec-Fetch-Site':'cross-site'})
            fetch('/', 405, method='POST')
            fetch('/'+'x'*4096, 414)
        finally:
            proc.terminate()
            proc.wait(timeout=4)


with TemporaryDirectory() as tmp:
    root = Path(tmp)
    for filename, content in {
        '.next/server/app/index.html':b'dashboard', '.next/server/app/index.rsc':b'payload',
        '.next/server/app/docs.html':b'docs', '.next/server/app/privacy.html':b'privacy',
        '.next/server/app/docs.segments/docs/__PAGE__.segment.rsc':b'segment',
        '.next/server/app/page.js':b'private', '.next/static/chunks/app.js':b'script',
        '.next/static/chunks/app.js.map':b'private', '.next/static/media/a.wasm':b'\0asm',
        'public/vendor/maplibre/v/worker.mjs':b'worker', 'public/local-fonts/example.woff2':b'font',
        'src/lib/basemap/dark-matter-backup.json':b'{}', 'server.js':b'private',
        '.env':b'private', 'private/file.js':b'private'
    }.items():
        path = root/filename
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(content)
    for target in ['public/alias.js', '.next/static/chunks/alias.js']:
        (root/target).symlink_to(root/'server.js')
    (root/'public/vendor/out').symlink_to(root/'private')
    for online in [False, True]:
        run(root, online)
    for args in [['--online-ui'], ['--ui', root/'public']]:
        assert subprocess.run([BINARY, *args], timeout=3, capture_output=True).returncode != 0
print('Interface responses, navigation, permissions and path confinement passed.')
