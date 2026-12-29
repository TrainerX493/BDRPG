from analysis import *
from receipt import result
tags=['before-'+letter for letter in 'abcd']+['after-'+letter for letter in 'abcd']
m={name:result(name) for name in tags}
for name,entry in m.items():
    assert entry['result']['project_sha256']==digest(D/'project/project.json')
    assert entry['result']['gpu']==m['before-a']['result']['gpu']
    assert entry['result']['renderer']=='gles2'
    assert 'backend: Vulkan' in (D/name/'editor.log').read_text()
    assert entry['result']['editor_sha256']==(digest(pathlib.Path('<worktrees>/review-i155-cd58a29-trial')/'desktop/target/release/bdrpg-editor') if name.startswith('before') else digest(root/'desktop/target/release/bdrpg-editor'))
comparisons={}
for tag in 'abcd':
    before=D/('before-'+tag)
    after=D/('after-'+tag)
    for frame in ['0-start','play','step','pause','stopped']:
        row=compare(before/(frame+'.png'),after/(frame+'.png'))
        assert bool(row['n'])==(frame in ['0-start','stopped'])
        comparisons[tag+'-'+frame]=row
    for frame in ['front','side','top']:
        row=compare(after/'stopped.png',after/(frame+'.png'))
        assert row['n']>0
        comparisons[tag+'-'+frame]=row
    assert compare(after/'cycle.png',after/'front.png')['n']==0
    assert [m['before-'+tag]['result'][k] for k in ['size','scale','gpu','editor_args','renderer']]==[m['after-'+tag]['result'][k] for k in ['size','scale','gpu','editor_args','renderer']]
    assert digest(after/'initial.json')==digest(before/'initial.json')==digest(D/'project/project.json')
for name,check in [('after-b','view-only'),('after-d','view-only'),('after-d','after-maps'),('after-d','final-map'),('after-d','undo-record')]:
    assert digest(D/name/(check+'.json'))==digest(D/'project/project.json')
def same(case,left,right,box):
    path=D/('after-'+case)
    row=compare(path/(left+'.png'),path/(right+'.png'),box)
    assert row['n']==0,(case,left,right,row)
    comparisons[case+'-'+left+'-'+right]=row
for item in ['cycle','drag','no-play','pointer-front','hall','undo','redo-prior','restore']:
    same('a','front',item,(928,73,1272,359))
same('a','edit','redo',(928,73,1272,359))
same('a','top','pointer-top',(928,73,1272,359))
same('a','side','recovery',(928,73,1272,359))
same('d','before-wall','undo',(838,110,1352,379))
same('d','wall','redo',(838,110,1352,379))
same('d','hall','expanded',(838,110,1352,379))
same('c','wide','revert',(1016,73,1358,383))
a=D/'after-a'
assert digest(a/'prior.json')==digest(a/'after-views.json')==digest(a/'restored.json')
assert digest(a/'edit-model.json')==digest(a/'redo-model.json')
assert digest(D/'after-d/wall-record.json')==digest(D/'after-d/redo-record.json')
c=D/'after-c'
assert digest(c/'view-only.json')==digest(c/'redo-model.json')
assert digest(c/'undo-model.json')==digest(c/'revert-model.json')
def saved(path):
    return json.loads(path.read_text())['maps'][0]['records']
r=saved(c/'initial.json')
u=saved(c/'undo-model.json')
assert all(r[k]==u[k] for k in r.keys()-{'allocations'})
assert len(saved(c/'redo-model.json')['floors'])-len(r['floors'])==8
assert saved(D/'after-d/wall-record.json')['boundaries'][2]['boundary']=={'id':102,'kind':'wall'}
data=saved(a/'placement.json')
assert data['floors'][-2:]==[[84,{'x':6,'z':1,'level_tenths':0}],[85,{'x':6,'z':2,'level_tenths':0}]]
assert data['boundaries'][-1]=={'floor':84,'side':'east','boundary':{'id':108,'kind':'wall'}}
for tag in 'abcd':
    print(tag,[(f,comparisons[tag+'-'+f]['n'],comparisons[tag+'-'+f]['bounds']) for f in ['0-start','play','step','pause','stopped']])
print('Matched controls and model snapshots',len(comparisons))
(D/'comparison.json').write_text(json.dumps(comparisons,indent=2))
record('Native matched comparisons complete. 12 exact full-window Play/step/Pause comparisons, four stopped headers, all cycles and saved models checked. C view-only.json follows a real floor stroke at x=1196, not a view-only result; retained with Undo/Redo evidence.')
