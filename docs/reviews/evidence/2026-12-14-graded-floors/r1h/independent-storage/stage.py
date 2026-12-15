from pathlib import Path
import shutil, sys
work, proof = [Path(p) for p in sys.argv[1:]]
assert work.parent == Path.cwd()/".evidence"
target = work/"desktop"
(work/"fixtures").mkdir()
shutil.copy("fixtures/door_and_shortcut.rs", work/"fixtures")
shutil.copytree("desktop/src",target/"src")
shutil.copy("desktop/build.rs",target/"build.rs")
for name in ["Cargo.toml","Cargo.lock"]:
    data = (Path("desktop")/name).read_text().replace('name = "bdrpg-editor"', 'name = "r1h-storage-adapter"')
    data=data.replace('path = "..', 'path = "../../..')
    (target/name).write_text(data)
workspace = target/"src/workspace.rs"
source = workspace.read_text()
assert source.count("    mod pending;")==1
workspace.write_text(source.replace("    mod pending;", "    mod pending;\n    mod r1h_saving;"))
shutil.copy(proof/"ui.rs", target/"src/workspace/tests/r1h_saving.rs")
