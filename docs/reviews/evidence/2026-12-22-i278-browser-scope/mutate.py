"""Break tools/browser-scope.py in one way at a time; its tests must notice every one.

Usage: python3 -IB mutate.py REPOSITORY EMPTY_SCRATCH_DIRECTORY
"""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import re
import shutil
import subprocess
import sys

root, scratch = map(Path, sys.argv[1:])
source = (root / "tools/browser-scope.py").read_text()
mutants = []
# Drop each guard: its arguments are still evaluated, but its condition no longer matters.
for guard in re.finditer(r"^( *)need\(", source, re.M):
    line = source.count("\n", 0, guard.start())
    mutants.append((f"line {line + 1}: {source.splitlines()[line].strip()}",
                    source[:guard.start()] + guard[1] + "(lambda *a: None)(" + source[guard.end():]))

# Drop each watched file and word, then break one other thing at a time. Most of the first group are the R1 reviewer's.
watched = re.search(r"PINNED = \((.*?)\)\n.*?WORDS = \((.*?)\)", source, re.S)
swaps = [(item, '"-none-"') for item in re.findall(r'"[^"]+"', watched[1] + watched[2])]
swaps += [
    ("base = parents[0]", "base = parents[-1]"),
    ('"--no-renames"', '"-M"'),
    ('run["head_sha"] == commit and ', ""),
    (' and run["event"] == "push" and', " and"),
    ('and run["head_repository"]["full_name"] == repository', ""),
    ("for run in runs:\n        jobs", "for run in runs[:1]:\n        jobs"),
    ("<= cutoff", "is not None"),
    ('old_mode == new_mode == "100644"', "old_mode == new_mode"),
    ("len(parents) == 2 and ", ""),
    ('if step["name"] == TEST]\n        need', 'if "playwright" in step["name"]]\n        need'),
    ('not in ("100644", "100755")', 'in ("120000",)'),
    ('"-r", "-z", "--raw"', '"-z", "--raw"'),
    ('repo.git("grep", "-a"', 'repo.git("grep", "-I"'),
    ("[Path(path).stem for path in allow] + ", "[] + "),
    ("except Exception as error:  # Whatever", "except ZeroDivisionError as error:  # Whatever"),
    ('*(["--depth=1"] if shallow else [])', '"--depth=1"'),
    # The R1b reviewer's, and the rule that answers R1b-1.
    ("repo.show_map(base)", "repo.show_map(sha)"),
    ("need(len(jobs) == 1,", "need(len(jobs) >= 1,"),
    ("job, steps = max(jobs,", "job, steps = min(jobs,"),
    ("attempts[-1]\n", "attempts[0]\n"),
    ('sorted(jobs, key=lambda job: job["run_attempt"])', "jobs"),
    ('SETUP = ("Run npm ci", INSTALL)', "SETUP = (INSTALL,)"),
    ('same.get(row["sha"]) or same.get(None)', 'same.get(None) or same.get(row["sha"])'),
    ("item[:200]}\" for item in new", "item}\" for item in new"),
    ('":!docs/reviews/evidence", ', '":!docs/reviews/evidence", ":!verification", '),
    ("    if not jobs:", "    if False:"),
    # The R1c reviewer's.
    ("        if reviewed:\n", "        if reviewed and not replay:\n"),
    ("need(path in allow,", "need(path in [*allow, MAP],"),
    ('- {item[:200]}"', '- {item}"'),
    ("return 1 if any(map(missed, rows)) else 0", "return 0"),
    ("jobs and recorded(", "recorded("),
    ('parse_time(row["started_at"]), replay', "datetime.now(timezone.utc), replay"),
    ('"failure" if "failure" in results else results[-1]', "results[-1]"),
    ("for attempt in attempts for name in SETUP", "for attempt in attempts[-1:] for name in SETUP"),
    (" or same.get(None)", ""),
    ('row["prediction"] == SKIP and row["browser"] == "failure"', "False"),
]
keys = ("pinned", "root", "links", "mentions")
swaps += [(f"for key in {keys!r}:".replace("'", '"'),
           f"for key in {tuple(k for k in keys if k != key)!r}:".replace("'", '"')) for key in keys]
for old, new in swaps:
    assert old in source, old
    mutants.append((f"{old!r} -> {new!r}", source.replace(old, new, 1)))


def run(i):
    copy = scratch / str(i)
    (copy / "tools").mkdir(parents=True)
    (copy / "tests").mkdir()
    (copy / "tools/browser-scope.py").write_text(mutants[i][1])
    shutil.copy(root / "tools/browser-scope.json", copy / "tools")
    shutil.copy(root / "tests/browser-scope.py", copy / "tests")
    done = subprocess.run([sys.executable, "-IB", str(copy / "tests/browser-scope.py"), "-f"],
                          capture_output=True, text=True)
    failed = re.search(r"^(?:FAIL|ERROR): (\S+)", done.stderr, re.M)
    return f"{f'caught by {failed[1]}' if failed else 'SURVIVED'} | {mutants[i][0]}"


with ThreadPoolExecutor(4) as pool:
    for result in pool.map(run, range(len(mutants))):
        print(result, flush=True)
