import re,subprocess,sys
from pathlib import Path
W=str(Path.home()/".cache/bdrpg/worktrees/i278"); t=set(subprocess.run(["git","-C",W,"ls-files"],capture_output=True,text=True).stdout.split("\n"))
for f in sys.argv[1:]:
    got=set()
    for l in open(f,errors="replace"):
        m=re.search(r'open(?:at)?\((?:AT_FDCWD[^,]*, |\d+[^,]*, )?"([^"]+)"',l)
        if m and "ENOENT" not in l and "O_DIRECTORY" not in l:
            p=m[1]; p=p[len(W)+1:] if p.startswith(W+"/") else p
            if p in t: got.add(p)
    print(f"{Path(f).name}: {len(got)} tracked files opened"); print("\n".join("  "+x for x in sorted(got)))
