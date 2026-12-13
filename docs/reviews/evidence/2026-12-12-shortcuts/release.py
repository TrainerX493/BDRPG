"""Run from 4e4c877 under the project's CPU guard, passing a gitless archive under probe-*."""
from pathlib import Path
import os, subprocess, sys, tempfile
p = Path(__file__).resolve().parent
root=Path(sys.argv[1])
assert root.resolve()==root and root.parent==p and p.name.startswith("probe-")
assert not (root/".git").exists() and not (root/"desktop/.git").exists()
d=root/"desktop"
body=(d/"src/shortcuts.rs").read_text()
a=body.index("    #[test]\n    fn losing_and_regaining")
b=body.index("        frame(&mut app, &[focus(true)]);",a)
shim=body[a:b].replace("losing_and_regaining_focus_in_one_batch_cancels_map_gestures","independent_events")
extra=(p/"release.rs").read_text()
text=""
source=body.rstrip()[:-1]+"\n"+shim+"\n"+extra+"\n}\n}\n"+text+"\n"
with tempfile.TemporaryDirectory(dir=root) as work, tempfile.TemporaryDirectory(dir=root) as tmp:
    temp=Path(work)
    (temp/"src").mkdir()
    for f in [d/"Cargo.lock",d/"Cargo.toml",*sorted((d/"src").glob("*.rs"))]:
        (temp/f.relative_to(d)).write_bytes(source.encode() if f.name=="shortcuts.rs" else f.read_bytes())
    env=dict(os.environ,CARGO_NET_OFFLINE="true",CARGO_TARGET_DIR=str(d/"target"),TMPDIR=tmp,XDG_CONFIG_HOME=tmp+"/config", CARGO_TERM_COLOR="never")
    proc=subprocess.run(["cargo","test","--offline","--locked","--release","--manifest-path",str(temp/"Cargo.toml"),"independent_events","--","--test-threads=1","--nocapture"],cwd=root,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    out=proc.stdout.replace(str(root),"<private-archive>")
    (p/"release.log").write_text(out)
    print(out)
    proc.check_returncode()
