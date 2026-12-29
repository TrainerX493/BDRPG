from resume import *
from importlib import import_module
c=import_module('continue')
name='denied'
path=root.parent/('review-i395-e52c3371-'+name)
check(.8)
assert not path.exists()
marker='        match ctx.dragged_id() {'
replacement='''        eprintln!("preclaim: allowed={allowed} active={:?} start={:?} stop={:?} at={:?}", ctx.dragged_id(),ctx.drag_started_id(),ctx.drag_stopped_id(),ctx.input(|i|i.pointer.latest_pos()));
        if !allowed { return; }
        match ctx.dragged_id() {'''
change=(c.geom,marker,replacement)
assert (root/c.geom).read_text().count(marker)==1
assert c.prepare(name,[change])==path
dest=path/'desktop/target'
assert not dest.exists()
run(name+'-init',guard+cargo+['check','--locked','--offline','-p','bdrpg','--lib','--target-dir',str(dest)],path)
check(.8)
c.seed(path,name)
check(.8)
run(name+'-build',guard+cargo+['test','--release','--locked','--offline','--no-run'],path/'desktop')
log=(D/(name+'-build.log')).read_text()
assert all('Compiling '+dep+' v0.1.0 ('+str(path) in log for dep in ['bdrpg','editor-model','bdrpg-editor'])
exe,=[p for p in dest.glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
assert trial.encode() in exe.read_bytes()
assert sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])==(D/(name+'.patch')).read_bytes()
record(f'{name} executable {exe} {digest(exe)} {exe.stat().st_size} bytes compiled {log.count("Compiling ")}')
check(.04)
run('denied-06',guard+['timeout','45',str(exe),'--exact',tests[5],'--nocapture'],path/'desktop',101)
record((D/'denied-06.log').read_text())
