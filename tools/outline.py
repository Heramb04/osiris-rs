"""Derive local country geometry from the pinned Natural Earth 10m release."""
import hashlib,json,sys
from pathlib import Path

def simplify(ring, tolerance=.011):
    keep={0,len(ring)-1}
    stack=[(0,len(ring)-1)]
    while stack:
        start,end=stack.pop()
        x,y=ring[start]
        dx,dy=ring[end][0]-x,ring[end][1]-y
        length=dx*dx+dy*dy
        best=tolerance*tolerance
        pivot=None
        for i in range(start+1,end):
            a,b=ring[i][0]-x,ring[i][1]-y
            t=(a*dx+b*dy)/length if length else 0
            t=0 if t<0 else 1 if t>1 else t
            d=(a-t*dx)**2+(b-t*dy)**2
            if d>best:best,pivot=d,i
        if pivot is not None:
            keep.add(pivot)
            stack.extend([(start,pivot),(pivot,end)])
    return [[round(v,4) for v in ring[i]] for i in sorted(keep)]

raw=Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest()=='239eec57ac17f100a11e2536cffc56752c318b50ae765b0918ff7aab4ce8f255'
out=[]
for feat in json.loads(raw)['features']:
    geom=feat['geometry']
    assert geom['type'] in ('Polygon','MultiPolygon')
    for poly in geom['coordinates'] if geom['type']=='MultiPolygon' else [geom['coordinates']]:
        rings=[simplify(r) for r in poly]
        if len(rings[0])>=4:
            out.append([r for r in rings if len(r)>=4])
with Path('assets/detail.json').open('x') as f:
    for i,poly in enumerate(out):
        f.write(('[' if i==0 else ',')+json.dumps(poly,separators=(',',':'))+'\n')
    f.write(']\n')
