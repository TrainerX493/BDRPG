from pathlib import Path
import shutil,sys
p=Path(".evidence/probe-keys-r1e")
p.mkdir()
src=Path("desktop")
shutil.copytree(src/"src",p/"src")
shutil.copy(src/"build.rs",p)
for name in ("Cargo.toml","Cargo.lock"):
    s=(src/name).read_text().replace('name = "bdrpg-editor"','name = "grade-key-review-r1e"')
    if name=="Cargo.toml":
        s=s.replace('path = "..','path = "../..')
    (p/name).write_text(s)
old=Path(sys.argv[1])
file=p/"src/workspace.rs"
s=file.read_text()
assert s.rstrip().endswith('}')
insert=[(old/name).read_text() for name in ["ordered.rs","input-controls.rs","widget.rs","more.rs"]]
insert.append(Path(__file__).with_name("extra.rs").read_text())
file.write_text(s.rstrip()[:-1]+"\n"+"\n".join(insert)+"}\n")
