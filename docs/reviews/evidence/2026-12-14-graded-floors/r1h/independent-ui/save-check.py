"""Read the two supplied synthetic Save receipts, without launching an editor."""
from pathlib import Path
from hashlib import sha256
import sys, json, zlib
root=Path(sys.argv[1])
def digest(path):
    return sha256(path.read_bytes()).hexdigest()
def check(name,complete,inputs):
    p=root/('r8-save-'+name)
    assert digest(p/'complete.json')==complete
    assert digest(p/'input.jsonl')==inputs
    assert json.loads((p/'complete.json').read_text())['v2_unchanged']
    run=json.loads((p/'run.json').read_text())
    assert run['pin']=={
        'head':'93214a759533bf41c9a6a41634b189c5d354b4a8',
        'tree':'94fadb1f4444e45d3e0fad0a976aa14d4ef9d8ac',
        'binary_sha':'ef600767ee586d192a50c6aa5579ce8f97c3ceb1d77820b3e4205bba50a2d16a'}
    events=list(map(json.loads,(p/'input.jsonl').read_text().splitlines()))
    shots=[s for s in events if 'shot' in s and 'sha' in s]
    for s in shots:
        png=p/(s['shot']+'.png')
        assert digest(png)==s['sha'] and zlib.crc32(png.read_bytes())==s['crc']
    print(name,inputs,len(shots),'unmodified captures matched')
    return events
check('control','8b6a2a022568059871cca6dcab3b0647c17f3a65b3d2c385f62c56c8eeb598bc',
    '1d9af35982b7c1768e8fca9127d10f0f0b113c32b7cdbc733704dbb251570641')
tour=root/'r8-save-control/copy-tour'
trace=tour/'trace.jsonl'
assert digest(trace)=='795c9342ab02818f9f3d61aa25ec2f22eb81cb43a3ac033818177b54f49cd16b'
rows=list(map(json.loads,trace.read_text().splitlines()))
errors=[]
for i,r in enumerate(rows):
    md=json.loads((tour/f'{i:04}.json').read_text())
    assert md['commit']=='93214a759533bf41c9a6a41634b189c5d354b4a8' and not md['dirty']
    assert md['preview_3d']['sample']==r and md['png_crc32']==zlib.crc32((tour/f'{i:04}.png').read_bytes())
    x,y,z=r['camera']['eye_m']
    errors.append(abs(y-1.65-max(0.,min(.30,(1.25-z)*.075))))
nodes=[r['actor']['node'] for r in rows[::9]]
assert nodes==[1,2,2,2,3,2,1] and len(rows)==55 and max(errors)<1e-12
print('route',len(rows),nodes,'max vertical residual in metres',max(errors))
events=check('sequence','99b35fbacc9999fc69e25e1dc4976a6002397f1d5a48e802a3e0d6f37d34a387',
    'ca3d127a959b8955f5047fb455d356b7e70e135353eb973ebc356e8ed5f7db1c')
expected=[(1,0,0,0),(2,0,-1,6),(3,0,-2,12),(4,0,1,0),(5,0,2,0),(6,2,0,2),(7,2,-1,7),(8,2,-2,-4)]
steps=[e['copy_step'] for e in events if 'copy_step' in e]
assert [s['stage'] for s in steps]==['create','same-instance-1','same-instance-2','after-reopen']
for i,s in enumerate(steps):
    assert s['dir_id_private']['ino']==steps[0]['dir_id_private']['ino']
    if i: assert s['file_id_private']['ino']!=steps[i-1]['file_id_private']['ino']
    doc=s['data']
    b=(json.dumps(doc,indent=2)+'\n').encode()
    assert len(b)==s['size'] and sha256(b).hexdigest()==s['sha']
    m,=doc['maps']
    assert doc['created_copy']==1 and m['cardinal_version']==3
    rec=m['records']
    assert [(n,c['x'],c['z'],c['level_tenths']) for n,c in rec['floors']]==expected[:5+i]
    assert rec['spatial']['smooth_uphill']==[1,2]
    print(s['stage'],s['sha'],'matched',5+i,'IDs; Smooth remains 1,2')
refusal,=[e['refusal'] for e in events if 'refusal' in e]
assert refusal['before_external_sha']==steps[-1]['sha']!=refusal['outside_sha']
assert refusal['rejected'] and refusal['app_dirty'] and refusal['disk_ids']==list(range(1,9))
print('external change refused: 8 on disk, local 9 dirty')
