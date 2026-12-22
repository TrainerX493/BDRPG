"""List the tracked files that strace logs show being opened.

Usage: python3 -IB opened.py REPOSITORY LOG...
"""
from pathlib import Path
import re
import subprocess
import sys

root = str(Path(sys.argv[1]).resolve())
tracked = set(subprocess.run(["git", "-C", root, "ls-files"], capture_output=True, text=True).stdout.splitlines())
for log in map(Path, sys.argv[2:]):
    opened = set()
    for line in log.read_text(errors="replace").splitlines():
        path = re.search(r'open(?:at)?\((?:\w+[^,]*, )?"([^"]+)"', line)
        if path and "ENOENT" not in line:
            opened.add(path[1].removeprefix(root + "/"))
    opened &= tracked
    print(f"{log.name}: {len(opened)} tracked files opened", *(f"  {path}" for path in sorted(opened)), sep="\n")
