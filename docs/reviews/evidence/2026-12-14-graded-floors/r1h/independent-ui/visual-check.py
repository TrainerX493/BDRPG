"""Pin actual editor tour samples, including retained reference preview regions."""
from PIL import Image, ImageChops
from pathlib import Path
import hashlib,sys,json,zlib
runs,assets=map(Path,sys.argv[1:])
def digest(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
def check(q,sha):
    p=runs/('r8-'+q)
    assert digest(p/'complete.json')==sha
    header=json.loads((p/'complete.json').read_bytes())
    assert header['pin']['binary_sha']=='ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'
    assert header['projects_unchanged']
    events=list(map(json.loads,(p/'input.jsonl').read_text().splitlines()))
    for shot in (e for e in events if 'shot' in e and 'sha' in e):
        assert digest(p/(shot['shot']+'.png'))==shot['sha']
    for t in sorted(p.glob('*/trace.jsonl')):
        trace=list(map(json.loads,t.read_text().splitlines()))
        n=t.parent.name
        for i,r in enumerate(trace):
            meta=json.loads((t.parent/f'{i:04}.json').read_bytes())
            assert meta['commit']=='93214a759533bf41c9a6a41634b189c5d354b4a8' and not meta['dirty']
            assert meta['preview_3d']['sample']==r and meta['png_crc32']==zlib.crc32((t.parent/f'{i:04}.png').read_bytes())
        assert any(e['fixed_trace']['sha256']==digest(t) for e in events if 'fixed_trace' in e)
        print(n,len(trace),digest(t),[r['actor']['node'] for r in trace[::9]])
        if n=='lane':
            error=max(abs(r['camera']['eye_m'][1]-1.65-max(0.,min(.30,(1.25-r['camera']['eye_m'][2])*.075))) for r in trace)
            assert error<1e-12
            print('Support residual (m)',error)
        if n=='culvert':
            a,b=[trace[i]['actor']['center_m'] for i in [45,171]]
            assert a[::2]==b[::2] and b[1]-a[1]==3
check('legacy','bcbe9ea149a06083f1cfc75496811edffb9f44ebf33329767bd8b37a149bf72f')
check('wall-contact','c0d3a9fcb223a86b7c959ce8ff96b632bb4db47083eba4eb254e3eeaa69857bc')
check('raster','158f50ac4df34e22dce11e0d6e1acc504c77657c56cceeae201419508d3b222c')
reference=assets/'wall-contact/after'
for i,name in [
    (0,'centered-normal-eye'),(3,'oblique-left-normal-eye'),(21,'oblique-right-normal-eye'),
    (42,'closer-normal-height-approach'),(90,'downhill-from-the-top-tile-space'),
    (87,'downhill-oblique-from-the-top'),(9,'outer-crest-from-a-separate-viewing-perch')]:
    folder='perch' if i==9 else 'lane'
    a=Image.open(reference/(name+'.png')).convert('RGB')
    b=Image.open(runs/'r8-wall-contact'/folder/f'{i:04}.png').convert('RGB')
    assert a.size==b.size==(1366,768)
    assert not ImageChops.difference(a,b).crop((779,100,1345,399)).getbbox()
    print(name,folder,i,'matched RGB rectangle [779,1345) x [100,399)')
for name,pin in [
    ('grade-1x','dedf374592b19df96d59bfd402aa62395c6b12c76835f88a7818eafaffe6d334'),
    ('grade-1-5x','57d0a0036f0448ee1ed8742c020e5f418b0f4fd21f6ed889287924bc5edc3bda'),
    ('side-primary','a5e17cac57125164f60eb78d1c41f17ecffcd83b4ff6427301a2f3ad3637815b'),
    ('side-1x','bb08566b32c4f77526636fb26b456a9f0b72893609f5639d2f9620a9d478802f'),
    ('short-wall','f121ca60e67b8a19ad51a0355c84840ce5261c279778cbb404e82579d7a0c29f')]:
    p=runs/('r8-'+name)
    assert digest(p/'complete.json')==pin
    assert json.loads((p/'run.json').read_bytes())['pin']['binary_sha']=='ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'
    images=[x for x in map(json.loads,(p/'input.jsonl').read_text().splitlines()) if 'sha' in x and 'shot' in x]
    for x in images:
        assert digest(p/(x['shot']+'.png'))==x['sha']
    poses=[]
    for f in p.glob('*/trace.jsonl'):
        rows=list(map(json.loads,f.read_text().splitlines()))
        frames=[]
        for i,s in enumerate(rows):
            m=json.loads((f.parent/f'{i:04}.json').read_bytes())
            assert not m['dirty'] and m['commit']=='93214a759533bf41c9a6a41634b189c5d354b4a8' and m['preview_3d']['sample']==s
            assert m['png_crc32']==zlib.crc32((f.parent/f'{i:04}.png').read_bytes())
            frames.append((m['camera'],m['size'],m['scale'],s['actor'],s['camera']))
        poses.append(frames)
    if not name.startswith('grade'):
        assert len(poses)==2 and poses[0]==poses[1]
        assert len(poses[0])==(46 if name=='short-wall' else 64)
    print(name,len(images),'shots; matched actor, eye, canvas, size and scale pairs:',len(poses[0]) if poses else 'not a tour')
