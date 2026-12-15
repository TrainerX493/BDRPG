"""Validate the historical keyboard and first-click controls on the R1h binary."""
import hashlib,json,sys,zlib
from pathlib import Path
root=Path(sys.argv[1])
pins=[
('first-click',42,'5a96319dfd2c3fc9cf9cac55ce95fe10cebbb90848c24de6ad9ce5d2d9948832','316e779c69734cae9a731a06087aa88bd2011b1181d9e1940750bfc0329a5176'),
('nudge',62,'5d3fbd7e6abc8736a38ce9d0b549ee47d98b18ea251f3ed8ba819acb930ac82f','264c928ff5e0217e3cd0b9dbdc1dca87c0eee8efb8852131d32bae0a2875d9eb'),
('ordered',76,'9f402a3ec01070ab1f3438fefd5e1c8969251da4d2f1bf1efa790ed4013373c1','8493925a778833ac8dbc7fab2bac89018cee0dbffea82f51f87277e87919ebb1'),
('caret',102,'48d790ca512de347b64fa18592b20a06b8a9cbf88edf8788ece18d34ebf94087','91b29abd4d16a9fea50b25200d35cb84ac3c3fd08801247bee361667a7372d8a'),
('caret-controls',62,'1fcd4435456c2867283ae2a4e626f8fcfe0f2c2679053c1bc52e03dce09f7ed1','c22cae5dea9c650ee0c8e353e21121b450022138e5fda9527215bcd7af640258')]
def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
for name,n,c,d in pins:
    folder=root/('r8-'+name)
    assert sha(folder/'complete.json')==c and sha(folder/'input.jsonl')==d
    h=json.loads((folder/'complete.json').read_bytes())
    assert h['pin']['head']=='93214a759533bf41c9a6a41634b189c5d354b4a8'
    assert h['pin']['binary_sha']=='ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'
    assert h['projects_unchanged']
    rows=list(map(json.loads,(folder/'input.jsonl').read_text().splitlines()))
    shots={x['shot']+'.png':x for x in rows if 'shot' in x and 'sha' in x}
    assert len(shots)==n
    for k,x in shots.items():
        assert Path(k).name==k
        b=(folder/k).read_bytes()
        assert hashlib.sha256(b).hexdigest()==x['sha'] and zlib.crc32(b)==x['crc']
    print(name,n,'shot records; SHA-256 and CRC match; crop flags',sum('numeric_crop_needs_visual_review' in x for x in rows))
    for scale in [1,1.5]:
        def cases(k):
            return [x[k] for x in rows if k in x and x[k]['scale']==scale]
        if name=='first-click':
            f,=cases('verified_first_floor')
            assert f['direct_tenths']==f['enter_control_tenths']==-6 and f['positive_enter_tenths']==6
            assert f['revision_before_and_after_invalid']==f['count_before_and_after_invalid']==2
            assert [(v['tiles'],v['revision'],v['center_id'],v['center_tenths']) for v in cases('verified_first_fill')]==[(9,1,9,-6)]*2
        elif name=='nudge':
            f,=cases('typed_nudge')
            assert f['floor_tenths']==[57,-14] and f['history']==[2,1,2]
            ctrl,=cases('typed_nudge_controls')
            assert ctrl['bound_authored_tenths']==[120,-120] and ctrl['rejected_press']
            assert cases('typed_nudge_fill')[0]['tenths']==-6
        elif name=='ordered':
            f,=cases('ordered_pair')
            assert f['spaced']==f['burst']==60
            ctrl,=cases('ordered_neighbors')
            assert [ctrl[k] for k in ['up_after','down_before','up_before']]==[61,60,60]
            assert [(v['center'],v['tenths'],v['revision']) for v in cases('ordered_fill')]==[(9,-6,1)]*2
            assert cases('ordered_appearance')[0]['first_press_authored']==26
        else:
            floor=cases('caret_floor')
            fill=cases('caret_fill')
            ticks=[v['ticks'] for v in floor]
            assert ticks==([10,60,10,10,104,-4,24,-6] if name=='caret' else [-14,94,6])
            assert len(fill)==(1 if name=='caret' else 3)
            for v in floor+fill:
                b,m,a=(v[k] for k in ('before','press','release'))
                desc=v['inspection']
                assert v['field'] in shots and desc['shot'] in shots and not v['enter']
                assert desc['authored_tenths']==v.get('ticks',-6)
                assert v not in fill or desc['node']==9
                assert m==(a if v in fill else b)
                assert a['revision']==b['revision']+1 and a['tiles']==b['tiles']+1
            print(' ',scale,'Floor tenths',ticks,'Fill #9 at -0.6',len(fill))
