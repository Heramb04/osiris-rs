"""Offline, original-first weather comparisons, including cache expiry."""
import json, os, subprocess, sys, time, statistics
from pathlib import Path

root=Path(__file__).resolve().parents[1]
folder=root/'bench/results/017'
rows=[]
now=1800000000000


def case(delay=181000,**sources):
    global now
    now+=delay
    rows.append(dict(route='weather',now=now,sources={key:dict(status=200,body=value) for key,value in sources.items()}))


def nasa(category,i=1):
    return dict(id=str(i),categories=[dict(id=category,title='Other')],title='Sample',
                geometry=[dict(type='Point',coordinates=[1,2]),dict(type='Point',coordinates=[3,4],date='today')],
                sources=[dict(url='https://example.org/source')])


def alert(kind,coords,severity):
    return dict(geometry=dict(type=kind,coordinates=coords),
                properties=dict(id=kind,event='Storm',severity=severity,areaDesc='Region',effective='start',
                                headline='Headline',certainty='Possible',urgency='Future',senderName='Station',
                                expires='end',**{'@id':'https://example.org/alert'}))


def rss(kind,level):
    return f"""<item><title>Alert &amp; &lt;test&gt;</title><gdacs:eventtype>{kind}</gdacs:eventtype>
<geo:lat>-22.5</geo:lat><geo:long>120</geo:long><gdacs:alertlevel>{level}</gdacs:alertlevel>
<gdacs:eventid>42</gdacs:eventid><gdacs:episodeid>2</gdacs:episodeid><pubDate>today</pubDate>
<gdacs:severity unit="km">12</gdacs:severity><gdacs:population>1200</gdacs:population>
<gdacs:country>Test</gdacs:country><link>https://example.org/?a=1&amp;b=2</link></item>"""


case()
case(eonet={'events':[]})
case(eonet={'events':[nasa(k,i) for i,k in enumerate(['severeStorms','earthquakes','wildfires','volcanoes','seaIce','other'])]+[{}]})
case(1000,nws={'features':[]})
case()
case(2000)
case(nws={'features':[alert('Point',[1,2],'Extreme'),alert('Polygon',[[[2,4],[4,6],[6,8]]],'Moderate'),
                      alert('MultiPolygon',[[[[1,1],[2,2]]]],'Minor'),alert('LineString',[],'Extreme'),{},
                      dict(geometry=dict(type='Point',coordinates=[-2,3]))]})
case(gdacs='<rss>'+''.join(rss(k,l) for k,l in [('TC','RED'),('FL','Orange'),('DR','Green'),('EQ','Red')])+'</rss>')
case(gdacs='<rss/>')
case(eonet={'events':[nasa('seaIce')]},nws={'features':[alert('Point',[5,6],'Severe')]},gdacs=rss('FL','Orange'))
case()
case(61000,nws={'features':[alert('Point',[5,6],'Unknown')]})
data=json.dumps(rows).encode()
mode=sys.argv[1]
assert mode in ('original','rust','audit')
command=([os.environ.get('NODE','node'),'--no-warnings',root/'bench/weather-reference.mjs']
         if mode=='original' else [root/'target/release/examples/native','audit'])
samples=[]
for _ in range(1 if mode=='audit' else 12):
    start=time.perf_counter()
    output=subprocess.check_output(command,input=data,timeout=10)
    samples.append(round(1000*(time.perf_counter()-start),3))
    result=list(map(json.loads,output.splitlines()))
    assert len(result)==len(rows)
    if mode!='original':
        expected=json.loads((folder/'expected.json').read_text())
        for i,(a,b) in enumerate(zip(result,expected)):
            assert a==b,(i,a,b)
if mode=='original':
    (folder/'expected.json').write_text(json.dumps(result,indent=2)+'\n')
if mode!='audit':
    (folder/(mode+'.json')).write_text(json.dumps(dict(samples_ms=samples,median_ms=statistics.median(samples)),indent=2)+'\n')
print(mode,len(rows),'cases',statistics.median(samples))
