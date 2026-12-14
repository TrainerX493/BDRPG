import hashlib,json,pathlib,subprocess,sys
from PIL import Image,ImageChops
P=pathlib.Path
D=P('docs/reviews/evidence/2026-12-14-i28-preview-run')
L=P(sys.argv[1])
raw=lambda path:path.read_bytes()
sha=lambda path:hashlib.sha256(raw(path)).hexdigest()
read=lambda file:json.loads(raw(file))
S=read(D/'steps.json')
R=read(D/'route.json')
assert sha(D/'route.json') == sha(L/'route.json') == S['route_sha256']
assert sha(L/'paired/motion/run.gif') == S['gif_sha256']
assert sha(L/'paired/manifest.json') == S['manifest_sha256']
c=S['evidence_commit']
git=lambda *args:subprocess.check_output(['git',*args])
blobs=git('ls-tree','-r','--name-only',c,'pr-106').decode().splitlines()
for p in blobs:
    f=L/'paired'/p.removeprefix('pr-106/')
    assert git('show',c+':'+p) == raw(f)
print('Pinned blobs matched:',len(blobs))
for f,h in S['opening_comparisons'].items():
    a=L/f
    b=L/f.replace('-a.png','-b.png')
    assert sha(a) == sha(b) == h
    m=read(a.with_suffix('.json'))
    assert m==read(b.with_suffix('.json')) and m['commit']==S['after']['clean_commit'] and m['dirty']==False
print('Repeatable opening pairs:',len(S['opening_comparisons']))
status=lambda f: Image.open(f).convert('RGB').crop((1030,292,1358,350)).tobytes()
states={}
for item in R['manual']:
    f=item['stage']+'.png'
    b=L/'prior-manual'/f
    a=L/'manual'/f
    assert sha(b)==item['before'] and sha(a)==item['after']
    diff=ImageChops.difference(Image.open(a).convert('RGB'),Image.open(b).convert('RGB'))
    bbox=diff.getbbox()
    n=sum(1 for p in diff.get_flattened_data() if any(p))
    assert [bbox[0],bbox[1],bbox[2]-1,bbox[3]-1]==item['bounds'] and n==item['different_pixels']
    assert status(a) not in states
    states[status(a)] = (item['tile'],item['stage']=='at8')
print('Manual pairs:',len(states),'delta pixels:',n,'bbox:',bbox)
frames=[json.loads(line) for line in (L/'run-keys/frames.jsonl').read_text().splitlines()]
assert len(frames)==len(R['sample_ms'])==len(R['sample_sha256'])==90
assert R['selected']==[min(range(len(frames)),key=lambda j:abs(R['sample_ms'][j]-i*1000/30)) for i in range(90)]
seq=[]
for i,m in enumerate(frames):
    p=L/'run-keys'/f'{i:04}.png'
    assert m['frame']==i and m['requested_key']=='Shift+Up'
    assert m['sha256']==R['sample_sha256'][i]==sha(p)
    assert abs((m['end_ms']+m['begin_ms'])/2-m['input_request_ms']-R['sample_ms'][i]) < 0.051
    st=states[status(p)]
    seq.append(st)
    ref=next(r for r in R['observed_runs'] if r['first_sample']<=i<=r['last_sample'])
    assert st == (ref['tile'], ref['blocked']), i
    aligned=L/'aligned-run'/f'{i:04}.png'
    assert raw(aligned)==raw(L/'run-keys'/('%04d.png'%R['selected'][i]))
assert raw(L/'run-keys/stop.png')==raw(L/'manual/at8.png')
from itertools import groupby
print('Raw and aligned frames match:',[(key,len(list(group))) for key,group in groupby(seq)])
print('Stop:',sha(L/'run-keys/stop.png'))
print('GIF:',sha(L/'paired/motion/run.gif'))
