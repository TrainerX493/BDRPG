"""Build the Workshop page at both ends of every replayed "would skip" and compare every byte the browser step uses."""
import json, subprocess, hashlib, os
from pathlib import Path
P=Path(__file__).parent; W=P/"pages-wt"; C="/home/claude/bdrpg"
def sh(*a,cwd=None,env=None): return subprocess.run(a,cwd=cwd,env=env,capture_output=True,text=True,check=True).stdout.strip()
rows=[json.loads(l) for l in open(P/"rows.jsonl")]
skips=[r for r in rows if r["prediction"]=="would skip"]
if not W.exists(): sh("git","-C",C,"worktree","add","-q","--detach",str(W),"origin/master")
seen={}
def page(c):
    if c not in seen:
        sh("git","checkout","-q","--detach",c,cwd=W)
        # A new target directory each time, so nothing is carried over from the last build.
        subprocess.run(["rm","-rf",str(W/"target")],check=True)
        sh("python3","editor/build.py",cwd=W)
        tests=sh("git","ls-tree","-r",c,"--","tests/browser","playwright.config.mjs","package.json","package-lock.json",".github/workflows/verify.yml",cwd=W)
        seen[c]=(hashlib.sha256((W/"target/Passage Workshop.html").read_bytes()).hexdigest(),hashlib.sha256(tests.encode()).hexdigest())
    return seen[c]
for r in skips:
    a,b=page(r["base"]),page(r["sha"])
    print(json.dumps({"run":r["id"],"base":r["base"],"tested":r["sha"],"page_base":a[0],"page_tested":b[0],"same_page":a[0]==b[0],"same_tests":a[1]==b[1]}),flush=True)
