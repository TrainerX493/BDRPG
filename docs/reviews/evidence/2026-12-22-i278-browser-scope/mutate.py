"""Drop each guard of the classifier in turn; the tests must notice every one."""
import re, subprocess, sys, shutil
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
W=Path.home()/".cache/bdrpg/worktrees/i278"; P=Path(__file__).parent/"mut"
src=(W/"tools/browser-scope.py").read_text()
muts=[]
for m in re.finditer(r"^( *)need\(", src, re.M):
    # replace the statement's condition with True, by a lazily evaluated shim name
    line=src.count("\n",0,m.start())+1
    muts.append((line, src[:m.start()]+m[1]+"(lambda *a: None)("+src[m.end():]))
extra=[('base = parents[0]','base = parents[-1]'),('"--no-renames"','"-M"'),
 ('run["head_sha"] == commit and ',''),
 ('except Exception as error:  # Whatever','except ZeroDivisionError as error:  # Whatever'),
 ('*(["--depth=1"] if shallow else [])','"--depth=1"'),('return row["prediction"] == SKIP and row["browser"] != "success"','return False')]
for key in ("pinned","root","links","mentions"):
    extra.append((f'for key in ("pinned", "root", "links", "mentions")', 'for key in ('+", ".join(f'"{k}"' for k in ("pinned","root","links","mentions") if k!=key)+')'))
for a,b in extra:
    assert src.count(a)==1,a; muts.append((a+" => "+b, src.replace(a,b)))
def go(i):
    d=P/str(i); (d/"tools").mkdir(parents=True,exist_ok=True); (d/"tests").mkdir(exist_ok=True)
    (d/"tools/browser-scope.py").write_text(muts[i][1]); shutil.copy(W/"tests/browser-scope.py",d/"tests"); shutil.copy(W/"tools/browser-scope.json",d/"tools")
    r=subprocess.run([sys.executable,"-IB",str(d/"tests/browser-scope.py"),"-f"],capture_output=True,text=True)
    f=re.findall(r"^(?:FAIL|ERROR): (\S+)",r.stderr,re.M)
    name=muts[i][0]
    if isinstance(name,int): name=f"line {name}: "+src.splitlines()[name-1].strip()
    return f"{'caught by '+f[0] if r.returncode else 'SURVIVED'} | {name}"
with ThreadPoolExecutor(4) as p:
    for x in p.map(go,range(len(muts))): print(x,flush=True)
