"""Replay #50 through the editor's Bevy systems on a clean, disposable gitless copy."""
import hashlib, os, subprocess, sys, tempfile
from pathlib import Path

if len(sys.argv) != 3 or sys.argv[1] not in ("--dry-run", "--run"):
    sys.exit("usage: python3 -IB check.py --dry-run|--run /absolute/gitless/project")
root = Path(sys.argv[2])
desktop = root / "desktop"
target = desktop / "target"
for p in (root, desktop / "src", target):
    assert p.is_absolute() and p.resolve() == p
    assert all(not os.path.lexists(d / ".git") for d in (p, *p.parents))
files = [desktop / "Cargo.lock", desktop / "Cargo.toml", *sorted((desktop / "src").glob("*.rs"))]
assert all(p.is_file() and not p.is_symlink() for p in files)
source = {p.relative_to(desktop): p.read_bytes() for p in files}
digest = hashlib.sha256(b"".join(source.values())).hexdigest()
assert digest == "45807ef788686904b069430a72bd23cf0d77fd25912800114ecc89347d0fa0d5", digest
body = source[Path("src/shortcuts.rs")].decode()
start = body.index("    #[test]\n    fn losing_and_regaining")
end = body.index("        frame(&mut app, &[focus(true)]);", start)
sender = body[start:end]
events = Path(__file__).with_name("events.rs").read_text()
print("desktop", digest, "events", hashlib.sha256(events.encode()).hexdigest(), flush=True)
assert body.rstrip().endswith("\n}")
def sub(key, replacement):
    global sender
    assert sender.count(key) == 1, key
    sender = sender.replace(key, replacement)
sub("losing_and_regaining_focus_in_one_batch_cancels_map_gestures", "palette_batches")
sub("let root = tempfile::tempdir().unwrap();", """for scale in [1.0_f32, 1.5] {
        let row = if scale == 1.0 { 395.0 } else { 278.0 };
        let tick = std::cell::Cell::new(0.0);
        let root = tempfile::tempdir().unwrap();""")
sub("1280., 720.", "1366. / scale, 768. / scale")
sub("Vec2::new(x, 360.)", "Vec2::new(x, row)")
sub("run_egui_context_pass_loop_system(world).unwrap();", """let mut raw = world.get_mut::<EguiInput>(camera).unwrap();
            tick.set(tick.get() + 0.08_f64);
            raw.time = Some(tick.get());
            raw.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
            run_egui_context_pass_loop_system(world).unwrap();""")
overlay = body.rstrip()[:-1] + sender + events + "\n}\n}\n}\n"
assert overlay.count("{") == overlay.count("}")
if sys.argv[1] == "--dry-run":
    sys.exit(0)
with tempfile.TemporaryDirectory(dir=root) as stage, tempfile.TemporaryDirectory(dir=root) as tmp:
    d = Path(stage)
    (d / "src").mkdir()
    for path, data in source.items():
        (d / path).write_bytes(overlay.encode() if path.name == "shortcuts.rs" else data)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(target),
               CARGO_BUILD_JOBS="2", TMPDIR=tmp, XDG_CONFIG_HOME=tmp + "/config",
               CARGO_TERM_COLOR="never", RUST_BACKTRACE="0")
    proc = subprocess.run(["cargo", "test", "--offline", "--locked", "--release", "--manifest-path",
                          str(d / "Cargo.toml"), "shortcuts::tests::palette_batches",
                          "--", "--exact", "--test-threads=1", "--nocapture"],
                          cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    out = proc.stdout.replace(str(root), "<archive>").replace(str(Path.home()), "<home>")
    print(out, end="")
    assert all((desktop / p).read_bytes() == data for p, data in source.items())
    assert proc.returncode == 0 and "test result: ok. 1 passed; 0 failed;" in out
    for scale in ("1", "1.5"):
        assert f"palette {scale}x: 62 Bevy batches" in out
