"""Run inside a new, disposable clean review checkout, after stock desktop tests."""
import os, pathlib as p, shutil, subprocess
P=p.Path
here=P(__file__).resolve().parent
root=P.cwd()
d=root/'desktop'
probe=root/'.evidence'/'probe-order-r1d'
probe.mkdir(parents=True)
for name in ['build.rs','Cargo.toml','Cargo.lock']:
    content=(d/name).read_text()
    if name!='build.rs':
        content=content.replace('name = "bdrpg-editor"', 'name = "bdrpg-order-r1d-review"').replace('path = ".."', 'path = "../.."').replace('path = "../crates/editor-model"', 'path = "../../crates/editor-model"')
    (probe/name).write_text(content)
shutil.copytree(d/'src',probe/'src')
work=probe/'src'/'workspace.rs'
orig=work.read_text().rstrip()
assert orig.endswith('}')
work.write_text(orig[:-1]+(here/'ordered.rs').read_text()+(here/'widget.rs').read_text()+'}\n')
fixture='fixtures/door_and_shortcut.rs'
(probe.parent/'fixtures').mkdir(exist_ok=True)
with open(probe.parent/fixture,'xb') as f:
    f.write((root/fixture).read_bytes())
env=dict(os.environ,CARGO_TARGET_DIR=str(d/'target'))
raise SystemExit(subprocess.call(['cargo','test','--manifest-path',str(probe/'Cargo.toml'),'--locked','--offline','--','review_r1c_ordered_replacement','check_r1d_','--test-threads','1','--nocapture'],env=env))
