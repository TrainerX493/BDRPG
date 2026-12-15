"""Check supplied synthetic UI recordings. No live inputs."""
import hashlib,json,re,sys
from pathlib import Path
from PIL import Image
root=Path(sys.argv[1])
def load(name,h,n):
    p=root/('r8-view-'+name)
    log=(p/'input.jsonl').read_bytes()
    assert hashlib.sha256(log).hexdigest()==h
    pin=json.loads((p/'run.json').read_bytes())['pin']
    assert pin['head']=='93214a759533bf41c9a6a41634b189c5d354b4a8'
    assert pin['binary_sha']=='ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'
    events=list(map(json.loads,log.splitlines()))
    shots=[e for e in events if 'sha' in e and 'shot' in e]
    assert len(shots)==n
    for e in shots:
        assert hashlib.sha256((p/(e['shot']+'.png')).read_bytes()).hexdigest()==e['sha']
    print(name,h,n,'recorded shots')
    return p,events
b,bands=load('bands','700411ce39a3e6648f2b987643576065796e8a14825f16fa26a980b709c4c9cd',18)
p,partial=load('brush','4c124cbbad73e6fdfd1c140279ccb2911c8dcf0bfa6772eeaa17c4ce2e148829',28)
v,full=load('brush-verified','a4824c9664832331a3651fb2e6ca6aba5756228c50b2e09b506a630b8a72e1ed',72)
same='1280x720-1-ring-first-fill.png'
assert (p/same).read_bytes()==(v/same).read_bytes()
print('Partial and verified 1x ring-first-fill.png identical.')
expected_ids=[11,10,12,2,11,16,13]
for prefix in ['1280x720-1-','1366x768-1.5-']:
    selected=[s['actual_selection']['node'] for s in bands if 'actual_selection' in s and s['actual_selection']['shot'].startswith(prefix)]
    assert selected==expected_ids
    print(prefix,'band selections',selected)
    count=0
    for row in full:
        if not row.get('source','').startswith(prefix) or 'checked_widget' not in row:
            continue
        left,top,right,bottom=row['interior_box']
        with Image.open(v/row['source']) as im:
            inner=im.crop((left+1,top+1,right-1,bottom-1)).convert('RGB')
            peak=max(min(px) for px in inner.get_flattened_data())
        expected_off={'default-off-before-first-press','default-stepped-node-17','global-off','existing-id-2-stays','global-off-no-in-place-edits','reopen-reset'}
        assert (peak>125)==bool(row['bright'])==(row['source'][len(prefix):-4] not in expected_off)
        count+=1
    assert count==17
    by_shot={row['checked'][len(prefix):-4]:row['read'] for row in full if row.get('checked','').startswith(prefix) and 'Revision' in row['regex']}
    stages=['floor-first-assigned','floor-undo','floor-redo','band-3-added','ring-global-carried','ring-first-fill-pressed','ring-first-fill','ring-fill-undo','ring-fill-redo','band-3-tab-restored','global-off-no-in-place-edits','reopen-reset']
    rows=[by_shot[k] for k in stages]
    result=[int(re.search(r'Revision\s*(\d+)',r).group(1)) for r in rows]
    assert result==[1,0,1,2,0,3,3,0,3,2,2,0]
    print(prefix,count,'checked widget interiors. Revision sequence:',result)
