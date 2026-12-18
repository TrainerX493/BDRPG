import subprocess, sys, os, shutil
P='/home/claude/.cache/bdrpg/probe-i121-review/src/desktop/src/preview/panel.rs'
orig=open(P).read()
muts={
 'A_refusal_snaps_motion': ("                self.set_paused(true);\n                self.blocked = None;", "                self.set_paused(true);\n                self.motion = None;\n                self.blocked = None;"),
 'B_always_removed_text': ('if reason == "Tile Space not found" {', 'if true {'),
 'C_no_custom_surface_check': ("        return Err(\"Preview needs a map without custom surfaces. Undo the edit or Stop.\".into());", "        let _ = 0;"),
 'D_keep_blocked_on_refusal': ("                self.set_paused(true);\n                self.blocked = None;", "                self.set_paused(true);"),
 'E_sync_keeps_press': ("            walk.seen = session.revision();\n            walk.paused_press = None;", "            walk.seen = session.revision();"),
 'F_refusal_not_paused': ("            Err(reason) => {\n                self.set_paused(true);", "            Err(reason) => {"),
}
env=dict(os.environ)
out=open('/home/claude/.cache/bdrpg/probe-i121-review/mut/results.txt','a')
for name in sys.argv[1:]:
    a,b=muts[name]
    assert orig.count(a)==1,(name,orig.count(a))
    open(P,'w').write(orig.replace(a,b))
    r=subprocess.run(['cargo','test','--locked','--offline','preview','--','--skip','probe_'],cwd='/home/claude/.cache/bdrpg/probe-i121-review/src/desktop',capture_output=True,text=True,env=env)
    fails=[l for l in r.stdout.splitlines() if l.endswith('FAILED') or l.startswith('test result')]
    if 'error[' in r.stderr: fails.append('BUILD ERROR '+r.stderr[-800:])
    out.write(f'== {name}\n'+'\n'.join(fails)+'\n'); out.flush()
    print(name, fails)
open(P,'w').write(orig)
