from control import *
check(0.5)
for name,idx in [('projection',11),('depth',7),('cycle',7)]:
    path=root.parent/('review-i393-49bea9ff-'+name)
    exe,=[p for p in (path/'desktop/target').glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
    assert digest(exe) in (D/'progress.txt').read_text()
    run(f'{name}-trace{idx}',guard+['env','RUST_BACKTRACE=1',str(exe),'--exact',tests[idx-1],'--nocapture'],path/'desktop',101)
