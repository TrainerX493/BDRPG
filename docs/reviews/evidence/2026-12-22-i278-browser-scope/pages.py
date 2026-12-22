"""Build the Workshop page at both ends of every "would skip" in runs.tsv, and compare all the browser tests use.

Usage: python3 -IB pages.py CLONE RUNS_TSV NEW_WORKTREE. CLONE must have the runs' commits, which `report` fetches.
"""
import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys

clone, runs, tree = map(Path, sys.argv[1:])
TESTS = ("tests/browser", "playwright.config.mjs", "package.json", "package-lock.json", ".github/workflows/verify.yml")
seen = {}


def run(*args, cwd=tree):
    return subprocess.run(args, cwd=cwd, capture_output=True, check=True).stdout


def inputs(commit):
    if commit not in seen:
        run("git", "checkout", "-q", "--detach", commit)
        # A new target directory each time, so nothing carries over from the last build.
        shutil.rmtree(tree / "target", ignore_errors=True)
        run("python3", "editor/build.py")
        seen[commit] = (hashlib.sha256((tree / "target/Passage Workshop.html").read_bytes()).hexdigest(),
                        hashlib.sha256(run("git", "ls-tree", "-r", commit, "--", *TESTS)).hexdigest())
    return seen[commit]


run("git", "worktree", "add", "-q", "--detach", str(tree.resolve()), "HEAD", cwd=clone)
for row in csv.DictReader(runs.open(), delimiter="\t"):
    if row["prediction"] == "would skip":
        base, tested = inputs(row["base"]), inputs(row["sha"])
        print(json.dumps({"run": int(row["id"]), "base": row["base"], "tested": row["sha"], "page_base": base[0],
                          "page_tested": tested[0], "same_page": base[0] == tested[0],
                          "same_tests": base[1] == tested[1]}), flush=True)
