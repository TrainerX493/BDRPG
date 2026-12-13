"""Run from a disposable, gitless source archive under the project's build guard."""
from pathlib import Path
from subprocess import run, PIPE, STDOUT
import hashlib, os, tempfile
here = Path(__file__).resolve().parent
root = Path.cwd()
d = root/"desktop"
for path in (d/"target", d/"src", root):
    assert path.resolve() == path and not any((p/".git").exists() for p in (path,*path.parents))
files = [d/"Cargo.lock",d/"Cargo.toml",*sorted((d/"src").glob("*.rs"))]
sources = {p.relative_to(d): p.read_bytes() for p in files}
key = Path("src/shortcuts.rs")
src = sources[key].decode()
sig = hashlib.sha256(b''.join(sources.values())).hexdigest()
print("desktop", sig, flush=True)
a=src.index("    #[test]\n    fn losing_and_regaining")
b=src.index("        frame(&mut app, &[focus(true)]);",a)
stub=src[a:b]
old = "losing_and_regaining_focus_in_one_batch_cancels_map_gestures"
sender=stub.replace(old,"r1b_releases").replace("1280., 720.","1366. / scale, 768. / scale")
probe = (here/"releases.rs").read_text() + "\n"  # Restore the original final blank line.
assert hashlib.sha256(probe.encode()).hexdigest()=="76737fd0d8a8f1283d686a4a9e8ca96deb24a921faa6dc6a8484f3ea6bf841bd"
print("releases.rs", hashlib.sha256(probe.encode()).hexdigest(),flush=True)
head, tail=probe.split("// <sender>")
sender = sender.replace("let root = tempfile::tempdir().unwrap();", head+"let root = tempfile::tempdir().unwrap();")
sender = sender.replace("let moved = |x|", "let _moved = |x|")
sender = sender.replace("run_egui_context_pass_loop_system(world).unwrap();", """let mut raw=world.get_mut::<EguiInput>(camera).unwrap();
            tick.set(tick.get()+0.05_f64);
            raw.time=Some(tick.get());
            raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point=Some(scale);
            run_egui_context_pass_loop_system(world).unwrap();""")
controls=root/"docs/reviews/evidence/2026-12-12-shortcuts"
repeat=stub.replace(old,"r1b_keys")+(controls/"release.rs").read_text()+"\n}\n"
panels=(controls/"panel_release.rs").read_text()+(controls/"text-chords-probe.rs").read_text()
sources[key]=(src.rstrip()[:-1]+repeat+sender+tail+"\n}\n"+panels).encode()
with tempfile.TemporaryDirectory(dir=root) as work, tempfile.TemporaryDirectory(dir=root) as tmp:
    folder = Path(work)
    (folder/"src").mkdir()
    for filename, content in sources.items(): (folder/filename).write_bytes(content)
    env=dict(os.environ,CARGO_NET_OFFLINE="true",CARGO_TARGET_DIR=str(d/"target"),
             TMPDIR=tmp,XDG_CONFIG_HOME=tmp+"/config", CARGO_TERM_COLOR="never", RUST_BACKTRACE="0")
    proc=run(["cargo","test","--locked","--offline","--release","--manifest-path",str(folder/"Cargo.toml"),
              "--","--nocapture","--test-threads=1"],env=env,text=True,stdout=PIPE,stderr=STDOUT)
    print(proc.stdout.replace(str(root),"<archive>").replace(str(Path.home()),"<home>"),end="")
    raise SystemExit(proc.returncode)
