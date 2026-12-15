"""Replay the submitted 33-section benchmark with one isolated dependency build."""
import json, statistics,sys, subprocess as sp, ast, re
from collections import defaultdict
from pathlib import Path
artifacts, probe, bench = map(Path, sys.argv[1:])
probe = probe.resolve()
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
for label in ("old","new"):
    out = probe/(label+"-bench")
    (out/"scene").mkdir(parents=True)
    (out/"scene.rs").write_bytes((probe/(label+".rs")).read_bytes())
    (out/"scene/grade_walls.rs").write_bytes((probe/label/"grade_walls.rs").read_bytes())
    (out/"bench.rs").write_bytes(bench.read_bytes())
    sp.run([*args,str(out/"bench.rs"),"-o",str(out/"bench")],check=True)
rows=defaultdict(list)
for i in range(3):
    for tag in (("new","old") if i==1 else ("old","new")):
        for mode in ("close","distant"):
            raw=sp.check_output([str(probe/(tag+"-bench")/"bench"),mode]).decode().strip()
            print(i+1,tag,raw)
            rows[tag,mode]+=ast.literal_eval(re.search(r"raw_us=(\[[^\]]+\])",raw)[1])
for key,v in sorted(rows.items()):
    print(*key,len(v),min(v),statistics.median(v),max(v))
