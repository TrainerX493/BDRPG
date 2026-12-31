"""Make each change of breaks.json in the game's code, alone, and say what notices it.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Each line is `LAW | NAME | WHAT`: the law that it goes against, `-` where the laws say nothing, and what
the tests of crates/editor-model/tests/nothing_lost say first. `model:` is the comparison with the
model's answers, which comes before the test checks anything else after a step. `test:` is something
else that the test checks, `game:` a panic in the game's own code, and `by hand:` one of the three
short tests beside the histories. Finished names in RESULTS.txt are skipped. RUN can hold a command to
put before cargo."""
import json
import os
import re
import subprocess
import sys

TEST = "cargo test --locked --offline -p editor-model --test mixed_map_histories nothing_lost --no-fail-fast".split()
PANIC = re.compile(r"thread '(.*)' .*panicked at (\S+):\n(.*)\n")
STEP = re.compile(r"^seed (\d+), step (\d+), (.*)", re.M)
KINDS = ["model", "test", "game", "by hand"]
spec, results, *only = sys.argv[1:]
done = set()
if os.path.exists(results):
    done = {line.split(" | ")[1] for line in open(results)}


def first(out):
    said = []
    for panic in PANIC.finditer(out):
        thread, where, what = panic.groups()
        what = re.sub("assertion `left == right` failed: ", "", what.strip())
        if what.startswith("see the panic above"):
            continue
        kind = "test" if "nothing_lost" in where else "game"
        if what.endswith("by the model"):
            kind = "model"
        step = STEP.search(out, panic.end())
        by_hand = re.search("a_floor_that|a_fill_adds|the_games_numbers", thread)
        if by_hand:
            kind, step = "by hand", None
            what = thread.split("::")[-1]
        after = f" (history {step[1]}, step {step[2]}, {step[3][:50]})" if step else ""
        said.append((KINDS.index(kind), f"{kind}: {what[:150]}{after}"))
    said.sort(key=lambda one: one[0])
    return said[0][1] if said else "nothing"


for change in json.load(open(spec)):
    name = change["name"]
    if name in done or (only and name not in only):
        continue
    before = {path: open(path).read() for path, _, _ in change["edits"]}
    after = dict(before)
    for path, old, new in change["edits"]:
        assert after[path].count(old) == 1, name
        after[path] = after[path].replace(old, new)
    try:
        for path, text in after.items():
            open(path, "w").write(text)
        run = subprocess.run(os.environ.get("RUN", "").split() + TEST, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=1800)
    finally:
        for path, text in before.items():
            open(path, "w").write(text)
    if "could not compile" in run.stdout:
        print(name, "DOESN'T COMPILE\n", run.stdout[-2500:], flush=True)
        continue
    what = first(run.stdout)
    if run.returncode and what == "nothing":
        what = "something else: " + run.stdout[-300:].replace("\n", " / ")
    line = f"{change['law']} | {name} | {what}"
    with open(results, "a") as file:
        file.write(line + "\n")
    print(line, flush=True)
