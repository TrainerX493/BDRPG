"""Break the Strata example in one way at a time and check that tests/strata_project_route.rs fails.

Usage: python3 mutate.py WORKTREE   (a clean disposable checkout; each change is undone)
"""
import re, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1]).resolve()
source = root / "examples/strata_project.rs"
original = source.read_text()
MUTATIONS = {
    "the middle tile isn't smooth": ("            Edit::SetSmoothUphill(middle, true),\n", ""),
    "the foot isn't smooth": ("            Edit::SetSmoothUphill(foot, true),\n", ""),
    "the middle tile is one level too high": ("Cell::new(13, 9, -2)", "Cell::new(13, 9, -1)"),
    "one old stair record stays": ("            Edit::RemoveTransition(TransitionId(2)),\n", ""),
    "the Annex is left out": ('''    project
        .add_map("Survey Annex".into(), strata::annex())
        .map_err(CreateError::NotCreated)?;
''', ""),
    "the Gallery is a copy of the old Cistern": ('"B1F Gallery".into(), strata::b1f()', '"B1F Gallery".into(), strata::b2f()'),
    "an existing folder is accepted": ("        .create_graded_copy(directory)\n", "        .create_graded_copy(&if directory.exists() { directory.join(\"new\") } else { directory.into() })\n"),
}


def test():
    done = subprocess.run(["cargo", "test", "--locked", "--offline", "--test", "strata_project_route"],
                          cwd=root, capture_output=True, text=True)
    text = done.stdout + done.stderr
    if "test result:" not in text:
        sys.exit(f"the tests didn't run:\n{text[-3000:]}")
    return done.returncode, re.findall(r"^test (\S+) \.\.\. FAILED", text, re.M)


try:
    code, failed = test()
    print("unchanged:", "passes" if code == 0 else f"FAILS {failed}")
    caught = code == 0
    for name, (old, new) in MUTATIONS.items():
        if original.count(old) != 1:
            sys.exit(f"{name}: the text to change isn't there exactly once")
        source.write_text(original.replace(old, new))
        code, failed = test()
        caught &= code != 0
        print(f"{name}: {'caught by ' + ', '.join(failed) if code else 'NOT CAUGHT'}")
finally:
    source.write_text(original)
sys.exit(not caught)
