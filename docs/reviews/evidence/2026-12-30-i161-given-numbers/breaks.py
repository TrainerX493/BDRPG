"""Make each change of breaks.json in the game's code, alone, and say what notices it.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Each line is `LAW | NAME | EDITOR | REQUESTS`: the law that it goes against, and what each of the two
tests of crates/editor-model/tests/given_numbers says first. After each step the comparison with the
model comes before anything else is heard, so `model:` is what the model's answers alone notice, and
`reference:` what only the test's own reference does. Finished names in RESULTS.txt are skipped. RUN
can hold a command to put before cargo."""
import json
import os
import re
import subprocess
import sys

TEST = "cargo test --locked --offline -p editor-model --test mixed_map_histories numbers_ --no-fail-fast".split()
MODEL = re.compile("by the model$|is there twice$|which nobody drew$")
spec, results, *only = sys.argv[1:]
done = set()
if os.path.exists(results):
    done = {line.split(" | ")[1] for line in open(results)}


def first(out, editor):
    """What one of the tests says first: the histories of the editor have the higher seeds."""
    said = []
    for panic in re.finditer(r"panicked at \S+:\n(.*)\n(?:note: .*\n)?(?:\s+left: .*\n\s+right: .*\n)?(?:note: .*\n)?seed (\d+), step (\d+), (.*)", out):
        what, seed, step, command = panic.groups()
        if (int(seed) > 1000) == editor:
            what = re.sub("assertion `left == right` failed: ", "", what.strip())
            said.append(("model" if MODEL.search(what) else "reference", what[:170], f"seed {seed}, step {step}, {command[:60]}"))
    said.sort(key=lambda one: one[0])
    return "{}: {} ({})".format(*said[0]) if said else "nothing"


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
    out = run.stdout
    if "could not compile" in out:
        print(name, "DOESN'T COMPILE\n", out[-3000:], flush=True)
        continue
    editor, requests = (first(out, which) for which in (True, False))
    if run.returncode and editor == requests == "nothing":
        editor = requests = "something else: " + " / ".join(re.findall(r"panicked at \S+:\n(.*)", out))[:200]
    line = f"{change['law']} | {name} | {editor} | {requests}"
    with open(results, "a") as file:
        file.write(line + "\n")
    print(line, flush=True)
