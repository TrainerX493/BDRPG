#!/usr/bin/env python3
"""Show that the laws are false for broken models, and that they can't be weakened unnoticed.

    python3 -IB controls.py BEND models|verdict|definitions

BEND is the pinned bend.

models: each case below edits subject.bend. Its refutation, the .bend file of the same name,
derives Empty from the statement of one law, or of one supporting result, through a written-out
history. It must check against the broken model and must not check against the real one.
`verdict` also has the pinned kernel check each refutation (Lean on PATH).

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

CHECKED = """    case False{} Job{again, _, _, _}:
      refuse(again, project, Changed{f, unlocked(now)})
"""
ASKED = "    case False{} Some{version} _:\n      ask(Some{version}, Some{held}, path)\n"

# name: (law, or a supporting result, what is wrong, edits)
CASES = {
    "no_lock": ("law 1", "a busy folder is taken anyway", [(LOCKED, TAKEN)]),
    "lock_let_go_early": ("law 1", "the lock is given up before the second look",
        [(KEPT, KEPT.replace("lock_of(now)", "None{}"))]),
    "no_second_look": ("law 1", "the second look is left out",
        [("Effect{Editor{project, Rechecking{job, f}},", "Effect{Editor{project, Renaming{job, f}},")]),
    "name_only": ("law 1", "it only looks whether the path still leads to the folder",
        [("Bool.and(leads_to(at(w, path), f), " + COMPARED, "leads_to(at(w, path), f)")]),
    "bytes_only": ("law 1", "it compares the bytes and not the file",
        [(COMPARED, "same_bytes(inside(w, f), expect))"), (UNCHANGED, SAME_BYTES + UNCHANGED)]),
    "file_only": ("law 1", "it compares the file and not the bytes",
        [(COMPARED, "same_number(inside(w, f), expect))"), (UNCHANGED, SAME_NUMBER + UNCHANGED)]),
    "no_question": ("law 1", "Save As replaces a project without asking",
        [(ASKED, "    case False{} Some{version} Held{_, _, work}:\n"
          "      begin(Some{held}, Placing{Job{Some{path}, path, Some{version}, work}})\n")]),
    "yes_to_anything": ("law 1", "a Yes counts for whatever is there by then, as before #352",
        [("    case Some{f} _:\n      begin(project, Locking{job, f})\n",
          "    case Some{+f} Job{Some{again}, path, _, work}:\n"
          "      begin(project, Locking{Job{Some{again}, path, inside(w, f), work}, f})\n"
          "    case Some{f} _:\n      begin(project, Locking{job, f})\n")]),
    "new_over_anything": ("law 1", "New replaces a project that is there",
        [("begin(project, Entering{Job{None{}, path, None{}, blank()}})",
          "begin(project, Entering{Job{None{}, path, look(w, path), blank()}})")]),
    "plain_rename": ("law 1", "the rename replaces a file that appeared where nothing was",
        [("    case Job{again, _, None{}, _} Some{_}:\n"
          "      refuse(again, project, Changed{f, unlocked(now)})\n", "")]),
    "no_copy": ("law 1", "no copy of an unreadable file is kept",
        [(KEPT, KEPT.replace("copied(expect, kept_of(now))", "kept_of(now)"))]),
    "late_copy": ("law 1", "the copy holds what is there while it is made, not what was agreed",
        [(KEPT, KEPT.replace("copied(expect,", "copied(version_in(f, file_of(now)),"))]),
    "nothing_written": ("law 1", "it says Saved and writes nothing",
        [(WRITTEN, WRITTEN.replace("Folder{Some{file},", "Folder{file_of(now),"))]),
    "other_work": ("law 1", "it writes an empty project instead of the work",
        [("+file = {Manifest{id, work} : Manifest}", "+file = {Manifest{id, blank()} : Manifest}")]),
    "wrong_folder": ("law 1", "it writes into another folder",
        [(WRITTEN, WRITTEN.replace("Changed{f,", "Changed{1n+f,"))]),
    "save_as_saves_home": ("law 1", "Save As over another project saves over the open one instead",
        [(ASKED, "    case False{} Some{_} _:\n      save(None{}, held)\n")]),
    "puts_folder_aside": ("law 1", "New at a project's path makes the path lead to a new folder",
        [("def enter(+w: World,", """def aside(there: Maybe<&2, Version>, new: Nat, job: Job, path: Nat, f: Nat, project: Maybe<&2, Held>) -> Effect:
  match there:
    case None{}:
      begin(project, Locking{job, f})
    case Some{_}:
      Effect{Editor{project, Entering{job}}, Named{path, new}, Saving{}}

def enter(+w: World,"""),
         ("    case Some{f} _:\n      begin(project, Locking{job, f})\n",
          "    case Some{+f} Job{_, path, None{}, _}:\n"
          "      aside(inside(w, f), unused(w), job, path, f, project)\n"
          "    case Some{f} _:\n      begin(project, Locking{job, f})\n")]),
    "forgets_copies": ("law 1", "a save throws away the copies that were there",
        [(KEPT, KEPT.replace("copied(expect, kept_of(now))", "copied(expect, Nil{})"))]),
    "copy_only_if_there": ("law 1", "the copy is made in the last step, if the file is still there",
        [(KEPT, KEPT.replace("copied(expect, kept_of(now))", "kept_of(now)")),
         ("    case Job{_, +path, _, +work} _:\n", "    case Job{_, +path, _, +work} there:\n"),
         (WRITTEN, WRITTEN.replace("kept_of(now)", "copied(version_in(f, there), kept_of(now))"))]),
    "older_project": ("law 1", "a Yes may replace a project from an earlier version, without a copy",
        [("    case Some{Version{_, Manifest{_, Barred{_}}}}:\n      stop(project, Untouched{})\n", "")]),
    "silent_after_look": ("law 1", "a step that shows nothing comes between the only look and the rename",
        [("Effect{Editor{project, Rechecking{job, f}},", "Effect{Editor{project, Renaming{job, f}},"),
         (KEPT, KEPT.replace("Saving{}}", "Same{}}"))]),
    "no_lock_touched": ("law 1", "a busy folder is taken anyway, and an outside program was there too",
        [(LOCKED, TAKEN)]),
    "always_refuse": ("law 2", "Save always stops",
        [("    case Save{} Some{+held}:\n      save(None{}, held)\n",
          "    case Save{} Some{+held}:\n      stop(Some{held}, Untouched{})\n")]),
    "crash_keeps_lock": ("law 2", "a crash leaves the folder locked",
        [("      Effect{Editor{None{}, Idle{}}, let_go(w, phase), Gone{}}\n",
          "      Effect{Editor{None{}, Idle{}}, Untouched{}, Gone{}}\n")]),
    "never_asks": ("result 4", "Save As over another project stops without a question",
        [(ASKED, "    case False{} Some{_} _:\n      stop(Some{held}, Untouched{})\n")]),
    "drops_the_edits": ("result 5", "a Save whose file changed opens that instead",
        [("def check(ok: Bool, next: Phase, job: Job, +f: Nat, now: Folder,", """def reload(found: Maybe<&2, Version>, +path: Nat, project: Maybe<&2, Held>, disk: Disk) -> Effect:
  match found:
    case Some{Version{+f, Manifest{+id, Project{+work}}}}:
      +version = {Version{f, Manifest{id, Project{work}}} : Version}
      Effect{Editor{Some{Held{path, version, Project{work}}}, Idle{}}, disk, Opened{path, version}}
    case _:
      stop(project, disk)

def check(ok: Bool, next: Phase, job: Job, +f: Nat, +now: Folder,"""),
         (CHECKED, "    case False{} Job{None{}, +path, _, _}:\n"
          "      reload(version_in(f, file_of(now)), path, project, Changed{f, unlocked(now)})\n"
          + CHECKED)]),
    "never_ends": ("result 6", "a Save whose file changed tries again for ever",
        [(CHECKED, "    case False{} Job{None{}, +path, expect, work}:\n"
          "      Effect{Editor{project, Entering{Job{None{}, path, expect, work}}}, Changed{f, unlocked(now)}, Saving{}}\n"
          + CHECKED)]),
    "no_does_nothing": ("result 7", "No leaves the question open",
        [("    case No{} project:\n      stop(project, Untouched{})\n",
          "    case No{} project:\n      nothing(Editor{project, Asking{path, found}})\n")]),
}


RIGHT = "    Pair({Some{M.content_of(file)} == written(press(history, e), e) : Maybe<&2, M.Content>},\n"
EXCUSED = """        Pair({M.inside(last(history, e), folder) == Some{version} : Maybe<&2, M.Version>},
          {slipped(history, e, old) == True{} : Bool}))"""
PUT = "M.same_version(M.Version{f, file}, version)"
NO_EDIT = """    case Some{M.Held{path, version, _}}:
      Some{M.Held{path, version, M.Project{work}}}"""

# Changes that would make a law say less, in statements.bend. name: (what it would say, edits)
WEAKER = {
    "who, Break": ("of no step that fails", [("    case M.Break{e}:\n      Some{e}", "    case M.Break{e}:\n      None{}")]),
    "who, Crash": ("of no crash", [("    case M.Crash{e}:\n      Some{e}", "    case M.Crash{e}:\n      None{}")]),
    "Respects.by": ("of no editor",
        [("    case Some{e}:\n      Pair(Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder)),\n"
          "        Pair(Stays(M.at(M.run(history), path), M.at(M.run(step <> history), path)),\n"
          "          Keeps(M.kept_of(M.folder(M.run(history), folder)),\n"
          "            M.kept_of(M.folder(M.run(step <> history), folder)))))", "    case Some{_}:\n      Unit")]),
    "Stays": ("as if an editor may take a path away from its folder",
        [("    case Some{f}:\n      {now == Some{f} : Maybe<&2, Nat>}", "    case Some{_}:\n      Unit")]),
    "Stays, somewhere": ("as if the path may lead to any other folder",
        [("    case Some{f}:\n      {now == Some{f} : Maybe<&2, Nat>}",
          "    case Some{_}:\n      Exists(Nat, g => {now == Some{g} : Maybe<&2, Nat>})")]),
    "Keeps": ("as if an editor may throw copies away",
        [("    {now == List.append(&2, M.Content, more, before) : List<&2, M.Content>})", "    {now == more : List<&2, M.Content>})")]),
    "Rule": ("of no step that doesn't say Saved",
        [("    case _:\n      Untouched(history, folder, now)\n\n# A path", "    case _:\n      Unit\n\n# A path")]),
    "Rule, other folders": ("of no other folder when one is saved",
        [("SavedRight(history, e, path, folder, file, now),\n        Untouched(history, folder, now))",
          "SavedRight(history, e, path, folder, file, now),\n        Unit)")]),
    "SavedRight, file": ("not of the file being there",
        [("  Pair({M.file_of(now) == Some{file} : Maybe<&2, M.Manifest>},\n", "  Pair(Unit,\n")]),
    "SavedRight, work": ("not of whose work the file holds", [(RIGHT, "    Pair(Unit,\n")]),
    "edited": ("as if a change by the user left the work as it was",
        [(NO_EDIT, "    case Some{M.Held{path, version, old}}:\n      Some{M.Held{path, version, old}}")]),
    "MetOne": ("as if no goal were needed",
        [("    case Nil{}:\n      Empty\n    case Con{goal, rest}:", "    case Nil{}:\n      Unit\n    case Con{goal, rest}:")]),
    "Met, place": ("not of the place that the button named", [("Pair({place == path : Nat},", "Pair(Unit,")]),
    "Met, folder": ("not of the folder that the path led to",
        [("Pair({M.at(last(history, e), path) == Some{folder} : Maybe<&2, Nat>},", "Pair(Unit,")]),
    "Met, copy": ("not of a copy", [("Pair(Copied(version, M.kept_of(now)),", "Pair(Unit,")]),
    "Met, copy of what is there": ("of no copy where the file is gone by then",
        [("# The save of editor `e` met this goal", "def if_there(old: Maybe<&2, M.Version>, version: Maybe<&2, M.Version>) -> Maybe<&2, M.Version>:\n"
          "  match old:\n    case None{}:\n      None{}\n    case Some{_}:\n      version\n\n# The save of editor `e` met this goal"),
         ("Pair(Copied(version, M.kept_of(now)),",
          "Pair(Copied(if_there(M.inside(M.run(history), folder), version), M.kept_of(now)),")]),
    "Replaced, nothing": ("as if a save that may replace nothing may replace anything",
        [("    case Some{_} None{}:\n      Empty", "    case Some{_} None{}:\n      Unit")]),
    "Replaced, exception": ("as if any version were an exception", [(EXCUSED, "        Unit)")]),
    "Replaced, looked": ("of an exception that needs no good last look",
        [(EXCUSED, "        {slipped(history, e, old) == True{} : Bool})")]),
    "Replaced, put": ("of an exception that needs no outside program",
        [(EXCUSED, "        {M.inside(last(history, e), folder) == Some{version} : Maybe<&2, M.Version>})")]),
    "Copied": ("as if an unreadable file needed no copy",
        [("      Holds(M.Damaged{bytes}, copies)", "      Unit")]),
    "Copied, earlier": ("as if a project from an earlier version needed no copy",
        [("      Holds(M.Barred{bytes}, copies)", "      Unit")]),
    "Copied, some": ("as if the copy may hold other bytes",
        [("      Holds(M.Damaged{bytes}, copies)", "      Exists(Nat, n => Holds(M.Damaged{n}, copies))")]),
    "Holds": ("as if any copy would do",
        [("      Or({first == content : M.Content}, Holds(content, rest))", "      Unit")]),
    "counts": ("as if only a step that shows something new ended the last instant",
        [("    case M.Choose{_, _}:\n      is_new(screen)\n    case _:\n      True{}", "    case _:\n      is_new(screen)")]),
    "puts, any file": ("as if one write by an outside program excused the loss of an editor's own",
        [("def puts(step", "def folder_of(version: M.Version) -> Nat:\n  match version:\n    case M.Version{f, _}:\n      f\n\ndef puts(step"),
         ("    case M.Rewrite{f, Some{file}}:\n      " + PUT, "    case M.Rewrite{f, Some{_}}:\n      Nat.is_eq(f, folder_of(version))")]),
    "puts, anywhere": ("as if a write in any folder were an excuse", [("    case M.Rewrite{f, Some{file}}:\n      " + PUT, "    case M.Rewrite{_, _}:\n      True{}")]),
    "puts, moved": ("as if a moved folder were an excuse",
        [(PUT, PUT + "\n    case M.Repoint{_, _}:\n      True{}")]),
    "slipped, start": ("as if an outside program had always just been there",
        [("def slipped(history: List<&2, M.Step>, +e: Nat, +version: M.Version) -> Bool:\n  match history:\n    case Nil{}:\n      False{}",
          "def slipped(history: List<&2, M.Step>, +e: Nat, +version: M.Version) -> Bool:\n  match history:\n    case Nil{}:\n      True{}"),
         ("Bool.pick(Bool, stepped(step, before, e), False{},", "Bool.pick(Bool, stepped(step, before, e), True{},")]),
    "slipped, reset": ("as if one change by an outside program excused every later save",
        [("Bool.pick(Bool, stepped(step, before, e), False{},",
          "Bool.pick(Bool, stepped(step, before, e), slipped(before, e, version),")]),
    "goals, New": ("as if New may replace the open project",
        [("    case Some{Pressed{M.New{path}, _}}:\n      [Goal{path, None{}}]",
          "    case Some{Pressed{M.New{path}, before}}:\n      Goal{path, None{}} <> own(project(before, e))")]),
    "goals, Save As": ("as if Save As may count a question without a Yes",
        [("    case Some{Pressed{M.SaveAs{+path}, before}}:\n      Goal{path, None{}} <> home(moments, project(before, e), path)",
          "    case Some{Pressed{M.SaveAs{+path}, +before}}:\n      Goal{path, None{}} <> agreed(screen(before, e), moments, project(before, e))")]),
    "home": ("as if Save As and Yes may always save over the open project",
        [("Bool.pick(List<&2, Goal>, led_home(moments, project, path), own(Some{project}), Nil{})", "own(Some{project})")]),
    "led_home": ("as if every place had been the open project's own",
        [("def led_home(moments: List<&2, M.World>, +project: M.Held, +path: Nat) -> Bool:\n  match moments:\n    case Nil{}:\n      False{}",
          "def led_home(moments: List<&2, M.World>, +project: M.Held, +path: Nat) -> Bool:\n  match moments:\n    case Nil{}:\n      True{}")]),
    "since": ("as if a moment before the button was pressed counted",
        [("presses(acted(step, before, e), step), Nil{}, since(before, e))", "False{}, Nil{}, since(before, e))")]),
    "project": ("as if a question opened the project it is about",
        [("    case True{} M.Editing{work}:\n      edited(earlier, work)",
          "    case True{} M.Asks{path, Some{version}}:\n      held(path, version)\n    case True{} M.Editing{work}:\n      edited(earlier, work)")]),
    "Quiet": ("of no history at all, as its premise can't hold",
        [("  @x: Nat -> {saving(screen(history, x)) == False{} : Bool}", "  Empty")]),
    "saving": ("of no history in which a question is open",
        [("    case M.Saving{}:\n      True{}\n    case _:\n      False{}\n\n# No editor",
          "    case M.Saving{}:\n      True{}\n    case M.Asks{_, _}:\n      True{}\n    case _:\n      False{}\n\n# No editor")]),
    "aim, Save": ("not of Save",
        [("    case M.Save{} Some{M.Held{path, version, _}}:\n      Some{Goal{path, Some{version}}}",
          "    case M.Save{} Some{M.Held{path, version, _}}:\n      None{}")]),
    "aim, Save As": ("not of Save As into another folder, or of Yes",
        [("    case False{} _:\n      Some{Goal{path, found}}", "    case False{} _:\n      None{}")]),
    "aim, Save As home": ("not of Save As into the open project's own folder",
        [("    case True{} M.Held{home, version, _}:\n      Some{Goal{home, Some{version}}}", "    case True{} _:\n      None{}")]),
    "aim, Yes": ("not of Yes",
        [("    case M.Yes{} Some{+project}:\n      aim.at(M.own(w, project, path), project, path, found)",
          "    case M.Yes{} Some{+project}:\n      None{}")]),
    "aim, New": ("not of New",
        [("    case M.New{path} _:\n      Some{Goal{path, None{}}}", "    case M.New{path} _:\n      None{}")]),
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
    "Rewrite, locked": ("only of outside programs that mind the lock",
        [("Folder{file, lock_of(now), kept_of(now)}, folders(w)}, editors(w)}",
          "Folder{Bool.pick(Maybe<&2, Manifest>, Maybe.is_none(&2, Nat, lock_of(now)), file, file_of(now)), lock_of(now), kept_of(now)}, folders(w)}, editors(w)}")]),
    "break": ("only of steps that never fail",
        [("        case phase:\n          stop(project, let_go(w, phase))", "        case phase:\n          nothing(Editor{project, phase})")]),
    "open": ("only of editors that never open a project",
        [("      Effect{Editor{Some{Held{path, version, Project{work}}}, Idle{}}, Untouched{}, Opened{path, version}}",
          "      stop(project, Untouched{})")]),
    "same_version": ("as if every version were the one that an outside program had put there",
        [("      Bool.and(Nat.is_eq(f, g), same_file(x, y))", "      True{}")]),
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
    sources = [PACKAGE / "facts.bend", PACKAGE / "phases.bend", HERE / "refute.bend", HERE / f"{name}.bend"]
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
            report("law_is", good, "the refuted claims are the two laws and four of the results (law_is)", out)
            flags = ["--verdict"] if part == "verdict" else []
            for name, (law, what, edits) in CASES.items():
                broken, out = refutes(bend, scratch, name, edited(subject, edits), statements, *flags)
                real, _ = refutes(bend, scratch, name, subject, statements)
                report(name, broken and not real, f"{law} is false when {what} ({name})",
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
