import json,hashlib,sys,subprocess
from pathlib import Path
d=Path(__file__).parent
def digest(f):return hashlib.sha256(f.read_bytes()).hexdigest()
def seal(name):
    p=d/name
    result=json.loads((p/'result.json').read_text())
    assert result['status']=='passed'
    acts=[json.loads(s) for s in (p/'actions.jsonl').read_text().splitlines()]
    captures={a['name']:a['sha256'] for a in acts if a['event']=='capture'}
    for k,v in captures.items():assert digest(p/(k+'.png'))==v
    models={a['name']:a['sha256'] for a in acts if a['event']=='save'}
    for k,v in models.items():assert digest(p/(k+'.json'))==v
    files={f.name:digest(f) for f in sorted(p.glob('steps-*.json'))}
    meta={'case':name,'result':result,'captures':captures,'models':models,'steps':files,'actions_sha256':digest(p/'actions.jsonl'),'acks':sum(a['event']=='ack' for a in acts),'focus':[a for a in acts if a['event']=='sway-focus']}
    dest=d/(name+'.receipt.json')
    tmp=dest.with_suffix('.new')
    tmp.write_text(json.dumps(meta,indent=2)+'\n')
    tmp.replace(dest)
    print(name,len(captures),len(models),digest(dest))
for n in sys.argv[1:]:seal(n)
