"""From the review checkout: run python3 -IB cancel.py under the project guard.
Use an isolated TMPDIR, CARGO_TARGET_DIR and XDG_CONFIG_HOME; no GUI.
"""
from pathlib import Path
import hashlib, os, shutil, subprocess, tempfile
base = Path.cwd()
src = base / "desktop"
assert (src/"src/shortcuts.rs").is_file()
root = Path(os.environ["TMPDIR"]).resolve(strict=True)
assert root.name == "tmp" and root.parent.name.startswith("probe-")
fragment = Path(__file__).with_name("cancel.rs").read_text() + "\n"  # Restore the original final blank line.
assert hashlib.sha256(fragment.encode()).hexdigest()=="509cb803c6cd2ec4cf9e97c5812535d32d929e170f37d3cede52d3c044e17594"
source = (src/"src/shortcuts.rs").read_text()
start = source.index("    #[test]\n    fn losing_and_regaining")
end = source.index("        frame(&mut app, &[focus(true)]);", start)
sender = source[start:end]
sender = sender.replace("losing_and_regaining_focus_in_one_batch_cancels_map_gestures","r1_cancel")
sender = sender.replace("let root = tempfile::tempdir().unwrap();","""let mut bad=0;
    for scale in [1.0_f32,1.5] {
    for opener in ["R","J"] {
    for case in ["escape","outside","neighbor","toolbar","pick"] {
    for split in [false,true] {
        if case=="pick" && split {continue;}
        let tick=std::cell::Cell::new(0.0);
        let root = tempfile::tempdir().unwrap();""")
sender = sender.replace("1280., 720.", "1366. / scale, 768. / scale")
sender = sender.replace("let moved = |x|", "let _moved = |x|")
sender = sender.replace("run_egui_context_pass_loop_system(world).unwrap();", """let mut raw = world.get_mut::<EguiInput>(camera).unwrap();
            tick.set(tick.get() + 0.08_f64);
            raw.time = Some(tick.get());
            raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
            run_egui_context_pass_loop_system(world).unwrap();""")
print("cancel.rs",hashlib.sha256(fragment.encode()).hexdigest(),flush=True)
with tempfile.TemporaryDirectory(dir=root) as stage:
    p=Path(stage)
    shutil.copytree(src/"src",p/"src")
    shutil.copy(src/"Cargo.lock",p)
    (p/"Cargo.toml").write_text((src/"Cargo.toml").read_text().replace('path = "..','path = "'+str(base)))
    assert source.rstrip().endswith("\n}")
    (p/"src/shortcuts.rs").write_text(source.rstrip()[:-1]+sender+fragment+
        "\n}}}}\nassert_eq!(bad,0,\"missed cancellations\");\n}\n}\n")
    cmd=["cargo","test","--manifest-path",str(p/"Cargo.toml"),"--locked","--release","--offline",
        "shortcuts::tests::r1_cancel","--","--test-threads=1","--nocapture","--exact"]
    r=subprocess.run(cmd,cwd=base,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
    text=r.stdout.replace(str(p),"<probe>").replace(str(base),"<review>").replace(str(Path.home()),"<home>")
    print(text,end="")
    assert text.count("case ")>=36
    raise SystemExit(r.returncode)
