"""Make each change of a breaks file in the game's code, alone, and list the tests that fail.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Each line is `NAME | TESTS | TEST at FILE:LINE: MESSAGE`, for the new tests first. Finished names in
RESULTS.txt are skipped. A file that starts with desktop/ runs the desktop's tests, any other the
main workspace's. RUN can hold a command to put before cargo."""
import json
import os
import re
import subprocess
import sys

NEW = re.compile("bend_histories|mixed_edits_on_several|a_batch_equals|wall_height::routed")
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
    command = os.environ.get("RUN", "").split()
    command += "cargo test --workspace --locked --offline --no-fail-fast".split()
    open(path, "w").write(source.replace(change["old"], change["new"]))
    try:
        run = subprocess.run(
            command, cwd="desktop" if path.startswith("desktop/") else ".",
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=1800,
        )
    finally:
        open(path, "w").write(source)
    out = run.stdout
    if "could not compile" in out:
        print(name, "DOESN'T COMPILE\n", out[-3000:], flush=True)
        continue
    failed = sorted(set(re.findall(r"^test (\S+)(?: - should panic)? \.\.\. FAILED", out, re.M)))
    # A test that aborts leaves no line of its own.
    assert bool(failed) == (run.returncode != 0), (name, out[-3000:])
    said = {}
    for test, text in re.findall(r"^---- (\S+) stdout ----\n(.*?)(?=^---- |^failures:$)", out, re.M | re.S):
        panics = re.search(r"panicked at (\S+?):\d+:\n(.*)", text)
        said[test] = f"{panics[1]}: {panics[2].strip()[:160]}" if panics else ""
    failed.sort(key=lambda test: not NEW.search(test))
    new = [test for test in failed if NEW.search(test)]
    listed = [f"{test.split('::')[-1]} at {said.get(test, '')}" for test in new]
    others = [test.split("::")[-1] for test in failed[len(new):]]
    listed += [f"{len(others)} others: {' '.join(others[:4])}"] if others else []
    with open(results, "a") as file:
        file.write(f"{name} | {len(failed)} | {' | '.join(listed) or 'none'}\n")
    print(name, len(new), len(others), flush=True)
