"""Review output; compare non-reformatted legacy data and signed source records externally."""
from pathlib import Path as P
import hashlib,json,sys,zlib
from PIL import Image,ImageChops
def hashfile(file): return hashlib.sha256(file.read_bytes()).hexdigest()
def tokens(stream):
    def n(s):return ('num',s)
    return [json.loads(line,parse_int=n,parse_float=n) for line in stream.read_bytes().splitlines()]
pub=P(sys.argv[3])
tapes=pub
controls=[tapes/f'{s}.jsonl' for s in ('standard','insertion')]
a,b=map(tokens,controls)
assert len(a)==len(b)==64 and a==b and controls[0].read_bytes()!=controls[1].read_bytes()
print("legacy order: 64 equal after ignoring object key order; numeric tokens, frames, arrays exact")
print("SHA256 source tapes:",*(hashfile(i) for i in controls))
b[5],b[6]=b[6],b[5]
assert a!=b
b[5],b[6]=b[6],b[5]
b[7]['camera']['eye_m'].reverse()
assert a!=b
b[7]['camera']['eye_m'].reverse()
assert a==b
b[2]['actor']['center_m'][1]=('num','0.250')
assert a!=b
print("negative tests: transposed frames, reversed eye, changed number token detected")
run=P(sys.argv[1])
for label,n in [('legacy',64),('bridge-tour',190),('abbey-tour',82),('lane',100),('perch',10),('copy',55)]:
    d=run/label
    trace=d/'trace.jsonl'
    if not trace.exists():continue
    rows=list(map(json.loads,trace.read_bytes().splitlines()))
    assert len(rows)==n
    error=0.
    for i,line in enumerate(rows):
        meta=json.loads((d/f'{i:04d}.json').read_bytes())
        assert meta['commit']=='73958d1ac9c7d2cc64c04b100cf22e28165a8de9' and meta['dirty']==False
        assert meta['png_crc32']==zlib.crc32((d/f'{i:04d}.png').read_bytes())
        assert meta['preview_3d']['sample']==line and line['frame']==i
        if label in ('lane','copy'):
            for group,name,offset in [('camera','eye_m',1.65),('actor','center_m',0.)]:
                x,y,z=line[group][name]
                assert x==1
                e=abs(y-offset-min(.3,max(0.,(1.25-z)*.075)))
                error=max(error,e)
                assert e<1e-12
            assert line['actor']['center_m'][2]=={1:1,2:-1,3:-3,4:3,5:5}[line['actor']['node']]
    if label=='legacy':assert trace.read_bytes()==controls[0].read_bytes()
    ids=[r['actor']['node'] for r in rows[::9]]
    if label=='copy': assert ids==[1,2,2,2,3,2,1]
    print(label,n,'sidecars and CRC match',hashfile(trace),ids,'max support error',error if label in ('copy','lane') else 'n/a')
print('first v2',hashfile(run/'legacy-lane/project.json'))
if (run/'newgrade/project.json').exists(): print('v3',hashfile(run/'newgrade/project.json'))
if len(sys.argv)<3:sys.exit(0)
assets=P(sys.argv[2])
for file,ref in [('stepped','grade-profiles/before/grade-profiles-at-1-5x'),('incline','grade-profiles/after/grade-profiles-at-1-5x'),('play','live/smooth-start'),('middle','live/smooth-step-to-middle-still'),('top','live/smooth-step-to-top-still'),('left','live/smooth-turn-at-middle-still'),('return','live/smooth-reverse-to-middle-still'),('bottom','live/smooth-reverse-to-start-still')]:
    source=run/'grade'/(file+'.png')
    if not source.exists(): continue
    def rgb(p):return Image.open(p).convert('RGB').crop((1034,110,1354,290))
    v=rgb(source)
    print(file,hashlib.sha256(v.tobytes()).hexdigest(),'RGB diff bounds:',ImageChops.difference(v,rgb(assets/(ref+'.png'))).getbbox())
