# Re-run every command in fixture-reports.txt and compare its output and exit status.
#   python3 -I check-fixture-reports.py REPO ABBEY EDITED MISSING
# ABBEY is a fresh `cargo run --example demo_project -- ABBEY`. EDITED is a fresh
# `cargo run --example walk -- create EDITED`; this script applies edit_reachability_project
# from REPO's tools/verify.sh to it, as the file's header describes. MISSING must not exist.
# Paths may hold spaces, and one may start with another. Only the placeholders in a command's
# own arguments are put back into its expected output, so the actual output is compared as it
# was printed. It exits 1 if any command's output or exit status differs.
import os, re, shlex, subprocess, sys
repo, abbey, edited, missing = sys.argv[1:5]
verify = open(os.path.join(repo, "tools/verify.sh")).read()
start = verify.index("edit_reachability_project() {")
function = verify[start:verify.index("\n}\n", start) + 3]


def edit(start_one):
    script = function + 'edit_reachability_project "$1" "$2"\n'
    subprocess.run(["bash", "-c", script, "edit", os.path.join(edited, "project.json"), start_one],
                   check=True)


edit("10")
text = open(os.path.join(repo, "docs/reviews/evidence/2026-12-14-reachability/fixture-reports.txt")).read()
blocks = [b for b in text.split("\n\n") if b.startswith("$ ") or b.startswith("# EDITED again")]
env = dict(os.environ, CARGO_BUILD_JOBS="2")
bad = 0
for block in blocks:
    if block.startswith("# EDITED again"):
        edit("none")
        print("edited again: map 1 Start removed")
        continue
    lines = block.splitlines()
    cmd = lines[0][2:]
    expected = "\n".join(lines[1:])
    paths = {"ABBEY": abbey, "EDITED": edited, "MISSING": missing}
    words = shlex.split(cmd)
    argv = [paths.get(word, word) for word in words]
    used = [word for word in words if word in paths]
    want = expected
    for word in used:
        want = re.sub(rf"\b{word}\b", lambda m, w=word: paths[w], want)
    r = subprocess.run(argv, cwd=repo, env=env, capture_output=True, text=True)
    out = (r.stdout + r.stderr).rstrip("\n")
    got = (out + "\n" if out else "") + f"exit {r.returncode}"
    ok = got == want
    bad += not ok
    print(("same " if ok else "DIFF ") + cmd)
    if not ok:
        print("--- expected\n" + want + "\n--- got\n" + got)
print(f"{sum(b.startswith(chr(36)) for b in blocks)} commands, {bad} differ")
sys.exit(1 if bad else 0)
