from resume import *
from importlib import import_module
c=import_module('continue')
name=sys.argv[1]
assert name in ['heldclean','helddenied']
file='desktop/src/preview/panel/tests/geometry.rs'
src=(root/file).read_text()
fn=src.split('fn geometry_middle_press_cannot_resize_previous_or_final_hover_dividers()')[1].split('\n#[test]')[0]
marker='            batch(&mut h, vec![middle(geo, true), PointerMoved(at)]);'
assert fn.count(marker)==3
first,paste,stale,rest=fn.split(marker)
probe='''

#[test]
fn reviewer_held_divider()'''+first+marker+paste
def extra(label):
    return marker+'''
            batch(&mut h, vec![PointerMoved(at+drag)]);
            eprintln!("'''+label+''' {panel} {scale} handle={handle:?} drag={:?} stopped={:?} before={before:?} size={:?}",h.ctx.dragged_id(),h.ctx.drag_stopped_id(),PanelState::load(&h.ctx,id).unwrap().size());
            assert_ne!(h.ctx.dragged_id(), Some(handle));
            assert_ne!(h.ctx.drag_stopped_id(), Some(handle));
'''
probe+=extra('paste')+stale.replace('middle(at, false)','middle(at+drag, false)')+extra('stale')+rest.replace('middle(at, false)','middle(at+drag, false)')
marker=src.rstrip().splitlines()[-5:]
last='\n'.join(marker)
assert src.count(last)==1
change=[(file,last,last+probe)]
if name=='helddenied':
    original='        match ctx.dragged_id() {'
    change.append((c.geom,original,'        if !allowed { return; }\n'+original))
path=root.parent/('review-i395-e52c3371-'+name)
check(.8)
assert c.prepare(name,change)==path
dest=path/'desktop/target'
run(name+'-init',guard+cargo+['check','--locked','--offline','-p','bdrpg','--lib','--target-dir',str(dest)],path)
check(.8)
c.seed(path,name)
check(.8)
run(name+'-build',guard+cargo+['test','--release','--locked','--offline','--no-run'],path/'desktop')
exe,=[p for p in dest.glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
assert trial.encode() in exe.read_bytes()
assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/(name+'.patch')).read_bytes()
record(f'{name} executable {exe} {digest(exe)} {exe.stat().st_size} bytes')
check(.04)
run(name+'-probe',guard+['timeout','45',str(exe),'--exact','preview::panel::tests::geometry::reviewer_held_divider','--nocapture'],path/'desktop',0 if name=='heldclean' else 101)
record((D/(name+'-probe.log')).read_text())
