"""summary.py OUT: what the dock, the status bar and Sway said at every look, before beside after, one table per case."""
import json, sys
from pathlib import Path

out = Path(sys.argv[1])


def looks(side, size, case):
    path = out / side / size / case / "actions.jsonl"
    if not path.exists():
        return {}
    rows = map(json.loads, path.read_text().splitlines())
    return {r["name"]: r for r in rows if r["event"] == "look"}


def say(r):
    if r is None:
        return "not run"
    reason = "Removed" in r["status_bar"]
    return f"{r['playback']} #{r['tile']} {r['facing']} r{r['revision']}, focus on {r['focused']}" + (", reason shown" if reason else "")


for case in ("focus", "resume", "reload", "input"):
    table = {}
    for size in sorted(p.name for p in (out / "after").iterdir()):
        sides = [looks(side, size, case) for side in ("before", "after")]
        for name in sorted(set(sides[0]) | set(sides[1])):
            got = tuple(say(s.get(name)) for s in sides)
            table.setdefault(name, {}).setdefault(got, []).append(size)
    print(f"## {case}\n")
    for name, found in table.items():
        for (before, after), sizes in found.items():
            where = "all sizes" if len(found) == 1 and len(sizes) == 4 else " ".join(sizes)
            print(f"{name:30} before: {before:52} after: {after}  [{where}]")
    print()
