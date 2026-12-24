#!/usr/bin/env python3
"""Break the model in one way at a time and show that a law is false for it.

    python3 -I controls.py BEND [--verdict]

Each case below edits subject.bend. Its refutation (the .bend file of the same name) then
derives Empty from the statement of one law, through a written-out history. It must check
against the broken model and must not check against the real one. BEND is the pinned bend.
With --verdict the pinned kernel checks each refutation too (LEAN on PATH, a few minutes).
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
PACKAGE = HERE.parent

LOCKED = """    case Some{_}:
      stop(project, Untouched{})
"""
TAKEN = """    case Some{_}:
      Effect{Editor{project, Checking{job, f}}, Changed{f, Folder{file_of(now), Some{e}, kept_of(now)}},
        Saving{}}
"""
KEPT = "Changed{f, Folder{file_of(now), lock_of(now), copied(expect, kept_of(now))}}, Saving{}}"
COMPARED = "same_found(inside(w, f), expect))"
WRITTEN = "Changed{f, Folder{Some{file}, None{}, kept_of(now)}}, Saved{path, version}}"
SAME_BYTES = """def same_bytes(a: Maybe<&2, Version>, b: Maybe<&2, Version>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{Version{f, Manifest{_, x}}} Some{Version{g, Manifest{_, y}}}:
      Bool.and(Nat.is_eq(f, g), same_content(x, y))
    case _ _:
      False{}

"""
SAME_NUMBER = SAME_BYTES.replace("same_bytes", "same_number").replace(
    "Manifest{_, x}", "Manifest{x, _}").replace("Manifest{_, y}", "Manifest{y, _}").replace(
    "same_content(x, y)", "Nat.is_eq(x, y)")
UNCHANGED = "# The path still leads to the locked folder, and that holds"

# name: (law, what is wrong, edits)
CASES = {
    "no_lock": (1, "a busy folder is taken anyway", [(LOCKED, TAKEN)]),
    "lock_let_go_early": (1, "the lock is given up before the second look",
        [(KEPT, KEPT.replace("lock_of(now)", "None{}"))]),
    "no_second_look": (1, "the second look is left out",
        [("Effect{Editor{project, Rechecking{job, f}},", "Effect{Editor{project, Renaming{job, f}},")]),
    "name_only": (1, "it only looks whether the path still leads to the folder",
        [("Bool.and(leads_to(at(w, path), f), " + COMPARED, "leads_to(at(w, path), f)")]),
    "bytes_only": (1, "it compares the bytes and not the file",
        [(COMPARED, "same_bytes(inside(w, f), expect))"), (UNCHANGED, SAME_BYTES + UNCHANGED)]),
    "file_only": (1, "it compares the file and not the bytes",
        [(COMPARED, "same_number(inside(w, f), expect))"), (UNCHANGED, SAME_NUMBER + UNCHANGED)]),
    "no_question": (1, "Save As replaces a project without asking",
        [("    case False{} Some{version} _:\n      ask(Some{version}, Some{held}, path)\n",
          "    case False{} Some{version} Held{_, _, work}:\n"
          "      begin(Some{held}, Placing{Job{Some{path}, path, Some{version}, work}})\n")]),
    "yes_to_anything": (1, "a Yes counts for whatever is there by then, as before #352",
        [("    case Some{f} _:\n      begin(project, Locking{job, f})\n",
          "    case Some{+f} Job{Some{again}, path, _, work}:\n"
          "      begin(project, Locking{Job{Some{again}, path, inside(w, f), work}, f})\n"
          "    case Some{f} _:\n      begin(project, Locking{job, f})\n")]),
    "new_over_anything": (1, "New replaces a project that is there",
        [("begin(project, Entering{Job{None{}, path, None{}, blank()}})",
          "begin(project, Entering{Job{None{}, path, look(w, path), blank()}})")]),
    "plain_rename": (1, "the rename replaces a file that appeared where nothing was",
        [("    case Job{again, _, None{}, _} Some{_}:\n"
          "      refuse(again, project, Changed{f, unlocked(now)})\n", "")]),
    "no_copy": (1, "no copy of an unreadable file is kept",
        [(KEPT, KEPT.replace("copied(expect, kept_of(now))", "kept_of(now)"))]),
    "late_copy": (1, "the copy holds what is there while it is made, not what was agreed",
        [(KEPT, KEPT.replace("copied(expect,", "copied(version_in(f, file_of(now)),"))]),
    "nothing_written": (1, "it says Saved and writes nothing",
        [(WRITTEN, WRITTEN.replace("Folder{Some{file},", "Folder{file_of(now),"))]),
    "other_work": (1, "it writes an empty project instead of the work",
        [("+file = {Manifest{id, work} : Manifest}", "+file = {Manifest{id, blank()} : Manifest}")]),
    "wrong_folder": (1, "it writes into another folder",
        [(WRITTEN, WRITTEN.replace("Changed{f,", "Changed{1n+f,"))]),
    "always_refuse": (2, "Save always stops",
        [("    case Save{} Some{+held}:\n      save(None{}, held)\n",
          "    case Save{} Some{+held}:\n      stop(Some{held}, Untouched{})\n")]),
    "crash_keeps_lock": (2, "a crash leaves the folder locked",
        [("      Effect{Editor{None{}, Idle{}}, let_go(w, phase), Gone{}}\n",
          "      Effect{Editor{None{}, Idle{}}, Untouched{}, Gone{}}\n")]),
}


def without_laws(text):
    """statements.bend with its definitions only, so that nothing is left open."""
    return re.sub(r"(?m)^law .*\n(?:  .*\n)*", "", text)


def edited(text, edits):
    for old, new in edits:
        if text.count(old) != 1:
            sys.exit(f"{text.count(old)} places, not 1, for this edit:\n{old}")
        text = text.replace(old, new)
    return text


def check(bend, folder, name, *flags):
    run = subprocess.run([bend, f"{name}.bend", *(flags or ["--check-only"])], cwd=folder,
        capture_output=True, text=True, env={**os.environ, "BEND_NO_TELEMETRY": "1"})
    out = run.stdout + run.stderr
    return run.returncode == 0 and out.startswith("ALL PROOFS CHECK"), out


def main():
    if len(sys.argv) < 2 or sys.argv[2:] not in ([], ["--verdict"]):
        sys.exit(__doc__)
    bend, flags = sys.argv[1], sys.argv[2:]
    names = {path.stem for path in HERE.glob("*.bend")} - {"refute", "law_is"}
    if names != set(CASES):
        sys.exit(f"cases and files differ: {sorted(names ^ set(CASES))}")
    subject = (PACKAGE / "subject.bend").read_text()
    statements = without_laws((PACKAGE / "statements.bend").read_text())
    failed = []
    with tempfile.TemporaryDirectory() as scratch:
        # law_is.bend: what the refutations refute are the laws themselves.
        folder = pathlib.Path(tempfile.mkdtemp(dir=scratch))
        for source in [*PACKAGE.glob("*.bend"), HERE / "refute.bend", HERE / "law_is.bend"]:
            (folder / source.name).write_bytes(source.read_bytes())
        good, out = check(bend, folder, "law_is")
        print(f"{'ok ' if good else 'BAD'} the refuted claims are the two laws (law_is)")
        if not good:
            failed.append("law_is")
            print(out)
        for name, (law, what, edits) in CASES.items():
            results = []
            for model in edited(subject, edits), subject:
                folder = pathlib.Path(tempfile.mkdtemp(dir=scratch))
                (folder / "subject.bend").write_text(model)
                (folder / "statements.bend").write_text(statements)
                for source in PACKAGE / "facts.bend", HERE / "refute.bend", HERE / f"{name}.bend":
                    (folder / source.name).write_bytes(source.read_bytes())
                results.append(check(bend, folder, name, *(flags if model != subject else [])))
            (broken, out), (real, _) = results
            good = broken and not real
            print(f"{'ok ' if good else 'BAD'} law {law} is false when {what} ({name})")
            if not good:
                failed.append(name)
                print(out if not broken else "  the refutation also checks against the real model")
    sys.exit(f"failed: {failed}" if failed else 0)


if __name__ == "__main__":
    main()
