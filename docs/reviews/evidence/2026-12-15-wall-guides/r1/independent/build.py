"""Run in the detached checkout with the release cargo artifact JSON and fresh scratch."""
import json, sys, subprocess as sp
from pathlib import Path
artifacts, out = map(Path, sys.argv[1:])
out = out.resolve()
out.mkdir()
libs = {}
dirs = set()
for row in artifacts.read_text().splitlines():
    r = json.loads(row)
    if r.get("reason") != "compiler-artifact":
        continue
    for f in r["filenames"]:
        p = Path(f)
        if p.suffix in (".rlib",".so",".rmeta"):
            assert p.is_relative_to(Path.cwd())
            dirs.add(p.parent)
        name = r["target"]["name"]
        if name in ("bdrpg","bevy_egui") and p.suffix == ".rlib":
            assert name not in libs
            libs[name] = p
assert sorted(libs) == ["bdrpg","bevy_egui"]
args = ["rustc","--edition=2021","-O"]
for name,p in libs.items(): args += ["--extern",f"{name}={p}"]
for d in sorted(dirs): args += ["-L",f"dependency={d}"]
for label, rev in [("old","91d12a0217898f2710446dbd1b4d843e280fb570"),("new","d064a1825090c1b3eb5cd86c23d63fb81681e126")]:
    (out/label).mkdir()
    for dest,src in [(label+".rs","scene.rs"),(label+"/grade_walls.rs","scene/grade_walls.rs")]:
        (out/dest).write_bytes(sp.check_output(["git","show",rev+":desktop/src/preview/"+src]))
(out/"cpu.rs").write_bytes(Path(__file__).with_name("cpu.rs").read_bytes())
sp.run([*args,str(out/"cpu.rs"),"-o",str(out/"cpu")],check=True)
sp.run([str(out/"cpu")],check=True)
