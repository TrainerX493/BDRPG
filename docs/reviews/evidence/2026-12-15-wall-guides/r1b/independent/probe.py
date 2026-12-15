"""Review harness: from candidate checkout, release artifacts, fresh dir, submitted bench.rs."""
from pathlib import Path
import json,re,statistics,ast,hashlib,sys,subprocess as sp
A,O,B=map(lambda p:Path(p).resolve(),sys.argv[1:])
O.mkdir(mode=0o700)
cmd=['rustc','--edition=2021','-O']
dirs=set(); names=set()
for rec in map(json.loads,A.read_text().splitlines()):
    if rec.get('reason')!='compiler-artifact':continue
    name=rec['target']['name']
    for f in rec.get('filenames',[]):
        p=Path(f)
        if p.suffix in ('.so','.rlib','.rmeta'):
            assert p.is_relative_to(Path.cwd())
            dirs.add(p.parent)
        if name in ['bdrpg','bevy_egui'] and p.suffix=='.rlib':
            assert name not in names
            names.add(name)
            cmd+=['--extern',f'{name}={p}']
assert len(names)==2
for d in sorted(dirs):cmd+=['-L',f'dependency={d}']
old='91d12a0217898f2710446dbd1b4d843e280fb570'
new='e012ab0703530190d90fae89764b317cae8a0956'
def git(rev,file):
    return sp.check_output(['git','show',rev+':desktop/src/'+file])
for rev,label in [(old,'old'),(new,'scene')]:
    for path,source in [(label+'.rs','preview/scene.rs'),(label+'/grade_walls.rs','preview/scene/grade_walls.rs')]:
        p=O/path
        p.parent.mkdir(exist_ok=True)
        p.write_bytes(git(rev,source))
        print(rev,path,hashlib.sha256(p.read_bytes()).hexdigest(),flush=True)
    tmp=O/(label+'-time')
    (tmp/'scene').mkdir(parents=True)
    (tmp/'scene.rs').write_bytes((O/(label+'.rs')).read_bytes())
    (tmp/'scene/grade_walls.rs').write_bytes((O/label/'grade_walls.rs').read_bytes())
    (tmp/'bench.rs').write_bytes(B.read_bytes())
    sp.run(cmd+(['--cfg','physical_wall_sampling'] if rev==new else [])+[str(tmp/'bench.rs'),'-o',str(tmp/'bench')],check=True)
view=git(new,'preview.rs').decode()
(O/'view.rs').write_text(view[view.index('// Each View'):view.index('pub(super) struct Tour')])
(O/'pose.rs').write_bytes(git(new,'preview/pose.rs'))
(O/'cpu.rs').write_bytes(Path(__file__).with_name('cpu.rs').read_bytes())
sp.run(cmd+[str(O/'cpu.rs'),'-o',str(O/'cpu')],check=True)
sp.run([str(O/'cpu')],check=True)
results={}
for i in range(3):
    for label in (['scene','old'] if i==1 else ['old','scene']):
        for mode in ['close','dock','distant','oblique']:
            row=sp.check_output([str(O/(label+'-time')/'bench'),mode]).decode().strip()
            print(label,i,row)
            results.setdefault((mode,label),[]).extend(ast.literal_eval(re.search(r'raw_us=(\[[^\]]+\])',row)[1]))
for k,v in sorted(results.items()):
    print(*k,'n,min,median,max us:',len(v),min(v),statistics.median(v),max(v))
