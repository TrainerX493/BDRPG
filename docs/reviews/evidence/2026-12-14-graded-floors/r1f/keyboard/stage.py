"""From the checkout: stage.py FROZEN RECORDED OUTSIDE. OUTSIDE must not exist."""
from pathlib import Path
from hashlib import sha256
import shutil
import subprocess
import sys

root = Path.cwd()
p = Path(__file__).resolve().parent
f, r, outside = (Path(s).resolve() for s in sys.argv[1:])
assert not outside.is_relative_to(root) and not outside.exists()
outside.mkdir()
probe = outside / 'desktop'
probe.mkdir()
src = root / 'desktop'
shutil.copytree(src / 'src', probe / 'src')
shutil.copy(src / 'build.rs', probe)
(outside / 'fixtures').mkdir()
shutil.copy(root / 'fixtures/door_and_shortcut.rs', outside / 'fixtures')
for name in ('Cargo.toml','Cargo.lock'):
    content = (src / name).read_text().replace('name = "bdrpg-editor"', 'name = "grade-keyboard-f1"')
    if name == 'Cargo.toml':
        content = content.replace('path = "..', f'path = "{root}')
    (probe / name).write_text(content)

def frozen(folder, name):
    digest = dict(line.split('  ')[::-1] for line in (folder/'SHA256SUMS').read_text().splitlines())
    content = (folder/name).read_bytes()
    assert sha256(content).hexdigest() == digest[name]
    if name == 'widget.rs':
        content += b'\n'
        assert sha256(content).hexdigest() == '2bb581d462e581c8283d708ece25315b412367ee0c067a219e03fe8ebdb4cec8'
    return content.decode()

tests = [frozen(f, name) for name in ['ordered.rs','input-controls.rs','widget.rs','more.rs']]
tests += [frozen(r, name) for name in ['extra.rs','bound.rs','adapter.rs']]
if (p/'f1.rs').is_file():
    tests += [(p/'f1.rs').read_text()]
workspace = probe / 'src/workspace.rs'
original = workspace.read_text().rstrip()
assert original.endswith('}')
(workspace.parent/'workspace/elevation_r1d.rs').write_bytes(subprocess.check_output(
    ['git','show','73958d1ac9c7d2cc64c04b100cf22e28165a8de9:desktop/src/workspace/elevation.rs']))
workspace.write_text(original[:-1] + '\n' + '\n'.join(tests)
    + '\n}\n#[cfg(test)]\n#[path="workspace/elevation_r1d.rs"]\nmod r1d;\n')
raw = frozen(r, 'raw.rs')
add = '''
            "."=>(KeyCode::Period,Key::Character(".".into())),
            "-"=>(KeyCode::Minus,Key::Character("-".into())),
            "0"=>(KeyCode::Digit0,Key::Character("0".into())),
            "1"=>(KeyCode::Digit1,Key::Character("1".into())),
            "Esc"=>(KeyCode::Escape,Key::Escape),
'''
token = '            "Sp"=>'
assert raw.count(token)==1
with (probe/'src/input.rs').open('a') as out:
    out.write('\n'+raw.replace(token,add+token))
