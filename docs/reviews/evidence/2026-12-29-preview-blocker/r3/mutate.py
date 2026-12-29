from pathlib import Path
import sys,hashlib,subprocess,shutil,json
root=Path(__file__).parent
trial=Path.cwd()
name=sys.argv[1]
wt=trial.parent/('review-i155-cd58a29-r3-'+name)
live='desktop/src/preview/live.rs'
panel='desktop/src/preview/panel.rs'
workspace='desktop/src/workspace.rs'
tests='desktop/src/preview/panel/tests/native.rs'
changes={
'contact':[(live,'blocker: Some(Blocker::Boundary(edge, boundary)),','blocker: None,')],
'unknown':[(live,'blocker: None,\n        }\n    }\n\n    fn exterior','blocker: Some(Blocker::Floor(NodeId(8))),\n        }\n    }\n\n    fn exterior'),(live,'SurfaceRef::Custom(_) => None,','SurfaceRef::Custom(_) => Some(Blocker::Floor(NodeId(8))),')],
'floor':[(live,'SurfaceRef::Floor(id) => Some(Blocker::Floor(id)),','SurfaceRef::Floor(_) => None,')],
'stale':[(panel,'if !self.on_map(session) || self.outdated(session) {','if !self.on_map(session) {')],
'other':[(panel,'if !self.on_map(session) || self.outdated(session) {','if self.outdated(session) {')],
'pick':[(workspace,'.reveal_target(editor.session.map_id(), target);','.select(editor.session.map_id(), target);')],
'frame':[(workspace,'editor.canvas.frame_selection(bounds);','let _ = bounds;')],
'paste':[(workspace,'        && !editor.canvas.selecting.pasting()\n','')],
'marquee':[(workspace,'        && !editor.canvas.selecting.marquee_active()\n','')],
'misdirect':[(panel,'=> !button.interact_rect.contains(*pos),','=> false,')],
'probe':[],'probe2':[],'probe3':[],'probe4':[]}
changes['obstruction']=changes['contact']+changes['floor']
changes['gestures']=changes['paste']+changes['marquee']
changes['fallback']=[(panel,'None => return Err("No selectable authored wall, door or Tile Space was identified."),','None => return Ok(Target::Tile(self.player.node)),')]
assert name in changes and not wt.exists() and not name.startswith('probe') and name!='obstruction'
subprocess.run(['git','worktree','add','--detach',wt,'HEAD'],check=True)
assert not subprocess.check_output(['git','-C',wt,'status','--porcelain'])
for file,old,new in changes[name]:
    p=wt/file
    text=p.read_text()
    assert text.count(old)==1,(file,old,text.count(old))
    p.write_text(text.replace(old,new))
if name.startswith('probe'):
    p=wt/tests
    with p.open('a') as f:f.write('\n#[path = "literal_probe.rs"]\nmod literal_probe;\n')
    shutil.copyfile(root/'probe.rs',p.with_name('literal_probe.rs'))
    shutil.copyfile(root.parent/'review-i155-transfer/native-scaffold/fixture/project.json',p.with_name('literal.json'))
    for extra in ['literal_probe.rs','literal.json']:
        subprocess.run(['git','-C',wt,'add','-N',str(p.with_name(extra))],check=True)
patch=subprocess.check_output(['git','-C',wt,'diff','--no-ext-diff','HEAD'])
(root/(name+'.patch')).write_bytes(patch)
print(wt,hashlib.sha256(patch).hexdigest())
