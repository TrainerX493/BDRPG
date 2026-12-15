"""Additional native controls; read the isolated synthetic archive, not an application."""
from pathlib import Path
import hashlib,sys,json,zlib
from PIL import Image
root=Path(sys.argv[1])
for name,complete,n in [
    ('target-validated','46385185400e7b5c32aa238ae4eafe7497ca476873e27b3e4c971028b23bcfac',108),
    ('pending-colors-on','df2575edb4dac6524449a618f248baf3237839e991b97f2971ef4688833c4898',26),
    ('pending-invalid','7b89cf4c11d180a5f9033643cfea18ce7e5fdc44ab75099005601b092b27c533',8),
    ('pending-same-band','77d17e5f6bbe4b9c80b277c33c10215c2400a15224b2f917063b5e9673ab68eb',22)]:
    p=root/('r8-'+name)
    info=(p/'complete.json').read_bytes()
    assert hashlib.sha256(info).hexdigest()==complete
    assert json.loads(info)['pin']['head']=='93214a759533bf41c9a6a41634b189c5d354b4a8'
    raw=(p/'input.jsonl').read_bytes()
    digest=hashlib.sha256(raw).hexdigest()
    rows=list(map(json.loads,raw.splitlines()))
    shots=[e for e in rows if 'sha' in e and 'shot' in e]
    assert len(shots)==n
    for e in shots:
        png=(p/(e['shot']+'.png')).read_bytes()
        assert hashlib.sha256(png).hexdigest()==e['sha'] and zlib.crc32(png)==e['crc']
    print(name,digest,n,'screens')
    if name=='target-validated':
        assert digest=='b17fa90f42eea65724997318d57c70dfca6281bbaecba3b97d2064a85a9778c1'
        ids=[r for r in rows if 'identified' in r]
        assert len(ids)==28
        for r in ids:
            i=r['authored_id']
            assert r['level_tenths']==-117
            assert r['exact_cell']==([[0,-1],[1,0],[0,1],[-1,0]][i-1] if 'retained' in r['identified'] else [0,0])
        print('28 exact-cell records at -11.7')
    if name=='pending-colors-on':
        for scale,x,y,z in [(1,630,371,40),(1.5,668,417,60)]:
            for k in ['full','hole']:
                sums=[]
                for state in ['hover','pressed','after','undo','redo']:
                    with Image.open(p/f'{k}-pending-on-{scale}x-{state}.png') as im:
                        pix=[im.getpixel((x+z*a-10,y+z*b+7))[:3] for a in [-1,0,1] for b in [-1,0,1]]
                        sums.append(sum(c!=(24,26,31) for c in pix))
                assert sums==([9,0,0,9,0] if k=='full' else [8,9,9,8,9])
                print(scale,k,sums)
    if name=='pending-invalid':
        assert sum(r.get('invalid_unwritten',False) and r['old_band_retained'] and r['count_unchanged']==9 for r in rows)==2
    if name=='pending-same-band':
        labels=[r for r in rows if 'same_band_actual_hover' in r]
        assert len(labels)==4 and all(r['actual_preview_center_visible'] for r in labels)
        assert all(('Fill erases' in r['same_band_actual_hover'])==(r['tool']=='Fill') for r in labels)
