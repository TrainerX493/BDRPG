from pathlib import Path
import shutil,subprocess
orig=Path('.evidence/probe-keys-r1e')
new=Path('.evidence/probe-adapter-r1e')
new.mkdir()
for n in ['Cargo.toml','Cargo.lock']:
    (new/n).write_text((orig/n).read_text().replace('grade-key-review-r1e','grade-adapter-review-r1e'))
shutil.copy(orig/'build.rs',new)
shutil.copytree('desktop/src',new/'src')
file=new/'src/workspace.rs'
s=file.read_text().rstrip()[:-1]
(new/'src/workspace/elevation_r1d.rs').write_bytes(subprocess.check_output(['git','show','73958d1ac9c7d2cc64c04b100cf22e28165a8de9:desktop/src/workspace/elevation.rs']))
defs=Path(__file__).with_name('extra.rs').read_text().split('#[test]')[0]
s+=defs+Path(__file__).with_name('adapter.rs').read_text()+'\n}\n#[cfg(test)]\n#[path="workspace/elevation_r1d.rs"]\nmod r1d;\n'
file.write_text(s)
inp=new/'src/input.rs'
inp.write_text(inp.read_text()+'\n'+Path(__file__).with_name('raw.rs').read_text())
