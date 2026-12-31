#!/usr/bin/env python3
"""Show that the laws are false for wrong editors, and that their words can't be weakened unnoticed.

    python3 -IB controls.py BEND models|verdict|allowed|definitions|table|write DIR

BEND is the pinned bend.

models: each entry of CASES below edits subject.bend. Its refutation derives Empty from the unchanged
statement of one law, at one written-out history. It must check against the wrong editor, and must
not check against the real one. law_is.bend shows that the refuted claims are the laws. `verdict`
also has the pinned kernel check each refutation (Lean on PATH).

allowed: the wrong editors in ALLOWED pass both laws, as README.md says. search.bend tries every
history of up to four steps on them, and on one of CASES that it must find wrong.

definitions: each entry of WEAKER and TAMER edits one definition that a law uses. The unchanged proof
or a story in the examples must refuse it.

table: print the wrong editors as a table. write: put each case into DIR/NAME, to read it or run it
by hand.
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
PACKAGE = HERE.parent

# Places in subject.bend that several cases change.
CHANGE = "      compare(put(editor, map, Sheet{name, content, Nat.add(numbers, used)}), map)\n"
UNDO = "      compare(put(editor, map, Sheet{name, content, used}), map)\n"
OPEN = "    case Open{} Sheet{_, _, _}:\n      compare(editor, map)\n"
RENAME = "      note(put(editor, map, Sheet{name, content, used}), Nat.is_ne(name, old))\n"
DELETE = "      note(put(editor, map, Gone{}), True{})\n"
COMPARED = "        without(unsaved, map), map <> unsaved), maps_changed}\n"
SAVE = "    case Editor{+maps, _, _, _}:\n      World{Editor{maps, maps, Nil{}, False{}}, folder, Written{folder, maps} <> disk}\n"
SAVE_AS = "    case World{editor, _, disk} SaveAs{folder, True{}}:\n      save(editor, folder, disk)\n"
REST = "    case world _:\n      world\n"
NO_MARK = "    case World{Editor{_, _, Nil{}, False{}}, _, _}:\n      False{}\n    case _:\n      True{}\n"
# Before these, a case can add a definition.
ACT, WRITE, STEP, RUN = "# `now` is the map as it was.", "# Writes the whole project", "def step(world: World", "# A project that was opened"


def also(before, definition):
    return before, definition.strip("\n") + "\n\n" + before


def editor_with(name, unsaved="unsaved", flag="maps_changed", more=""):
    """A definition that changes only what the editor noted."""
    def used(field):
        return field if field in (unsaved + flag) else "_"
    return f"""
def {name}(editor: Editor{more}) -> Editor:
  match editor:
    case Editor{{maps, saved, {used("unsaved")}, {used("maps_changed")}}}:
      Editor{{maps, saved, {unsaved}, {flag}}}
"""


def file_has(maps):
    """A save that writes these maps, made from `maps`, the copy `saved` and the marks `unsaved`."""
    return SAVE, SAVE.replace("+maps, _, _, _", "+maps, +saved, +unsaved, _").replace("Written{folder, maps}", f"Written{{folder, {maps}}}")


# What a step of a save that fails does here.
def when(step, world):
    return REST, f"    case {step}:\n      {world}\n" + REST


FORGETS = editor_with("forgets", unsaved="Nil{}")
SETTLES = editor_with("settles", unsaved="Nil{}", flag="False{}")
MARKS = editor_with("marks", unsaved="map <> unsaved", more=", map: Nat")
OPENS_COPY = """
def opens_copy(editor: Editor, +map: Nat) -> Editor:
  match editor:
    case Editor{maps, +saved, unsaved, maps_changed}:
      compare(Editor{List.set(&2, Sheet, maps, map, sheet(saved, map)), saved, unsaved, maps_changed}, map)
"""
SWEEPS = """
def is_there(sheet: Sheet) -> Bool:
  match sheet:
    case Sheet{_, _, _}:
      True{}
    case Gone{}:
      False{}

def sweeps(editor: Editor, map: Nat) -> Editor:
  match editor:
    case Editor{maps, +saved, unsaved, _}:
      Editor{maps, saved, unsaved, is_there(sheet(saved, map))}
"""
STAYS = """
def stays(world: World, home: Nat) -> World:
  match world:
    case World{editor, _, disk}:
      World{editor, home, disk}
"""
IF_MARKED = """
def if_marked(unsaved: List<&2, Nat>, maps_changed: Bool, written: World, not: World) -> World:
  match unsaved maps_changed:
    case Nil{} False{}:
      not
    case _ _:
      written
"""
LAST = """
def last(unsaved: List<&2, Nat>, +maps: List<&2, Sheet>, saved: List<&2, Sheet>) -> List<&2, Sheet>:
  match unsaved:
    case Nil{}:
      saved
    case Con{+map, _}:
      List.set(&2, Sheet, saved, map, sheet(maps, map))
"""
OLD_NAMES = """
def old_names(maps: List<&2, Sheet>, saved: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps saved:
    case Con{Sheet{_, content, used}, maps} Con{Sheet{name, _, _}, saved}:
      Sheet{name, content, used} <> old_names(maps, saved)
    case Con{first, maps} Con{_, saved}:
      first <> old_names(maps, saved)
    case maps _:
      maps
"""
UNUSED = """
def unused(maps: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{Sheet{name, content, _}, rest}:
      Sheet{name, content, 0n} <> unused(rest)
    case Con{first, rest}:
      first <> unused(rest)
"""
BACK = """
def back(maps: List<&2, Sheet>, saved: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps saved:
    case Con{Gone{}, maps} Con{old, saved}:
      old <> back(maps, saved)
    case Con{first, maps} Con{_, saved}:
      first <> back(maps, saved)
    case maps _:
      maps
"""
TRIM = """
def trim.if(rest: List<&2, Sheet>, first: Sheet) -> List<&2, Sheet>:
  match rest first:
    case Nil{} Gone{}:
      Nil{}
    case rest first:
      first <> rest

def trim(maps: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{first, rest}:
      trim.if(trim(rest), first)
"""
CLOSE = """
def close(maps: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{Gone{}, rest}:
      close(rest)
    case Con{first, rest}:
      first <> close(rest)
"""
NAMES = """
def alike(a: List<&2, Sheet>, b: List<&2, Sheet>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{Sheet{n, _, _}, a} Con{Sheet{m, _, _}, b}:
      Bool.and(Nat.is_eq(n, m), alike(a, b))
    case Con{Gone{}, a} Con{Gone{}, b}:
      alike(a, b)
    case _ _:
      False{}

def names(editor: Editor) -> Editor:
  match editor:
    case Editor{+maps, +saved, unsaved, _}:
      Editor{maps, saved, unsaved, Bool.not(alike(maps, saved))}
"""

save, fails = "M.Save{True{}}", "M.Save{False{}}"


def change(map, content, numbers=0):
    return f"M.On{{{map}n, M.Change{{{content}n, {numbers}n}}}}"


def undo(map, content):
    return f"M.On{{{map}n, M.Undo{{{content}n}}}}"


def opens(map):
    return f"M.On{{{map}n, M.Open{{}}}}"


def rename(map, name):
    return f"M.On{{{map}n, M.Rename{{{name}n}}}}"


def delete(map):
    return f"M.On{{{map}n, M.Delete{{}}}}"


def add(name):
    return f"M.Add{{{name}n}}"


def save_as(folder, works=True):
    return f"M.SaveAs{{{folder}n, {'True{}' if works else 'False{}'}}}"


# name: (what is wrong, the law that is false, what happens, the steps of it, the changes to subject.bend).
# The project is in folder 0. Map 0 is called 1, holds 10 and has used 3 numbers. Map 1 is called 2,
# holds 20 and has used none.
CASES = {
    # The mark
    "never_marked": ("The mark is never there", 1, "change map 0", [change(0, 11)], [(NO_MARK, NO_MARK.replace("True{}\n", "False{}\n"))]),
    "always_marked": ("The mark is always there", 2, "nothing", [], [(NO_MARK, NO_MARK.replace("      False{}\n", "      True{}\n"))]),
    "a_step_late": ("The mark comes a step late", 1, "change map 0", [change(0, 11)], [(CHANGE, "      put(compare(editor, map), map, Sheet{name, content, Nat.add(numbers, used)})\n")]),
    "each_change_marks": ("A change marks its map also when that is as it was saved", 2, "change map 0 to what it has", [change(0, 10)],
        [(CHANGE, CHANGE.replace("compare(", "marks(")), also(ACT, MARKS)]),
    "open_forgets": ("Opening a map forgets the changes of the others", 1, "change map 0, open map 1", [change(0, 11), opens(1)],
        [(OPEN, OPEN.replace("compare(editor", "compare(forgets(editor)")), also(ACT, FORGETS)]),
    "one_is_enough": ("One map that is as it was saved takes every mark away", 1, "change map 0, change map 1, Undo there", [change(0, 11), change(1, 21), undo(1, 20)],
        [(COMPARED, COMPARED.replace("without(unsaved, map)", "Nil{}"))]),
    "two_hide": ("Two changed maps hide each other's mark", 1, "change map 0, change map 1", [change(0, 11), change(1, 21)],
        [(NO_MARK, NO_MARK.replace("    case _:\n", "    case World{Editor{_, _, Con{_, Con{_, _}}, False{}}, _, _}:\n      False{}\n    case _:\n"))]),
    "undo_not_compared": ("Undo isn't compared", 1, "change map 0, save, Undo", [change(0, 11), save, undo(0, 10)], [(UNDO, "      put(editor, map, Sheet{name, content, used})\n")]),
    "undo_keeps_the_mark": ("Undo never takes the mark away", 2, "change map 0, Undo", [change(0, 11), undo(0, 10)], [(UNDO, UNDO.replace("compare(", "marks(")), also(ACT, MARKS)]),
    "numbers_not_compared": ("Used numbers aren't compared", 1, "change map 0 with a new number, Undo", [change(0, 11, 1), undo(0, 10)],
        [("      Bool.and(Nat.is_eq(content, was), Nat.is_eq(used, had))\n", "      Nat.is_eq(content, was)\n")]),
    "rename_not_noted": ("A new name isn't noted", 1, "rename map 1", [rename(1, 7)], [(RENAME, "      put(editor, map, Sheet{name, content, used})\n")]),
    "undo_forgets_the_name": ("Undo back to the saved map also forgets a new name", 1, "rename map 1, change map 0, Undo", [rename(1, 7), change(0, 11), undo(0, 10)],
        [(COMPARED, COMPARED.replace("maps_changed}", "Bool.and(Bool.not(same(sheet(maps, map), sheet(saved, map))), maps_changed)}"))]),
    "add_not_noted": ("A new map isn't noted", 1, "add a map", [add(7)], [("saved, unsaved, True{}}\n", "saved, unsaved, False{}}\n")]),
    "delete_not_noted": ("A deleted map isn't noted", 1, "delete map 1", [delete(1)], [(DELETE, "      put(editor, map, Gone{})\n")]),
    "added_and_gone": ("A new map that is deleted again counts as nothing, although its number is used", 1, "add a map, delete it", [add(7), delete(2)],
        [(DELETE, "      sweeps(put(editor, map, Gone{}), map)\n"), also(ACT, SWEEPS)]),
    "delete_forgets": ("Deleting a map forgets every change", 1, "change map 0, delete map 1", [change(0, 11), delete(1)],
        [(DELETE, "      settles(put(editor, map, Gone{}))\n"), also(ACT, SETTLES)]),
    "refusal_marks": ("Something that the editor refuses brings the mark", 2, "something refused", ["M.Refused{}"],
        [when("World{editor, folder, disk} Refused{}", "World{note(editor, True{}), folder, disk}")]),
    # The project
    "change_dropped": ("A change is dropped without a word", 1, "change map 0", [change(0, 11)], [(CHANGE, "      editor\n")]),
    "open_reads_the_copy": ("Opening a map brings back its saved copy", 1, "change map 0, open it", [change(0, 11), opens(0)],
        [(OPEN, OPEN.replace("compare(", "opens_copy(")), also(ACT, OPENS_COPY)]),
    "undo_frees_numbers": ("Undo gives used numbers back", 1, "change map 0 with a new number, Undo", [change(0, 11, 1), undo(0, 10)], [(UNDO, UNDO.replace("used}", "Nat.sub(used, 1n)}"))]),
    # Saves
    "failed_save_unmarks": ("A save that fails takes the mark away", 1, "change map 0, a save fails", [change(0, 11), fails],
        [when("World{editor, folder, disk} Save{False{}}", "World{settles(editor), folder, disk}"), also(WRITE, SETTLES)]),
    "failed_save_as_moves": ("A Save As that fails still moves the project to that folder", 1, "a Save As fails, change map 0, save", [save_as(5, False), change(0, 11), save],
        [when("World{editor, _, disk} SaveAs{folder, False{}}", "World{editor, folder, disk}")]),
    "failed_save_empties": ("A save that fails empties the file", 1, "change map 0, a save fails, Undo", [change(0, 11), fails, undo(0, 10)],
        [when("World{editor, +folder, disk} Save{False{}}", "World{editor, folder, Written{folder, Nil{}} <> disk}")]),
    "writes_nothing": ("A save says that it worked, and writes nothing", 1, "change map 0, save", [change(0, 11), save], [(SAVE, SAVE.replace("Written{folder, maps} <> disk", "disk"))]),
    "save_as_writes_home": ("Save As writes into the old folder", 1, "Save As", [save_as(5)], [(SAVE_AS, SAVE_AS.replace("World{editor, _, disk} SaveAs{folder,", "World{editor, folder, disk} SaveAs{_,"))]),
    "save_as_stays": ("After Save As, Save still writes into the old folder", 1, "Save As, change map 0, save", [save_as(5), change(0, 11), save],
        [(SAVE_AS, SAVE_AS.replace("World{editor, _, disk}", "World{editor, home, disk}").replace("save(editor, folder, disk)", "stays(save(editor, folder, disk), home)")), also(STEP, STAYS)]),
    "save_as_if_marked": ("Save As writes nothing when there is no mark", 1, "Save As", [save_as(5)],
        [(SAVE, SAVE.replace("+maps, _, _, _", "+maps, +saved, +unsaved, +maps_changed").replace("      World{", "      if_marked(unsaved, maps_changed, World{").replace("<> disk}\n",
            "<> disk},\n        World{Editor{maps, saved, unsaved, maps_changed}, folder, disk})\n")), ("disk: List<&2, Written>) -> World:", "+disk: List<&2, Written>) -> World:"), also(WRITE, IF_MARKED)]),
    "save_keeps_the_mark": ("A save leaves the marks of changed maps", 2, "change map 0, save", [change(0, 11), save],
        [(SAVE, SAVE.replace("+maps, _, _, _", "+maps, _, unsaved, _").replace("maps, maps, Nil{}", "maps, maps, unsaved"))]),
    "save_keeps_the_name": ("A save doesn't forget that a map was renamed", 2, "rename map 0, save", [rename(0, 7), save],
        [(SAVE, SAVE.replace("+maps, _, _, _", "+maps, _, _, maps_changed").replace("Nil{}, False{}", "Nil{}, maps_changed"))]),
    "old_copies": ("A save doesn't renew the copies", 1, "change map 0, save, Undo", [change(0, 11), save, undo(0, 10)],
        [(SAVE, SAVE.replace("+maps, _, _, _", "+maps, saved, _, _").replace("maps, maps, Nil{}", "maps, saved, Nil{}"))]),
    # The file
    "one_map_saved": ("The file gets only the map that was changed last", 1, "change map 0, change map 1, save", [change(0, 11), change(1, 21), save], [file_has("last(unsaved, maps, saved)"), also(WRITE, LAST)]),
    "old_names_saved": ("The file gets the old names", 1, "rename map 0, save", [rename(0, 7), save], [file_has("old_names(maps, saved)"), also(WRITE, OLD_NAMES)]),
    "numbers_not_saved": ("The file doesn't say which numbers were used", 1, "save", [save], [file_has("unused(maps)"), also(WRITE, UNUSED)]),
    "deleted_comes_back": ("The file gets a deleted map from the copy", 1, "delete map 1, save", [delete(1), save], [file_has("back(maps, saved)"), also(WRITE, BACK)]),
    "map_number_free": ("The file doesn't say that a deleted map's number was used", 1, "delete map 1, save", [delete(1), save], [file_has("trim(maps)"), also(WRITE, TRIM)]),
    "maps_renumbered": ("In the file, the maps after a deleted one get other numbers", 1, "delete map 0, save", [delete(0), save], [file_has("close(maps)"), also(WRITE, CLOSE)]),
}

# These pass both laws. name: (what is different, the changes to subject.bend). README.md says why.
ALLOWED = {
    "the_same_name_marks": ("Renaming a map to the name that it has brings the mark", [(RENAME, RENAME.replace("Nat.is_ne(name, old)", "True{}"))]),
    "a_name_back_unmarks": ("The names are compared too, so a rename back takes the mark away", [(RENAME, "      names(put(editor, map, Sheet{name, content, used}))\n"), also(ACT, NAMES)]),
    "saves_by_itself": ("The editor saves by itself after every change", [("      World{on(editor, map, what), folder, disk}\n", "      save(on(editor, map, what), folder, disk)\n")]),
    "file_emptied_while_marked": ("After a rename, a save that fails empties the file, and the mark stays",
        [when("World{Editor{maps, saved, unsaved, True{}}, +folder, disk} Save{False{}}", "World{Editor{maps, saved, unsaved, True{}}, folder, Written{folder, Nil{}} <> disk}")]),
    "old_file_emptied": ("Save As empties the file in the old folder", [(SAVE_AS, "    case World{editor, home, disk} SaveAs{folder, True{}}:\n      save(editor, folder, Written{home, Nil{}} <> disk)\n")]),
    "file_is_the_editor": ("`file` tells what the editor has, and not what was written",
        [("    case World{_, _, disk}:\n      file.in(disk, folder)", "    case World{Editor{maps, _, _, _}, _, _}:\n      Some{maps}")]),
}


def within(name, old, new):
    """An edit inside one definition: from its `def` to the next blank line."""
    return name, old, new


ALL_NUMBERS = "M.Sheet{name, content, Nat.add(numbers, used)}"
SAVED = "    case Con{M.Save{True{}}, before}:\n      project(start, before)\n"
SAVED_AS = "    case Con{M.SaveAs{_, True{}}, before}:\n      project(start, before)\n"
SINCE = "    case Con{M.Save{True{}}, _}:\n      False{}\n"
SINCE_AS = "    case Con{M.SaveAs{_, True{}}, _}:\n      False{}\n"
NEW_NAME = "    case Con{M.On{_, M.Rename{_}}, _}:\n      True{}\n"

# Definitions of the laws with which they would say less, or something else. name: (what it would say, edits)
WEAKER = {
    "after, Change": ("a change changes nothing", [within("after", "M.Change{content, numbers} M.Sheet{name, _, used}", "M.Change{_, numbers} M.Sheet{name, content, used}")]),
    "after, numbers": ("new numbers don't count", [within("after", ALL_NUMBERS, "M.Sheet{name, content, used}")]),
    "after, Undo": ("Undo changes nothing", [within("after", "    case M.Undo{content} M.Sheet{name, _, used}:\n      M.Sheet{name, content, used}\n", "")]),
    "after, Undo's numbers": ("Undo gives every number back", [within("after", "    case M.Undo{content} M.Sheet{name, _, used}:\n      M.Sheet{name, content, used}", "    case M.Undo{content} M.Sheet{name, _, _}:\n      M.Sheet{name, content, 0n}")]),
    "after, Rename": ("a rename changes nothing", [within("after", "M.Rename{name} M.Sheet{_, content, used}", "M.Rename{_} M.Sheet{name, content, used}")]),
    "after, Delete": ("deleting changes nothing", [within("after", "    case M.Delete{} _:\n      M.Gone{}\n", "")]),
    "after, Open": ("opening a map empties it", [within("after", "    case _ map:", "    case M.Open{} _:\n      M.Gone{}\n    case _ map:")]),
    "with, nothing": ("nothing changes a map", [within("with", "after(act, first) <> rest", "first <> rest")]),
    "with, the first": ("only the first map can change", [within("with", "first <> with(rest, map, act)", "first <> rest")]),
    "with, the rest": ("the maps after it are gone", [within("with", "after(act, first) <> rest", "[after(act, first)]")]),
    "project, On": ("the project stays as it was opened", [within("project", "with(project(start, before), map, act)", "project(start, before)")]),
    "project, Add": ("a new map doesn't count", [within("project", "List.append(&2, M.Sheet, project(start, before), [M.Sheet{name, 0n, 0n}])", "project(start, before)")]),
    "project, the latest": ("only the latest step counts", [within("project", "with(project(start, before), map, act)", "with(start, map, act)")]),
    "project, as saved": ("a save takes the project back to its beginning", [within("project", "    case Con{_, before}:", "    case Con{M.Save{True{}}, _}:\n      start\n    case Con{_, before}:")]),
    "folder, home": ("the folder is always the first one", [within("folder", "    case Con{M.SaveAs{folder, True{}}, _}:\n      folder\n", "")]),
    "folder, failed": ("a Save As that fails moves the project too", [within("folder", "M.SaveAs{folder, True{}}", "M.SaveAs{folder, _}")]),
    "saved, the beginning": ("the last save is always the beginning", [within("saved", SAVED + SAVED_AS, "")]),
    "saved, Save": ("Save doesn't count", [within("saved", SAVED, "")]),
    "saved, Save As": ("Save As doesn't count", [within("saved", SAVED_AS, "")]),
    "saved, failed": ("a save that fails counts", [within("saved", "M.Save{True{}}", "M.Save{_}")]),
    "saved, failed Save As": ("a Save As that fails counts", [within("saved", "M.SaveAs{_, True{}}", "M.SaveAs{_, _}")]),
    "saved, now": ("everything counts as saved", [within("saved", "      saved(start, before)", "      project(start, before)")]),
    "renamed, always": ("a map was always renamed, and law 2 says nothing", [within("renamed", "      False{}\n" + SINCE + SINCE_AS, "      True{}\n")]),
    "renamed, never": ("a rename doesn't count", [within("renamed", NEW_NAME, "")]),
    "renamed, before Save": ("a rename before the last Save counts", [within("renamed", SINCE, "")]),
    "renamed, before Save As": ("a rename before the last Save As counts", [within("renamed", SINCE_AS, "")]),
    "renamed, New map": ("a new map counts as a rename", [within("renamed", NEW_NAME, NEW_NAME + "    case Con{M.Add{_}, _}:\n      True{}\n")]),
    "renamed, Delete": ("a deleted map counts as a rename", [within("renamed", NEW_NAME, NEW_NAME + NEW_NAME.replace("M.Rename{_}", "M.Delete{}"))]),
    "renamed, Change": ("any change counts as a rename", [within("renamed", NEW_NAME, NEW_NAME + NEW_NAME.replace("M.Rename{_}", "M.Change{_, _}"))]),
    "renamed, failed": ("a save that fails counts as a rename", [within("renamed", NEW_NAME, NEW_NAME + "    case Con{M.Save{False{}}, _}:\n      True{}\n")]),
}

# The same for the model, where a law could become easier.
TAMER = {
    "mark, never": ("there is never a mark", [(NO_MARK, NO_MARK.replace("True{}\n", "False{}\n"))]),
    "mark, always": ("there is always a mark", [(NO_MARK, NO_MARK.replace("      False{}\n", "      True{}\n"))]),
    "file, the editor's": ("the file has what the editor has", ALLOWED["file_is_the_editor"][1]),
    "file, any folder": ("the latest file of any folder counts", [within("file.in", "Nat.is_eq(there, folder)", "True{}")]),
    "file, none": ("there is never a file", [within("file.in", "Nat.is_eq(there, folder)", "False{}")]),
    "run, nothing": ("nothing happens", [within("run", "step(run(start, home, before), latest)", "run(start, home, before)")]),
    "run, the latest": ("only the latest step happens", [within("run", "step(run(start, home, before), latest)", "step(World{Editor{start, start, Nil{}, False{}}, home, [Written{home, start}]}, latest)")]),
    "run, no file": ("opening a project finds no file", [within("run", "[Written{home, start}]", "Nil{}")]),
    "step, On": ("nothing changes a map", [within("step", "World{on(editor, map, what), folder, disk}", "World{editor, folder, disk}")]),
    "step, Add": ("a new map isn't there", [within("step", "World{add(editor, name), folder, disk}", "World{editor, folder, disk}")]),
    "step, Save": ("Save does nothing", [within("step", "    case World{editor, folder, disk} Save{True{}}:\n      save(editor, folder, disk)\n", "")]),
    "step, Save As": ("Save As does nothing", [within("step", SAVE_AS, "")]),
    "same, always": ("no map ever differs", [within("same", "Bool.and(Nat.is_eq(content, was), Nat.is_eq(used, had))", "True{}")]),
    "same, never": ("every map always differs", [within("same", "Bool.and(Nat.is_eq(content, was), Nat.is_eq(used, had))", "False{}")]),
    "sheet": ("no map is ever there", [within("sheet", "Maybe.default(&2, Sheet, List.get(&2, Sheet, maps, map), Gone{})", "Gone{}")]),
    "act, Undo": ("Undo does nothing", [within("act", "    case Undo{content} Sheet{name, _, used}:\n" + UNDO, "")]),
    "act, Rename": ("a rename does nothing", [within("act", "    case Rename{+name} Sheet{old, content, used}:\n" + RENAME, "")]),
    "act, Delete": ("deleting does nothing", [within("act", "    case Delete{} Sheet{_, _, _}:\n" + DELETE, "")]),
}


def without_laws(text):
    """statements.bend with its definitions only, so that nothing is left open."""
    return re.sub(r"(?ms)^(?:#[^\n]*\n)*law .*?(?=^\S|\Z)", "", text)


def edited(text, edits):
    for edit in edits:
        name, old, new = edit if len(edit) == 3 else (None, *edit)
        start = text.index(f"\ndef {name}(") if name else 0
        end = text.find("\n\n", start + 1) if name else len(text)
        part = text[start:end if end > 0 else len(text)]
        if part.count(old) != 1:
            sys.exit(f"{part.count(old)} places, not 1, for this edit:\n{old}")
        text = text[:start] + part.replace(old, new) + text[start + len(part):]
    return text


def bend(folder, name, *flags):
    run = subprocess.run([sys.argv[1], f"{name}.bend", *flags], cwd=folder, capture_output=True, text=True,
        env={**os.environ, "BEND_NO_TELEMETRY": "1"})
    return run.returncode == 0, run.stdout + run.stderr


def check(folder, name, *flags):
    good, out = bend(folder, name, *(flags or ["--check-only"]))
    return good and out.startswith("ALL PROOFS CHECK"), out


def place(out):
    found = re.search(r"Location: (\S+)", out)
    return found.group(1) if found else out.splitlines()[1] if out.count("\n") else out


def fill(folder, sources, texts):
    folder.mkdir(parents=True, exist_ok=True)
    for source in sources:
        (folder / source.name).write_bytes(source.read_bytes())
    for name, text in texts.items():
        (folder / f"{name}.bend").write_text(text)
    return folder


def put(folder, name, subject, statements):
    """This case's refutation beside this model."""
    _, law, _, steps, _ = CASES[name]
    claim, broken = ("All_is_saved", "lost") if law == 1 else ("Goes_away", "stays")
    refuted = ("import Base\nimport ./subject.bend as M\nimport ./statements.bend as L\nimport ./refute.bend as R\n\n"
        f"def refuted(claim: R.{claim}()) -> Empty:\n  R.{broken}(R.after([{', '.join(steps)}]), {'{==}, ' * 3}claim)\n")
    return fill(folder / name, [HERE / "refute.bend"], {name: refuted, "subject": subject, "statements": without_laws(statements)})


def main():
    part = sys.argv[2] if len(sys.argv) > 2 else ""
    if part not in ("models", "verdict", "allowed", "definitions", "table", "write") or len(sys.argv) != (4 if part == "write" else 3):
        sys.exit(__doc__)
    package = sorted(PACKAGE.glob("*.bend"))
    subject = (PACKAGE / "subject.bend").read_text()
    statements = (PACKAGE / "statements.bend").read_text()
    if part == "table":
        print("| Law | Changed | What happens |\n| --- | --- | --- |")
        for what, law, story, *_ in CASES.values():
            print(f"| {law} | {what} | {story[0].upper()}{story[1:]} |")
        return
    if part == "write":
        for name, case in CASES.items():
            print(put(pathlib.Path(sys.argv[3]), name, edited(subject, case[4]), statements))
        return
    failed = []

    def report(name, good, line, out):
        print(f"{'ok ' if good else 'BAD'} {line}", flush=True)
        if not good:
            failed.append(name)
            print(out)

    with tempfile.TemporaryDirectory() as scratch:
        scratch = pathlib.Path(scratch)
        if part in ("models", "verdict"):
            flags = ["--verdict"] if part == "verdict" else []
            good, out = check(fill(scratch / "law", [*package, HERE / "refute.bend", HERE / "law_is.bend"], {}), "law_is", *flags)
            report("law_is", good, "the claims that are refuted are the laws (law_is)", out)
            for name, (what, law, story, _, edits) in CASES.items():
                false, out = check(put(scratch / "wrong", name, edited(subject, edits), statements), name, *flags)
                real, said = check(put(scratch / "real", name, subject, statements), name)
                report(name, false and not real and place(said) == "refuted", f"law {law} is false: {what}. {story[0].upper()}{story[1:]} ({name})",
                    "it also checks against the real model" if real else out if not false else said)
            print(f"{len(CASES)} wrong editors")
        elif part == "allowed":
            none = "law 1 false after 0, law 2 false after 0"
            tried = {"the real model": ("Nothing", []), **ALLOWED, "a_step_late": (CASES["a_step_late"][0], CASES["a_step_late"][4])}
            for name, (what, edits) in tried.items():
                folder = fill(scratch / name, [HERE / "refute.bend", HERE / "search.bend"], {"subject": edited(subject, edits), "statements": without_laws(statements)})
                good, out = bend(folder, "search")
                report(name, good and (out.strip() == none) == (name != "a_step_late"), f"{what}: {out.strip()} ({name})", "")
        else:
            examples = (PACKAGE / "examples.bend").read_text()
            # The stories by themselves, without the proof.
            stories = examples[:examples.index("# 8. The laws")].replace("import ./proof.bend as P\n", "")
            for file, text, cases in ("statements", statements, WEAKER), ("subject", subject, TAMER):
                for count, (name, (what, edits)) in enumerate(cases.items()):
                    weak = edited(text, edits)
                    folder = fill(scratch / f"{file}{count}", package, {file: weak})
                    alone = fill(folder / "alone", [], {"stories": stories, "subject": subject, "statements": without_laws(statements), file: without_laws(weak)})
                    good, out = check(alone, "statements")
                    if not good:
                        report(name, False, f"{file}.bend, {name}: this isn't Bend any more", out)
                        continue
                    proof, out = check(folder, "proof")
                    story, said = check(alone, "stories")
                    where = [f"The proof stops at {place(out)}."] * (not proof) + [f"The story {place(said)} is false."] * (not story)
                    report(name, bool(where), f"{file}.bend, {name}: {what}. {' '.join(where)}", "nothing notices it")
            print(f"{len(WEAKER)} and {len(TAMER)} weakened definitions")
    sys.exit(f"failed: {failed}" if failed else 0)


if __name__ == "__main__":
    main()
