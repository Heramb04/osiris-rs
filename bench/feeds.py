"""Offline comparison of status and detail for the same normalized observations."""
from pathlib import Path
import csv, datetime, hashlib, io, json, math, os, platform, statistics, subprocess, sys
root=Path(__file__).resolve().parents[1]
fixture=root/'fixtures/feeds.txt'
node=os.getenv('NODE','node')
release=Path(os.getenv('CARGO_TARGET_DIR',root/'target'))/'release/examples/feeds'
original=[node,'--no-warnings',root/'bench/feeds.mjs',fixture]
def output(*args):
    return subprocess.check_output(args,text=True)
def hash_file(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    mode=sys.argv[1]
    assert mode in ('original','rust','audit')
    folder=Path(sys.argv[2])
    command=original if mode=='original' else [release,fixture]
    checks=output(*command,'audit')
    expected=folder/'expected.txt'
    if mode=='original':
        with expected.open('x') as f:
            f.write(checks)
    else:
        if checks!=expected.read_text() or checks!=output(*original,'audit'):
            raise ValueError('Reference and Rust status or detail differ')
    cases=len(checks.splitlines())
    print(cases,'cases,',len({r.split('|')[0] for r in checks.splitlines()}),'feeds')
    if mode=='audit':
        return
    results=folder/(mode+'.csv')
    if results.exists() or (folder/(mode+'.json')).exists():
        raise ValueError('Select a fresh record directory')
    info=dict(cases=cases, repetitions=100,trials=5,warmups=3,iterations=10,fixture=hash_file(fixture),
              wrapper=hash_file(Path(__file__)),expected=hash_file(expected))
    if mode=='rust':
        ref=json.loads((folder/'original.json').read_text())
        if any(ref[k]!=v for k,v in info.items()):raise ValueError('Reference conditions changed')
    metadata=[root/'bench/feeds.mjs',root/'bench/reference/feed-health.ts'] if mode=='original' else [root/'src/health.rs',root/'examples/feeds.rs']
    start=datetime.datetime.now(datetime.timezone.utc).isoformat(timespec='seconds')
    samples=[]
    for trial in range(1,6):
        rows=list(csv.reader(io.StringIO(output(*command,'measure'))))
        if len(rows)!=10:raise ValueError('Incomplete trial')
        for i,(elapsed,signature) in enumerate(rows,1):
            if not math.isfinite(float(elapsed)) or float(elapsed)<=0:raise ValueError('Invalid duration')
            samples.append([trial,i,float(elapsed),int(signature)])
    if len({s[3] for s in samples})!=1 or (mode=='rust' and samples[0][3]!=ref['signature']):
        raise ValueError('Unexpected result signature')
    info.update(started_utc=start,platform=platform.system()+' '+platform.machine(),
                sources={str(p.relative_to(root)):hash_file(p) for p in metadata},
                runtime=(output(node,'-v') if mode=='original' else output('rustc','-V')).strip(),signature=samples[0][3])
    with results.open('x',newline='') as f:
        writer=csv.writer(f,lineterminator='\n')
        writer.writerow(['trial','iteration','batch_ms','length_signature'])
        writer.writerows(samples)
    (folder/(mode+'.json')).write_text(json.dumps(info,indent=2)+'\n')
    vals=sorted(s[2] for s in samples)
    print(mode,'median',statistics.median(vals),'p95',vals[math.ceil(.95*len(vals))-1])
if __name__=='__main__':main()
