"""Make each change of breaks.json in the game's code, alone, and list the tests that fail.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Finished names in RESULTS.txt are skipped."""
import json
import os
import re
import subprocess
import sys

spec, results, *only = sys.argv[1:]
done = set()
if os.path.exists(results):
    done = {line.split(" | ")[0] for line in open(results)}
for change in json.load(open(spec)):
    name, path = change["name"], change["file"]
    if name in done or (only and name not in only):
        continue
    source = open(path).read()
    assert source.count(change["old"]) == 1, name
    open(path, "w").write(source.replace(change["old"], change["new"]))
    try:
        run = subprocess.run(
            "cargo test --workspace --locked --offline --no-fail-fast".split(),
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=900,
        )
    finally:
        open(path, "w").write(source)
    if "could not compile" in run.stdout:
        failed = ["DOESN'T COMPILE"]
    else:
        failed = sorted(set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED", run.stdout, re.M)))
        failed = [test.split("::")[-1] for test in failed]
        # A test that aborts leaves no line of its own.
        assert bool(failed) == (run.returncode != 0), (name, run.stdout[-2000:])
    with open(results, "a") as out:
        more = [f"and {len(failed) - 8} more"] if len(failed) > 8 else []
        listed = " ".join(failed[:8] + more) or "none"
        out.write(f"{name} | {change['law']} | {len(failed)} | {listed}\n")
    print(name, len(failed), flush=True)
