"""Replay #65 R1 on a disposable archive. Pass the archive and either before or after."""
import os
import re
import sys
import tempfile
import subprocess
from pathlib import Path

root = Path(sys.argv[1])
mode = sys.argv[2]
here = Path(__file__).resolve().parent
desktop = root / "desktop"
target = Path(os.environ.get("CARGO_TARGET_DIR", desktop / "target"))
if mode not in {"before", "after"}:
    sys.exit("expect before or after")
for p in (root, desktop / "src", target):
    if (Path.home() / ".cache/bdrpg" not in p.parents or p.resolve() != p
            or any(os.path.lexists(parent / ".git") for parent in (p, *p.parents))):
        sys.exit("use a disposable gitless archive and a private target")
if target in (root, desktop) or target in root.parents or desktop / "src" in (target, *target.parents):
    sys.exit("use a dedicated target")
files = [desktop / "Cargo.lock", desktop / "Cargo.toml", *sorted((desktop / "src").glob("*.rs"))]
if any(p.is_symlink() or not p.is_file() or p.stat().st_nlink != 1 for p in files):
    sys.exit("expected regular files")
sources = {p.relative_to(desktop): p.read_bytes() for p in files}
src = Path("src/shortcuts.rs")
body = sources[src].decode()
a = body.index("    #[test]\n    fn losing_and_regaining")
b = body.index("        frame(&mut app, &[focus(true)]);", a)
setup = body[a:b].replace("losing_and_regaining_focus_in_one_batch_cancels_map_gestures", "r1_event_pipeline")
assert body.rstrip().endswith("}")
extra, pipeline = [(here / name).read_text() for name in ("extra.rs", "pipeline.rs")]
sources[src] = (body.rstrip()[:-1] + "\n" + extra + "\n" + setup + "\n" + pipeline + "\n}\n}\n").encode()
with tempfile.TemporaryDirectory(dir=root) as stage, tempfile.TemporaryDirectory(dir=root) as temp:
    temp_source = Path(stage)
    (temp_source / "src").mkdir()
    for name, content in sources.items():
        (temp_source / name).write_bytes(content)
    env = dict(os.environ, CARGO_NET_OFFLINE="true", CARGO_TARGET_DIR=str(target),
               TMPDIR=temp, XDG_CONFIG_HOME=temp + "/config", RUST_BACKTRACE="0",
               CARGO_TERM_COLOR="never")
    env["CARGO_BUILD_JOBS"] = "1" if env.get("CARGO_BUILD_JOBS") == "1" else "2"
    run = subprocess.run(["cargo", "test", "--offline", "--release", "--locked",
                          "--manifest-path", str(temp_source / "Cargo.toml"),
                          "shortcuts::tests::r1_", "--", "--nocapture", "--test-threads=1"],
                         cwd=root, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
out = run.stdout.replace(str(root), "<probe>")
print(out)
run.check_returncode()
assert "test result: ok. 3 passed; 0 failed;" in out
rows = re.findall(r"R1 before → after [^:]+: ([^,]+), split=(false|true): (.+?) → (.+)", out)
cases = {(binding, split): (old, new) for binding, split, old, new in rows}
assert set(cases) == {(binding, split) for binding in ("Ctrl+Z", "J", "Esc") for split in ("false", "true")}
assert len(rows) == 6
for (binding, split), (old, new) in cases.items():
    assert old == "(1, false, false, [(1, 0, -1)])"
    assert (old == new) == (mode == "after" or split == "true"), (binding, split, old, new)
assert 'R1 AltGraph+A(ą),E path = "efbwąe"' in out
assert 'R1 Ctrl+AltGraph+A(ą) path = "efbwąeą"' in out
assert 'R1 subsequent E path = "' + ('e' if mode == "before" else 'efbwąeąe') + '"' in out
assert 'R1 Ctrl+Alt+B path = "' + ('eb' if mode == "before" else 'efbwąeąeb') + '"' in out
assert all(f"R1 {name}+E map: Floor" in out for name in ("Ctrl", "Shift"))
print("Verified R1 text and cancellation outcomes:", mode)
