"""Make each change of breaks.json in the game's code, alone, and say which tests notice it.

usage, from the root of a disposable copy: python3 -I breaks.py breaks.json RESULTS.txt [NAME...]
Each line is `PART | NAME | TESTS | HISTORIES`. The part is the one of the rule. TESTS are the tests of
single cases that fail, by their files. HISTORIES are those of mixed_map_histories.rs: `mixed` compares
with the reference alone, `MH1` and `ID1` with the models of those laws too. Finished names in
RESULTS.txt are skipped."""
import json
import os
import re
import subprocess
import sys

HISTORIES = {
    "mixed_edits_on_several_maps_follow_the_rules_at_every_step": "mixed",
    "map_work::every_map_keeps_what_the_model_says": "MH1",
    "given_numbers::numbers_in_the_editor_are_those_of_the_model": "ID1",
}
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
    test = "cargo test --locked --offline --no-fail-fast -p editor-model".split()
    if any(path.startswith("src/") for path in after):
        test += ["-p", "bdrpg"]
    try:
        for path, text in after.items():
            open(path, "w").write(text)
        run = subprocess.run(test, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=1800)
    finally:
        for path, text in before.items():
            open(path, "w").write(text)
    if "could not compile" in run.stdout:
        print(name, "DOESN'T COMPILE\n", run.stdout[-3000:], flush=True)
        continue
    cases, histories, file = {}, [], ""
    for line in run.stdout.splitlines():
        if running := re.match(r"\s+Running (?:unittests )?(\S+)", line):
            file = os.path.basename(running[1])
        if failed := re.match(r"test (\S+) \.\.\. FAILED", line):
            if failed[1] in HISTORIES:
                histories.append(HISTORIES[failed[1]])
            else:
                cases[file] = cases.get(file, 0) + 1
    tests = ", ".join(f"{count} in {file}" for file, count in cases.items()) or "nothing"
    line = f"{change['part']} | {name} | {tests} | {', '.join(histories) or 'nothing'}"
    with open(results, "a") as file:
        file.write(line + "\n")
    print(line, flush=True)
