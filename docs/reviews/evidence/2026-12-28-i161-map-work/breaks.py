"""Make each change of a breaks file in the game's code, alone, and say what notices it: the test with
the model of MH1, or for breaks-desktop.json the desktop test of the removal question.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Each line is `POINT | NAME | WHAT WAS SAID`. The point is the one on the law page. The comparison with
the model comes first in each step, before the test's own reference is heard, so `model:` is what the
model's answers alone notice, and `reference:` what only the other checks do. For the desktop there is
no model, and `test:` is what the test says. Finished names in RESULTS.txt are skipped. RUN can hold a
command to put before cargo."""
import json
import os
import re
import subprocess
import sys

TEST = "cargo test --locked --offline -p editor-model --test mixed_map_histories every_map_keeps".split()
DESKTOP = "cargo test --locked --offline no_escape_and_a_click_outside".split()
MODEL = re.compile("by the model$|^Undo and Redo on map|the open map$|: (an Undo|a Redo) (is missing|too many)$")
spec, results, *only = sys.argv[1:]
done = set()
if os.path.exists(results):
    done = {line.split(" | ")[1] for line in open(results)}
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
        desktop = all(path.startswith("desktop/") for path in before)
        run = subprocess.run(os.environ.get("RUN", "").split() + (DESKTOP if desktop else TEST),
            cwd="desktop" if desktop else ".", stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=1800)
    finally:
        for path, text in before.items():
            open(path, "w").write(text)
    out = run.stdout
    if "could not compile" in out:
        print(name, "DOESN'T COMPILE\n", out[-3000:], flush=True)
        continue
    said = [(m.start(), re.sub("assertion `left == right` failed: ", "", m[1].strip()))
        for m in re.finditer(r"panicked at \S+:\n(.*)", out)]
    model = [one for one in said if MODEL.search(one[1])]
    # Each history names itself when it fails, after what it says.
    first = (model or said or [(0, "")])[0]
    seed = re.search(r"^(seed \d+, step \d+), (.*)$", out[first[0]:], re.M)
    where = f" ({seed[1]}, {seed[2][:60]})" if seed else " (at the start)"
    if model:
        line = f"model: {first[1]}{where}"
    elif run.returncode:
        line = f"test: {first[1]}" if desktop else f"reference: {first[1][:160] or out[-300:]}{where}"
    else:
        line = "nothing"
    with open(results, "a") as file:
        file.write(f"{change['point']} | {name} | {line}\n")
    print(name, "|", line, flush=True)
