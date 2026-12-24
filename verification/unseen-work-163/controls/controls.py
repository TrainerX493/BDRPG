#!/usr/bin/env python3
"""Show that the laws are false for broken models, and that they can't be weakened unnoticed.

    python3 -I controls.py BEND models|verdict|definitions

BEND is the pinned bend.

models: each case below edits subject.bend. Its refutation, the .bend file of the same name,
derives Empty from the statement of one law through a written-out history. It must check
against the broken model and must not check against the real one. `verdict` also has the
pinned kernel check each refutation (Lean on PATH).

definitions: each entry of WEAKER and TAMER edits a definition that a law uses, so that the law
would say less. The unchanged proof, supporting results or examples must refuse it.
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


RIGHT = "    Pair({Some{M.content_of(file)} == written(press(history, e), e) : Maybe<&2, M.Content>},\n"
LOOKED = "Pair({looked == Some{version} : Maybe<&2, M.Version>}, {meddled == True{} : Bool})"

# Changes that would make a law say less, in statements.bend. name: (what it would say, edits)
WEAKER = {
    "Respects.by": ("of no editor",
        [("    case Some{e}:\n      Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder))",
          "    case Some{_}:\n      Unit")]),
    "Rule": ("of no step that doesn't say Saved",
        [("    case _:\n      Untouched(history, folder, now)\n\n# Outside", "    case _:\n      Unit\n\n# Outside")]),
    "Rule, other folders": ("of no other folder when one is saved",
        [("SavedRight(history, e, path, folder, file, now),\n        Untouched(history, folder, now))",
          "SavedRight(history, e, path, folder, file, now),\n        Unit)")]),
    "SavedRight, file": ("not of the file being there",
        [("  Pair({M.file_of(now) == Some{file} : Maybe<&2, M.Manifest>},\n", "  Pair(Unit,\n")]),
    "SavedRight, work": ("not of whose work the file holds", [(RIGHT, "    Pair(Unit,\n")]),
    "MetOne": ("as if no goal were needed",
        [("    case Nil{}:\n      Empty\n    case Con{goal, rest}:", "    case Nil{}:\n      Unit\n    case Con{goal, rest}:")]),
    "Met, place": ("not of the place that the button named", [("Pair({place == path : Nat},", "Pair(Unit,")]),
    "Met, folder": ("not of the folder that the path led to",
        [("Pair({M.at(last(history, e), path) == Some{folder} : Maybe<&2, Nat>},", "Pair(Unit,")]),
    "Replaced, nothing": ("as if a save that may replace nothing may replace anything",
        [("    case Some{_} None{}:\n      Empty", "    case Some{_} None{}:\n      Unit")]),
    "Replaced, exception": ("as if any version were an exception", [(LOOKED, "Unit")]),
    "Replaced, looked": ("of an exception that needs no good last look",
        [(LOOKED, "{meddled == True{} : Bool}")]),
    "Copied": ("as if an unreadable file needed no copy",
        [("      Holds(M.Damaged{bytes}, copies)", "      Unit")]),
    "Holds": ("as if any copy would do",
        [("      Or({first == content : M.Content}, Holds(content, rest))", "      Unit")]),
    "meddled, start": ("as if an outside program had always just been there",
        [("def meddled(history: List<&2, M.Step>, +e: Nat, +folder: Nat) -> Bool:\n  match history:\n    case Nil{}:\n      False{}",
          "def meddled(history: List<&2, M.Step>, +e: Nat, +folder: Nat) -> Bool:\n  match history:\n    case Nil{}:\n      True{}"),
         ("Bool.pick(Bool, acted(step, before, e), False{},", "Bool.pick(Bool, acted(step, before, e), True{},")]),
    "meddled, reset": ("as if one change by an outside program excused every later save",
        [("Bool.pick(Bool, acted(step, before, e), False{},",
          "Bool.pick(Bool, acted(step, before, e), meddled(before, e, folder),")]),
    "goals, New": ("as if New may replace the open project",
        [("    case Some{Pressed{M.New{path}, _}}:\n      [Goal{path, None{}}]",
          "    case Some{Pressed{M.New{path}, before}}:\n      Goal{path, None{}} <> own(project(before, e))")]),
    "goals, Save As": ("as if Save As may count a question without a Yes",
        [("    case Some{Pressed{M.SaveAs{path}, before}}:\n      Goal{path, None{}} <> own(project(before, e))",
          "    case Some{Pressed{M.SaveAs{path}, +before}}:\n      Goal{path, None{}} <> List.append(&2, Goal, agreed(screen(before, e)), own(project(before, e)))")]),
    "project": ("as if a question opened the project it is about",
        [("    case True{} M.Editing{work}:\n      edited(earlier, work)",
          "    case True{} M.Asks{path, Some{version}}:\n      held(path, version)\n    case True{} M.Editing{work}:\n      edited(earlier, work)")]),
    "Quiet": ("of no history at all, as its premise can't hold",
        [("  @x: Nat -> {saving(screen(history, x)) == False{} : Bool}", "  Empty")]),
    "aim, Save": ("not of Save",
        [("    case M.Save{} Some{M.Held{path, version, _}}:\n      Some{Goal{path, Some{version}}}",
          "    case M.Save{} Some{M.Held{path, version, _}}:\n      None{}")]),
    "Went, screen": ("not of the editor saying Saved",
        [("Pair({screen(history, e) == M.Saved{path, version} : M.Screen},", "Pair(Unit,")]),
    "Went, disk": ("not of the file being there",
        [("    Pair({M.look(M.run(history), path) == Some{version} : Maybe<&2, M.Version>},\n", "    Pair(Unit,\n")]),
    "Went, work": ("not of what the file holds",
        [("      {work_of(held(path, version)) == work : Maybe<&2, M.Content>})))", "      Unit)))")]),
}


# The same in subject.bend: a world in which less can go wrong.
TAMER = {
    "Rewrite": ("only of outside programs that never change a file",
        [("World{names(w), Entry{f, Folder{file, lock_of(now), kept_of(now)}, folders(w)}, editors(w)}",
          "World{names(w), Entry{f, Folder{file_of(now), lock_of(now), kept_of(now)}, folders(w)}, editors(w)}")]),
    "Repoint": ("only of folders that never move",
        [("      World{Entry{path, place, names(w)}, folders(w), editors(w)}", "      w")]),
    "Crash": ("only of crashes that keep the lock and the save",
        [("      Effect{Editor{None{}, Idle{}}, let_go(w, phase), Gone{}}\n",
          "      nothing(Editor{None{}, phase})\n")]),
    "version_in": ("as if every folder were empty",
        [("    case Some{file}:\n      Some{Version{f, file}}", "    case Some{file}:\n      None{}")]),
    "own": ("as if every folder were the open project's own",
        [("      same_place(at(w, path), at(w, home))", "      True{}")]),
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


def place(out):
    found = re.search(r"Location: (\S+)", out)
    return found.group(1) if found else out.splitlines()[1] if out.count("\n") else out


def fill(scratch, sources, texts):
    folder = pathlib.Path(tempfile.mkdtemp(dir=scratch))
    for source in sources:
        (folder / source.name).write_bytes(source.read_bytes())
    for name, text in texts.items():
        (folder / f"{name}.bend").write_text(text)
    return folder


def refutes(bend, scratch, name, subject, statements, *flags):
    """Whether this case's refutation checks against this model and these definitions."""
    sources = [PACKAGE / "facts.bend", HERE / "refute.bend", HERE / f"{name}.bend"]
    folder = fill(scratch, sources, {"subject": subject, "statements": without_laws(statements)})
    return check(bend, folder, name, *flags)


def main():
    if len(sys.argv) != 3 or sys.argv[2] not in ("models", "definitions", "verdict"):
        sys.exit(__doc__)
    bend, part = sys.argv[1:]
    names = {path.stem for path in HERE.glob("*.bend")} - {"refute", "law_is"}
    if names != set(CASES):
        sys.exit(f"cases and files differ: {sorted(names ^ set(CASES))}")
    package = sorted(PACKAGE.glob("*.bend"))
    subject = (PACKAGE / "subject.bend").read_text()
    statements = (PACKAGE / "statements.bend").read_text()
    failed = []

    def report(name, good, line, out):
        print(f"{'ok ' if good else 'BAD'} {line}", flush=True)
        if not good:
            failed.append(name)
            print(out)

    with tempfile.TemporaryDirectory() as scratch:
        if part != "definitions":
            good, out = check(bend, fill(scratch, [*package, HERE / "refute.bend", HERE / "law_is.bend"], {}), "law_is")
            report("law_is", good, "the refuted claims are the two laws (law_is)", out)
            flags = ["--verdict"] if part == "verdict" else []
            for name, (law, what, edits) in CASES.items():
                broken, out = refutes(bend, scratch, name, edited(subject, edits), statements, *flags)
                real, _ = refutes(bend, scratch, name, subject, statements)
                report(name, broken and not real, f"law {law} is false when {what} ({name})",
                    "it also checks against the real model" if broken else out)
        else:
            for file, text, cases in ("statements", statements, WEAKER), ("subject", subject, TAMER):
                for name, (what, edits) in cases.items():
                    folder = fill(scratch, package, {file: edited(text, edits)})
                    refused = []
                    for entry in "proof", "supporting", "examples":
                        good, out = check(bend, folder, entry)
                        if not good:
                            refused.append((entry, place(out)))
                    where = sorted({at for _, at in refused})
                    report(name, bool(refused), f"{file}.bend, {name}: a law would speak {what}. "
                        f"Refused at {', '.join(where)}.", "nothing refuses it")
    sys.exit(f"failed: {failed}" if failed else 0)


if __name__ == "__main__":
    main()
