"""Start in a clean R1c worktree. Build only in an unused scratch directory."""
import pathlib, subprocess, shutil, os
root = pathlib.Path.cwd()
proof = pathlib.Path(__file__).resolve().parent
scratch = root / '.evidence' / 'review-ordered'
scratch.mkdir(parents=True)
source = root / 'desktop'
for file in ['build.rs', 'Cargo.toml', 'Cargo.lock']:
    lines = (source / file).read_text()
    lines = lines.replace('name = "bdrpg-editor"', 'name = "bdrpg-review-ordered"')
    lines = lines.replace('path = ".."', 'path = "../.."')
    lines = lines.replace('path = "../crates/editor-model"', 'path = "../../crates/editor-model"')
    (scratch / file).write_text(lines)
shutil.copytree(source / 'src', scratch / 'src')
widget = scratch / 'src' / 'workspace.rs'
s = widget.read_text().rstrip()
assert s.endswith('}') and 'fn review_r1c_ordered_replacement' not in s
widget.write_text(s[:-1] + (proof / 'ordered.rs').read_text() + '}\n')
fixture = pathlib.Path('fixtures') / 'door_and_shortcut.rs'
target = scratch.parent / fixture
target.parent.mkdir(exist_ok=True)
if not target.exists():
    with target.open('xb') as f:
        f.write((root / fixture).read_bytes())
assert target.read_bytes() == (root / fixture).read_bytes()
env = dict(os.environ, CARGO_BUILD_JOBS='2', CARGO_NET_OFFLINE='true', CARGO_PROFILE_DEV_DEBUG='0', CARGO_TARGET_DIR=str(source / 'target'))
raise SystemExit(subprocess.call(['cargo','test','--manifest-path',str(scratch/'Cargo.toml'),'--locked','--offline','--','review_r1c_ordered_replacement','--test-threads','1','--nocapture'], env=env))
