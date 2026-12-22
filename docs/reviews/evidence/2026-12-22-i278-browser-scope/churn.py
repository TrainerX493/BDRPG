"""Which merges to master since 2026-12-15 would have needed a review of the dependency map.

Usage: python3 -IB churn.py REPOSITORY
"""
from concurrent.futures import ThreadPoolExecutor
import importlib.util
import json
from pathlib import Path
import sys

root = Path(sys.argv[1])
spec = importlib.util.spec_from_file_location("browser_scope", root / "tools/browser-scope.py")
scope = importlib.util.module_from_spec(spec)
spec.loader.exec_module(scope)
repo, allow = scope.Repo(root), json.loads((root / scope.MAP).read_text())["allow"]
commits = repo.git("log", "--first-parent", "--format=%H|%cs|%s", "--since=2026-12-15",
                   "94bec43d36a820d0350b43664aea9155e2a96576").splitlines()
with ThreadPoolExecutor(4) as pool:
    maps = list(pool.map(lambda commit: scope.current_map(repo, commit.split("|")[0], allow), commits))
stale = 0
for commit, new, old in zip(commits, maps, maps[1:]):
    if changes := scope.map_changes(old, new):
        stale += 1
        print(commit.split("|", 1)[1][:90], *(f"    {change[:160]}" for change in changes), sep="\n")
print(f"{stale} of {len(commits) - 1} merges changed the map")
