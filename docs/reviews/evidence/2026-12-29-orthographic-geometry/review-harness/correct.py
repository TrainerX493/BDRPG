from control import *
check(1.1)
path=root.parent/'review-i393-49bea9ff-survey'
p=path/ortho
test=p.with_name('survey.rs')
old=(D/'probe.rs').read_text()
assert old==test.read_text()
assert '[-6.1, 0.0, 6.0], max: [-5.9' in (D/'fixture-export2.log').read_text()
new=old.replace('wall,5.9','wall,6.1')
assert new!=old
(D/'probe2.rs').write_text(new)
test.write_text(new)
patch=sp.check_output(['git','-C',path,'diff','--no-ext-diff','HEAD'])
(D/'survey2.patch').write_bytes(patch)
record('survey exit 101 original exe fa9dc3f02430d78718ddf015e862747be8024217543952f69fd8fe0996412a93; corrected independent expectation at survey.rs:55. Wall 105 spans X=-6.1..-5.9, Side sees west face at depth +6.1. Test only. Corrected patch '+digest(D/'survey2.patch'))
run('survey2-test',guard+cargo+['test','--release','--locked','--offline','--','--exact','preview::scene::orthographic::survey::surveyed_hall','--nocapture'],path/'desktop')
exe,=[p for p in (path/'desktop/target').glob('release/build/bdrpg-editor/*/out/bdrpg_editor-*') if os.access(p,os.X_OK)]
record(f'survey2 executable {exe} {digest(exe)} {exe.stat().st_size} bytes')
