"""Read the compact independent R1h receipt; optionally verify original native images."""
from pathlib import Path
import hashlib,json,sys
p=Path(__file__).resolve().parent
def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def check(name,base):
    d={}
    for row in (p/name).read_text().splitlines():
        h,part=row.split('  ')
        assert part not in d and not Path(part).is_absolute() and '..' not in Path(part).parts
        if base is not None: assert digest(base/part)==h,part
        d[part]=h
    return d
text=check('SHA256SUMS',p)
img=Path(sys.argv[1]) if len(sys.argv)>1 else None
photos=check('native.sha256',img)
tours=check('tour-full.sha256',Path(sys.argv[2]) if len(sys.argv)>2 else None)
assert len(tours)==2*264+3
if img:
    assert sorted(photos)==sorted(str(x.relative_to(img)) for x in img.rglob('*') if x.is_file())
for f in p.glob('*-events.txt'):
    for row in f.read_text().splitlines():
        if row.startswith('SHOT '):
            _,name,h=row.split()
            assert photos[f.name.removesuffix('-events.txt')+'/screens/'+name]==h
for part,h in photos.items():
    if '/screens/' not in part:
        assert tours[part.split('/',1)[1]]==h
assert len(photos)>=40
for i,label in enumerate(['created','saved2','saved3','menu'],1):
    doc=json.loads((p/'manifests'/(label+'.json')).read_bytes())
    assert doc['created_copy']==1 and doc['maps'][0]['cardinal_version']==3
    rec=doc['maps'][0]['records']
    assert [(n,c['x'],c['z'],c['level_tenths']) for n,c in rec['floors']]==[(1,0,0,4),(2,0,-1,10),(3,0,-2,16),(4,0,1,-6)][:i]
    assert rec['spatial']['smooth_uphill']==[1,2,3][:i]
    assert any('SAVE '+label+' '+digest(p/'manifests'/(label+'.json')) in x.read_text() for x in p.glob('*-events.txt'))
assert any('REFUSED BYTES '+hashlib.sha256((p/'manifests/menu.json').read_bytes()+b' \n').hexdigest() in x.read_text() for x in p.glob('*-events.txt'))
layout=(p/'layout.txt').read_text()
assert layout.count('PRESS ')==304 and 'ok=false' not in layout
assert (p/'keyboard.txt').read_text().count('agree=false')==8
print('Verified',len(text),'receipt files;',len(photos),'native entries;',len(tours),'full tour entries.')
