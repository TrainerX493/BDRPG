import pathlib,json
p=pathlib.Path(__file__).resolve().parent
import hashlib
src=pathlib.Path('docs/reviews/evidence/2026-12-29-finish-only/receipts/native-scaffold/fixture/project.json')
assert hashlib.sha256(src.read_bytes()).hexdigest()=='9d118fc000b919012f0be31d7e8ca1322f0f9ad12420c9e1e05a6bad41e65efe'
doc=json.loads(src.read_text())
first,second=doc['maps']
records=first['records']
for i,cell in records['floors']:
 if i in (10,11,12): cell['level_tenths']={10:-13,11:17,12:27}[i]
records['finishes'][1][-1]='ramp'
records['floors'] += [[i,dict(x=x,z=z,level_tenths=t)] for i,x,z,t in [(30,3,0,13),(31,4,0,43),(32,0,2,13),(33,1,2,13),(34,3,2,43),(35,3,2,48)]]
records['boundaries'].append(dict(floor=30,side="east",boundary=dict(id=3,kind="wall")))
records['finishes'].append([30,31,'ramp'])
records['allocations'].update(nodes=35,boundaries=3)
doc['metadata']={'synthetic':'i399 independent hover fixture'}
for m in doc['maps']:
 r=m['records']
 floors=dict(r['floors'])
 assert len(floors)==len(r['floors']) and len({tuple(c.values()) for c in floors.values()})==len(floors)
 assert r['allocations']['nodes']==max(floors)
 assert r['start']['floor'] in floors
 for a,b,finish in r['finishes']:
  ca,cb=floors[a],floors[b]
  assert abs(ca['x']-cb['x'])+abs(ca['z']-cb['z'])==1 and abs(ca['level_tenths']-cb['level_tenths'])<=70
  assert finish in ('step','ramp')
 assert all(x['floor'] in floors for x in r['boundaries'])
 assert r['allocations']['boundaries']==max((x['boundary']['id'] for x in r['boundaries']),default=None)
assert second==json.loads(src.read_text())['maps'][1]
out=p/'fixture'
out.mkdir()
data=(json.dumps(doc,indent=2)+'\n').encode()
(out/'project.json').write_bytes(data)
print('new',hashlib.sha256(data).hexdigest(),len(data))