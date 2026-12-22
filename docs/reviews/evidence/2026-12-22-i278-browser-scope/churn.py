"""How often merges to master would have made the reviewed map stale, and why."""
import importlib.util, subprocess, collections
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
W=Path.home()/".cache/bdrpg/worktrees/i278"
s=importlib.util.spec_from_file_location("bs",W/"tools/browser-scope.py"); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
import json
allow=json.loads((W/m.MAP).read_text())["allow"]; repo=m.Repo(Path("/home/claude/bdrpg"))
cs=repo.git("log","--first-parent","--format=%H|%cs|%s","--since=2026-12-15","94bec43d36a820d0350b43664aea9155e2a96576").strip().split("\n")
with ThreadPoolExecutor(4) as p: maps=list(p.map(lambda c:m.current_map(repo,c.split("|")[0],allow),cs))
n=0; why=collections.Counter()
for i in range(len(cs)-1):
    d=m.map_changes(maps[i+1],maps[i])
    if d:
        n+=1; print(cs[i].split("|",1)[1][:90]); [print("   ",x[:160]) for x in d[:6]]
        why.update({x.split(":")[0] for x in d})
print(f"{n} of {len(cs)-1} merges since 2026-12-15 changed the map; {dict(why)}")
