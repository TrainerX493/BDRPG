from native import *
from PIL import Image, ImageChops
def capture_data(root):
    result=json.loads((root/'result.json').read_text())
    assert result['status']=='passed' and result['reason'] is None
    assert result['project_sha256']==sha(fixture/'project.json')
    assert result['editor_sha256']==sha(binary(trial if '-trial-' in root.name else base))
    return result
def pairs(kind,size,scale):
    key=size+'-s'+scale
    roots=[runs/(kind+'-'+role+'-'+key) for role in ['base','trial']]
    old,new=[capture_data(root) for root in roots]
    for field in ['editor_args','gpu','renderer','project_sha256','size','scale']:
        assert old[field]==new[field],field
    if kind in ['normal','grouped']:
        for part in ['view-only','paint','undo','redo']:
            models=[json.loads((root/f'model-{part}.json').read_text()) for root in roots]
            assert models[0]==models[1]
    report=[]
    for shot in sorted(roots[0].glob('*.png')):
        match=roots[1]/shot.name
        with Image.open(shot) as before,Image.open(match) as after:
            assert before.size==after.size==tuple(map(int,size.split('x')))
            diff=ImageChops.difference(before.convert('RGB'),after.convert('RGB'))
            changed=sum(1 for px in diff.getdata() if any(px))
            assert changed>0,match
            report.append(dict(file=shot.name,base=sha(shot),trial=sha(match),changed=changed))
    return dict(kind=kind,size=size,scale=scale,theme='dark',grid='on',generated='off',view='2.5,1,24',seed=None,simulation=None,base=b,trial=t,tree='05340c9a23ed06dfd1f140af204771d452b21d4d',before=old,after=new,pairs=report)
if __name__=='__main__':
    results=[pairs('grouped' if kind=='normal' and (size,scale)==('1366x768','1') else kind,size,scale) for kind in ['normal','color'] for size,scale in cases]
    (runs/'pairs.json').write_text(json.dumps(results,indent=2))
    for row in results:
        print(row['kind'],row['size'],row['scale'],len(row['pairs']),min(p['changed'] for p in row['pairs']))
    g.log(o,f'pairs.json sha256 {sha(runs/"pairs.json")}')
