from native import *
from PIL import Image
from collections import Counter
from difflib import unified_diff
from collections import defaultdict
def inspect():
    original=json.loads((F/'project.json').read_text())
    norm=runpy.run_path(str(S/'model_assert.py'))
    totals=defaultdict(set)
    states=defaultdict(list)
    summary={}
    for n in ['base-0','base-1','base-2','base-3','trial-0','trial-1','trial-2','trial-3','wrong','unsupported','reopen']:
        dest=O/n
        result=json.loads((dest/'result.json').read_text())
        assert result['status']=='passed' and result['reason']==None
        logs=[json.loads(l) for l in (dest/'actions.jsonl').read_text().splitlines()]
        shots=[l for l in logs if l['event']=='capture']
        snapshots=[l for l in logs if l['event']=='saved-model-assertion']
        assert len(snapshots)==(4 if n.startswith('base') or n=='reopen' else 13 if n.startswith('trial') else 3 if n=='wrong' else 10),n
        print(n,result['status'],result['size'],result['scale'],len(shots),len(snapshots))
        for shot in shots:
            image=dest/(shot['name']+'.png')
            assert sha(image)==shot['sha256']
            with Image.open(image) as im:
                assert im.size==tuple(map(int,result['size'].split('x')))
                im.load()
        for step in snapshots:
            label=step['label']
            path=dest/(label+'-project.json')
            assert sha(path)==step['file_sha256']
            doc=json.loads(path.read_text())
            rendered=norm['rendered'](doc)
            key=hashlib.sha256(rendered.encode()).hexdigest()
            assert key==step['normalized_sha256']
            states[key].append([n,label,sha(path)])
            if n.startswith(('base','trial')):totals[n.split('-')[0],label].add(key)
            if key not in summary:
                summary[key]=''.join(unified_diff(norm['rendered'](original).splitlines(True),rendered.splitlines(True),'original',n+'/'+label))
        if n.startswith(('trial','base')):
            cfg=json.loads((O/'steps'/n/'native_steps.json').read_text())
            cx,cy=cfg['world']['center']
            px=cfg['world']['cell_px']
            for label in ['centre-east-ramp','upper-west-step','wrong-exact-height','ordinary-centre-east']:
                path=dest/(label+'-hover.png')
                if not path.exists():continue
                with Image.open(path) as im:
                    pts=[(x,y) for x in range(cx-px,cx+px+1) for y in range(cy-px,cy+px+1) if im.getpixel((x,y))[:3]==(250,222,120)]
                    if n.startswith('trial') and label in ['centre-east-ramp','upper-west-step']:
                        xs=[x for x,y in pts]
                        ys=[y for x,y in pts]
                        assert min(xs)>cx+px*0.3 and max(xs)<cx+px*0.7 and max(ys)-min(ys)>px
                        print('edge',n,label,len(pts),(min(xs),min(ys),max(xs),max(ys)))
                    else:assert not pts
    assert all(len(x)==1 for x in totals.values())
    assert len(states)==5
    assert (O/'reopen/initial-project.json').read_bytes()==(O/'trial-3/ramp-project.json').read_bytes()
    print('state counts',[(k,len(v)) for k,v in states.items()])
    (O/'normalized.json').write_text(json.dumps(states,indent=2))
    (O/'diffs.txt').write_text('\n'.join(k+'\n'+v for k,v in summary.items()))
    record(f'{len(states)} distinct records {sum(map(len,states.values()))} saves {sha(O/"normalized.json")}')
if __name__=='__main__':inspect()
