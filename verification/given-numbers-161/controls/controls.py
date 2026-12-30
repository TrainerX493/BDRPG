#!/usr/bin/env python3
"""Show that the laws are false for broken models, and that their words can't be weakened unnoticed.

    python3 -IB controls.py BEND models|verdict|definitions|table|write DIR

BEND is the pinned bend.

models: each case below edits subject.bend. Its refutation derives Empty from the unchanged statement
of one law, at one written-out history. It must check against the broken model, and must not check
against the real one. law_is.bend shows that the refuted claims are the laws. `verdict` also has the
pinned kernel check each refutation (Lean on PATH).

definitions: each entry of WEAKER and TAMER edits one definition that a law uses. The unchanged proof
or the stories must refuse it, or one of the refutations must stop going through.

table: print the broken models as a table. write: put each case into DIR/NAME, to read it or run it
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
CHECKS = """        Bool.and(Bool.not(has(things, kind, number)),
          Bool.and(Bool.not(reached(before, kind, number)), Bool.not(claimed(claims, kind, number)))),"""
NEW = "Version{List.append(&2, Thing, things, [Thing{kind, number, which, state}]), Number{kind, number} <> used})"
REMOVED = "Version{without(things, kind, number), used})"
REOPENED = "      Sheet{now, Nil{}, Nil{}}\n"
RESTORED = "      Version{things, List.append(&2, Number, since, used)}"
UNDONE = "      Sheet{restore(older, now), past, now <> future}"
REDONE = "      Sheet{restore(newer, now), now <> past, future}"
OFFER = "      1n+highest(used, kind)"
GOES_ON = "      all_of(rest, one(edit, map, claims, before), claim(edit, claims), before)"
CHANGED = "Version{set(things, kind, number, state), used})"
KEPT = "      Sheet{new, List.take(&2, Version, now <> past, limit()), Nil{}}"
# Headings before which they add a definition.
ONE, STEP, NEXT = "\n# Whether this change has given out", "\ndef undo(map: Sheet", "\n# The number that the game offers"

NUMBERS = """
def numbers(things: List<&2, Thing>) -> List<&2, Number>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{k, n, _, _}, rest}:
      Number{k, n} <> numbers(rest)
"""
DROP = """
def drop.if(it: Bool, number: Number, rest: List<&2, Number>) -> List<&2, Number>:
  match it:
    case True{}:
      rest
    case False{}:
      number <> rest

def drop(used: List<&2, Number>, +kind: Nat, +number: Nat) -> List<&2, Number>:
  match used:
    case Nil{}:
      Nil{}
    case Con{Number{+k, +n}, rest}:
      drop.if(is_it(k, n, kind, number), Number{k, n}, drop(rest, kind, number))
"""
FREED = DROP + """
def freed(edit: Edit, before: List<&2, Number>) -> List<&2, Number>:
  match edit:
    case Remove{+kind, +number}:
      drop(before, kind, number)
    case _:
      before
"""
RENUMBER = """
def renumber(things: List<&2, Thing>, +number: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{k, _, which, state}, rest}:
      Thing{k, number, which, state} <> renumber(rest, 1n+number)

def in_order(map: Version) -> Version:
  match map:
    case Version{things, used}:
      Version{renumber(things, 1n), used}
"""
FLOORS_ONLY = """
def floors_only(used: List<&2, Number>) -> List<&2, Number>:
  match used:
    case Nil{}:
      Nil{}
    case Con{Number{0n, n}, rest}:
      Number{0n, n} <> floors_only(rest)
    case Con{_, rest}:
      floors_only(rest)
"""
LATEST = """
def reached.if(it: Bool, high: Bool, rest: Bool) -> Bool:
  match it:
    case True{}:
      high
    case False{}:
      rest
"""
FORGETS = NUMBERS + """
def kept(past: List<&2, Version>, left: Nat, map: Version) -> Version:
  match past left map:
    case Con{_, _} 0n Version{+things, _}:
      Version{things, numbers(things)}
    case Con{_, past} 1n+left map:
      kept(past, left, map)
    case Nil{} _ map:
      map
"""
PICKED = """
def picked(things: List<&2, Thing>, +kind: Nat, +number: Nat, +state: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{+k, +n, which, _}, rest}:
      without.if(Bool.not(is_it(k, n, kind, number)), Thing{k, n, which, state}, picked(rest, kind, number, state))
"""
RENUMBERED = """
def renumbered(things: List<&2, Thing>, +kind: Nat, +number: Nat, +to: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{+k, +n, which, state}, rest}:
      Thing{k, Bool.pick(Nat, is_it(k, n, kind, number), to, n), which, state} <> renumbered(rest, kind, number, to)
"""
ANEW = """
def fresh(things: List<&2, Thing>, +used: List<&2, Number>, done: List<&2, Thing>) -> Version:
  match things:
    case Nil{}:
      Version{done, used}
    case Con{Thing{+k, _, which, state}, rest}:
      fresh(rest, Number{k, 1n+highest(used, k)} <> used, List.append(&2, Thing, done, [Thing{k, 1n+highest(used, k), which, state}]))

def anew(map: Version) -> Version:
  match map:
    case Version{things, used}:
      fresh(things, used, Nil{})
"""
PORTALS = """
def as_portals(things: List<&2, Thing>, +used: List<&2, Number>, done: List<&2, Thing>) -> Version:
  match things:
    case Nil{}:
      Version{done, used}
    case Con{Thing{0n, +n, which, state}, rest}:
      as_portals(rest, Number{2n, n} <> used, List.append(&2, Thing, done, [Thing{2n, n, which, state}]))
    case Con{thing, rest}:
      as_portals(rest, used, List.append(&2, Thing, done, [thing]))

def turned(map: Version) -> Version:
  match map:
    case Version{things, used}:
      as_portals(things, used, Nil{})
"""
BESIDE = """
def beside(old: Version, now: Version) -> Version:
  match old now:
    case Version{things, used} Version{others, since}:
      Version{List.append(&2, Thing, things, others), List.append(&2, Number, since, used)}
"""
FULL = """
def commit.full(past: List<&2, Version>, left: Nat, new: Version, now: Version, all: List<&2, Version>, future: List<&2, Version>) -> Sheet:
  match past left:
    case Con{_, _} 0n:
      Sheet{now, all, future}
    case Con{_, past} 1n+left:
      commit.full(past, left, new, now, all, future)
    case Nil{} _:
      Sheet{new, now <> all, Nil{}}
"""


def after(*steps):
    return "R.after([" + ", ".join(steps) + "])"


def new(number, which, kind=0):
    return f"R.new({kind}n, {number}n, {which}n)"


def gone(number, kind=0):
    return f"R.remove({kind}n, {number}n)"


def change(*edits):
    return "M.Change{[" + ", ".join(edits) + "]}"


def adds(number, which, kind=0):
    return f"M.Add{{{kind}n, {number}n, {which}n, 0n}}"


UNDO, REDO, REOPEN = "M.Undo{}", "M.Redo{}", "M.Reopen{}"


def moves(times):
    """#1 goes back and forth."""
    return [f"M.Change{{[M.Set{{0n, 1n, {n % 2}n}}]}}" for n in range(1, times + 1)]


def twice(*steps, kind=0, number=1):
    """Law 1 fails: things 1 and 2 both had this number."""
    return "R.Never_twice", f"R.not_the_same(claim({after(*steps)})({kind}n)({number}n)(1n)(2n)({{==}})({{==}}))"


def stuck(*steps, kind=0, things=1):
    """Law 2 fails for this many new things."""
    made = ", ".join(f"L.New{{{n + 7}n, 1n}}" for n in range(things))
    return "R.Next_works", f"R.next_fails({after(*steps)}, [{made}], {kind}n, {{==}}, {{==}}, claim)"


def moved(*steps, number, kind=0):
    """Law 3 fails: thing 1 is on the map with this number, oftener than a change asked for it."""
    return "R.Keeps_number", f"R.false(claim({after(*steps)})({kind}n)({number}n)(1n))"


MOVE = "M.Change{[M.Set{0n, 1n, 1n}]}"

# name: (what is broken, the changes to subject.bend, what happened, the refutation)
CASES = {
    # Law 1
    "undo_forgets": ("Undo forgets the numbers given out since", [(RESTORED, "      Version{things, used}"), ("Version{_, since}:", "Version{_, _}:")],
        "new #1, Undo, new #1", twice(new(1, 1), UNDO, new(1, 2))),
    "undo_forgets_sides": ("Undo forgets them only for sides", [(RESTORED, "      Version{things, List.append(&2, Number, floors_only(since), used)}"), (ONE, FLOORS_ONLY + ONE)],
        "new side #1, Undo, new side #1", twice(new(1, 1, 1), UNDO, new(1, 2, 1), kind=1)),
    "removing_frees": ("Removing a thing frees its number", [(REMOVED, "Version{without(things, kind, number), drop(used, kind, number)})"), (ONE, DROP + ONE)],
        "new #1, remove #1, new #1", twice(new(1, 1), gone(1), new(1, 2))),
    "any_free_number": ("Any number will do that nothing has now", [("Bool.not(reached(before, kind, number))", "True{}")],
        "new #1, remove #1, new #1", twice(new(1, 1), gone(1), new(1, 2))),
    "only_the_latest": ("Only the latest number counts, not the highest", [("Bool.or(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), reached(rest, kind, number))",
        "reached.if(Nat.is_eq(k, kind), Nat.is_le(number, n), reached(rest, kind, number))"), ("\n# Whether this number was given out, or a higher", LATEST + "\n# Whether this number was given out, or a higher")],
        "new #2 and #1 in one stroke, remove #2, new #2", twice(change(adds(2, 1), adds(1, 3)), gone(2), new(2, 2), number=2)),
    "kinds_mixed_up": ("Every number is written down as a floor's", [("Number{kind, number} <> used})", "Number{0n, number} <> used})")],
        "new side #1, remove it, new side #1", twice(new(1, 1, 1), gone(1, 1), new(1, 2, 1), kind=1)),
    "file_without_numbers": ("The file doesn't say which numbers were used", [("case Sheet{now, _, _} Reopen{}:\n" + REOPENED, "case Sheet{Version{things, _}, _, _} Reopen{}:\n      Sheet{Version{things, Nil{}}, Nil{}, Nil{}}\n")],
        "new #1, open again, remove #1, new #1", twice(new(1, 1), REOPEN, gone(1), new(1, 2))),
    "file_counts_what_is_there": ("After opening, only the numbers on the map count", [("case Sheet{now, _, _} Reopen{}:\n" + REOPENED, "case Sheet{Version{+things, _}, _, _} Reopen{}:\n      Sheet{Version{things, numbers(things)}, Nil{}, Nil{}}\n"), (ONE, NUMBERS + ONE)],
        "new #1, remove #1, open again, new #1", twice(new(1, 1), gone(1), REOPEN, new(1, 2))),
    "replaced_in_one_change": ("A change may give out the number of what it removes", [(GOES_ON, "      all_of(rest, one(edit, map, claims, before), claim(edit, claims), freed(edit, before))"), (ONE, FREED + ONE)],
        "new #1, remove #1 and add a new #1 in one change", twice(new(1, 1), change("M.Remove{0n, 1n}", adds(1, 2)))),
    "twice_in_one_change": ("One change may give out a number twice", [(CHECKS, "        Bool.not(reached(before, kind, number)),")],
        "two new things with #1 in one change", twice(change(adds(1, 1), adds(1, 2)))),
    "shared_number": ("A number that something has now can be given out", [(CHECKS, CHECKS.replace("Bool.and(Bool.not(has(things, kind, number)),", "Bool.or(has(things, kind, number),"))],
        "new #1, new #1", twice(new(1, 1), new(1, 2))),
    "undo_renumbers": ("Undo brings things back and numbers them from 1", [(UNDONE, UNDONE.replace("restore(older, now)", "in_order(restore(older, now))")), (STEP, RENUMBER + STEP)],
        "new #1, new #2, remove #1, remove #2, Undo", twice(new(1, 1), new(2, 2), gone(1), gone(2), UNDO)),
    "redo_renumbers": ("Redo does", [(REDONE, REDONE.replace("restore(newer, now)", "in_order(restore(newer, now))")), (STEP, RENUMBER + STEP)],
        "new #1, new #2, remove #1, Undo, Redo", twice(new(1, 1), new(2, 2), gone(1), UNDO, REDO)),
    "opening_renumbers": ("Opening the project does", [(REOPENED, "      Sheet{in_order(now), Nil{}, Nil{}}\n"), (STEP, RENUMBER + STEP)],
        "new #1, new #2, remove #1, open again", twice(new(1, 1), new(2, 2), gone(1), REOPEN)),
    "places_in_a_list": ("Numbers are places in a list: removing closes the gap", [(REMOVED, "Version{renumber(without(things, kind, number), 1n), used})"), (ONE, RENUMBER.split("\ndef in_order")[0] + ONE)],
        "new #1, new #2, remove #1", twice(new(1, 1), new(2, 2), gone(1))),
    "forgets_after_fifty": ("What Undo can't reach any more is forgotten", [(KEPT, "      Sheet{kept(past, 49n, new), List.take(&2, Version, now <> past, limit()), Nil{}}"),
        ("new: Version, +now: Version, past: List<&2, Version>, future", "new: Version, +now: Version, +past: List<&2, Version>, future"), ("\n# A change is one step for Undo", FORGETS + "\n# A change is one step for Undo")],
        "new #1, new #2, remove #2, move #1 50 times, new #2", twice(new(1, 3), new(2, 1), gone(2), *moves(50), new(2, 2), number=2)),
    "highest_again": ("The highest number itself may be given again", [("Nat.is_le(number, n)", "Nat.is_lt(number, n)")],
        "new #1, remove #1, new #1", twice(new(1, 1), gone(1), new(1, 2))),
    # Law 2
    "nothing_can_be_added": ("Nothing can be added", [(CHECKS, "        False{},")],
        "one new thing on a new map", stuck()),
    "next_is_taken": ("The next number counts as used", [("Nat.is_le(number, n)", "Nat.is_le(number, 1n+n)")],
        "new #1, and one new thing", stuck(new(1, 1))),
    "one_at_a_time": ("Only one new thing goes into a change", [("Bool.not(claimed(claims, kind, number))", "List.is_empty(&2, Number, claims)")],
        "two new things in one stroke on a new map", stuck(things=2)),
    "offers_a_used_number": ("The game offers the number after the highest on the map", [(OFFER, "      1n+highest(numbers(things), kind)"), ("Sheet{Version{_, used}, _, _}:\n", "Sheet{Version{things, _}, _, _}:\n"), (NEXT, NUMBERS + NEXT)],
        "new #1, Undo, and one new thing", stuck(new(1, 1), UNDO)),
    "the_rest_is_lost": ("A new thing takes the place of everything else", [(NEW, "Version{[Thing{kind, number, which, state}], Number{kind, number} <> used})")],
        "new #1, and one new thing", stuck(new(1, 1))),
    "other_kinds_are_lost": ("A new side takes away the floor with the same number", [(NEW, NEW.replace("things, [", "by_number(things, number), [")), (ONE, """
def by_number(things: List<&2, Thing>, +number: Nat) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Thing{k, +n, which, state}, rest}:
      without.if(Nat.is_eq(n, number), Thing{k, n, which, state}, by_number(rest, number))
""" + ONE)],
        "new floor #1, and one new side", stuck(new(1, 1), kind=1)),
    "added_differently": ("What is added isn't what the tool made", [(NEW, NEW.replace("which, state}]", "which, 0n}]"))],
        "one new thing on a new map", stuck()),
    "full_after_fifty": ("With 50 steps for Undo, a change doesn't happen", [(KEPT, "      commit.full(past, 49n, new, now, past, future)"),
        ("new: Version, +now: Version, past: List<&2, Version>, future", "new: Version, +now: Version, +past: List<&2, Version>, future"), ("\n# A change is one step for Undo", FULL + "\n# A change is one step for Undo")],
        "new #1, move it 49 times, and one new thing", stuck(new(1, 1), *moves(49))),
    # Law 3
    "one_stays_behind": ("What moves leaves another one behind, with the same number", [(CHANGED, "Version{List.append(&2, Thing, things, picked(things, kind, number, state)), used})"), (ONE, PICKED + ONE)],
        "new #1, move it", moved(new(1, 1), MOVE, number=1)),
    "undo_beside": ("Undo puts the old things beside the new ones", [(UNDONE, UNDONE.replace("restore(", "beside(")), (STEP, BESIDE + STEP)],
        "new #1, new #2, Undo", moved(new(1, 1), new(2, 2), UNDO, number=1)),
    "listed_twice": ("The file has everything twice", [("case Sheet{now, _, _} Reopen{}:\n" + REOPENED, "case Sheet{Version{+things, used}, _, _} Reopen{}:\n      Sheet{Version{List.append(&2, Thing, things, things), used}, Nil{}, Nil{}}\n")],
        "new #1, open again", moved(new(1, 1), REOPEN, number=1)),
    "moving_renumbers": ("What moves gets the next free number", [("    case Set{+kind, +number, state} Version{+things, used}:", "    case Set{+kind, +number, +state} Version{+things, +used}:"),
        (CHANGED, "Version{renumbered(set(things, kind, number, state), kind, number, 1n+highest(used, kind)), Number{kind, 1n+highest(used, kind)} <> used})"), (ONE, RENUMBERED + ONE)],
        "new #1, move it", moved(new(1, 1), MOVE, number=2)),
    "undo_numbers_anew": ("What Undo brings back gets the next free numbers", [(UNDONE, UNDONE.replace("restore(older, now)", "anew(restore(older, now))")), (STEP, ANEW + STEP)],
        "new #1, remove it, Undo", moved(new(1, 1), gone(1), UNDO, number=2)),
    "redo_numbers_anew": ("What Redo brings back does", [(REDONE, REDONE.replace("restore(newer, now)", "anew(restore(newer, now))")), (STEP, ANEW + STEP)],
        "new #1, Undo, Redo", moved(new(1, 1), UNDO, REDO, number=2)),
    "opening_numbers_anew": ("After opening, everything has the next free numbers", [(REOPENED, "      Sheet{anew(now), Nil{}, Nil{}}\n"), (STEP, ANEW + STEP)],
        "new #1, open again", moved(new(1, 1), REOPEN, number=2)),
    "undo_changes_kinds": ("Undo brings floors back as portals", [(UNDONE, UNDONE.replace("restore(older, now)", "turned(restore(older, now))")), (STEP, PORTALS + STEP)],
        "new floor #1, new floor #2, Undo", moved(new(1, 1), new(2, 2), UNDO, number=1, kind=2)),
}


# Lines of statements.bend that are weakened below. They are the same in several definitions, so
# each edit begins with the name of its own.
def within(name, old, new):
    """An edit inside one definition: from its `def` to the next blank line."""
    return name, old, new


HIT = "Bool.and(M.is_it(k, n, kind, number), Nat.is_eq(w, which))"
WAS = "Bool.or(there(M.on(M.run(step <> before)), kind, number, which), was(before, kind, number, which))"

# Definitions of the laws with which they would say less, or something else. name: (what it would say, edits)
WEAKER = {
    "there, never": ("nothing is ever on the map", [within("there", f"Bool.or({HIT}, there(rest, kind, number, which))", "there(rest, kind, number, which)")]),
    "there, always": ("everything is on the map always", [within("there", "      False{}", "      True{}")]),
    "there, the first": ("only the oldest thing counts", [within("there", f"Bool.or({HIT}, there(rest, kind, number, which))", HIT)]),
    "there, which": ("any thing with that number counts", [within("there", HIT, "M.is_it(k, n, kind, number)")]),
    "there, kind": ("a floor counts as a side too", [within("there", "M.is_it(k, n, kind, number)", "Nat.is_eq(n, number)")]),
    "there, number": ("any number counts", [within("there", "M.is_it(k, n, kind, number)", "Nat.is_eq(k, kind)")]),
    "there, two": ("two copies of a thing cancel out", [within("there", f"Bool.or({HIT}, there(rest, kind, number, which))", f"Bool.xor({HIT}, there(rest, kind, number, which))")]),
    "was, now": ("only what is on the map now counts", [within("was", WAS, "there(M.on(M.run(step <> before)), kind, number, which)")]),
    "was, a new map": ("only the new map counts", [within("was", WAS, "was(before, kind, number, which)")]),
    "was, before": ("what is on the map now doesn't count", [within("was", "case Con{+step, +before}", "case Con{_, +before}"), within("was", WAS, "Bool.or(there(M.on(M.run(before)), kind, number, which), was(before, kind, number, which))")]),
    "was, since opening": ("what was before opening doesn't count",
        [within("was", "    case Con{+step, +before}:", "    case Con{M.Reopen{}, +before}:\n      there(M.on(M.run(before)), kind, number, which)\n    case Con{+step, +before}:")]),
    "was, not undone": ("what was before an Undo doesn't count",
        [within("was", "    case Con{+step, +before}:", "    case Con{M.Undo{}, +before}:\n      there(M.on(M.run(M.Undo{} <> before)), kind, number, which)\n    case Con{+step, +before}:")]),
    "was, not brought back": ("what Undo, Redo or opening gives doesn't count",
        [within("was", "    case Con{+step, +before}:", "".join(f"    case Con{{M.{step}{{}}, +before}}:\n      was(before, kind, number, which)\n" for step in ("Undo", "Redo", "Reopen")) + "    case Con{+step, +before}:")]),
    "was, the model's": ("a number counts only while the model has it in its list", [
        ("def was(", "def listed(map: M.Sheet, +kind: Nat, +number: Nat) -> Bool:\n  match map:\n    case M.Sheet{M.Version{_, used}, _, _}:\n      M.reached(used, kind, number)\n\ndef was("),
        within("was", WAS, "Bool.and(listed(M.run(step <> before), kind, number), " + WAS + ")")]),
    "numbered, none": ("nothing new is ever added", [within("numbered", "M.Thing{kind, number, which, state} <> numbered(rest, kind, 1n+number)", "numbered(rest, kind, number)")]),
    "numbered, one": ("only one thing is added", [within("numbered", "<> numbered(rest, kind, 1n+number)", "<> Nil{}")]),
    "numbered, the same": ("all new things get the same number", [within("numbered", "1n+number", "number")]),
    "numbered, which": ("it doesn't matter which thing is added", [within("numbered", "number, which, state}", "number, 0n, state}")]),
    "numbered, state": ("it doesn't matter where it is", [within("numbered", "number, which, state}", "number, which, 0n}")]),
    "add, nothing": ("the change adds nothing", [within("add", "M.Add{kind, number, which, state} <> add(rest)", "add(rest)")]),
    "add, one": ("the change adds one thing", [within("add", "<> add(rest)", "<> Nil{}")]),
    "add, kind": ("the change adds floors only", [within("add", "M.Add{kind, number", "M.Add{0n, number")]),
    "add, state": ("the change adds something else", [within("add", "which, state} <> add(rest)", "which, 0n} <> add(rest)")]),
    "add, twice": ("the change asks for everything twice", [within("add", "Con{M.Thing{kind, number, which, state}, rest}", "Con{M.Thing{+kind, +number, +which, +state}, rest}"),
        within("add", "M.Add{kind, number, which, state} <> add(rest)", "M.Add{kind, number, which, state} <> M.Add{kind, number, which, state} <> add(rest)")]),
    "offered, nothing": ("the game offers no numbers", [within("offered", "numbered(new, kind, M.next(M.run(history), kind))", "Nil{}")]),
    "offered, a new map": ("the numbers are those that a new map offers", [within("offered", "M.run(history)", "M.run(Nil{})")]),
    "offered, one further": ("the next number is left out", [within("offered", "M.next(M.run(history), kind)", "1n+M.next(M.run(history), kind)")]),
    "offered, floors": ("every kind gets the next floor's number", [within("offered", "M.next(M.run(history), kind)", "M.next(M.run(history), 0n)")]),
    "one_if, nothing": ("nothing counts", [within("one_if", "      1n\n", "      0n\n")]),
    "one_if, everything": ("everything counts", [within("one_if", "      0n", "      1n")]),
    "times, never": ("nothing is ever there", [within("times", f"Nat.add(one_if({HIT}), times(rest, kind, number, which))", "times(rest, kind, number, which)")]),
    "times, once": ("only the oldest thing counts", [within("times", f"Nat.add(one_if({HIT}), times(rest, kind, number, which))", f"one_if({HIT})")]),
    "times, at most once": ("two copies count as one", [("def times(", "def once(b: Bool, rest: Nat) -> Nat:\n  match b:\n    case True{}:\n      1n\n    case False{}:\n      rest\n\ndef times("),
        within("times", f"Nat.add(one_if({HIT}), times(rest, kind, number, which))", f"once({HIT}, times(rest, kind, number, which))")]),
    "times, which": ("any thing with that number counts", [within("times", HIT, "M.is_it(k, n, kind, number)")]),
    "times, kind": ("a floor counts as a side too", [within("times", "M.is_it(k, n, kind, number)", "Nat.is_eq(n, number)")]),
    "times, number": ("any number counts", [within("times", "M.is_it(k, n, kind, number)", "Nat.is_eq(k, kind)")]),
    "asked.in, nothing": ("no change ever asks for anything", [within("asked.in", f"Nat.add(one_if({HIT}), asked.in(rest, kind, number, which))", "asked.in(rest, kind, number, which)")]),
    "asked.in, the first": ("only the first new thing of a change counts", [within("asked.in", f"Nat.add(one_if({HIT}), asked.in(rest, kind, number, which))", f"one_if({HIT})")]),
    "asked.in, which": ("asking for that number for anything counts", [within("asked.in", HIT, "M.is_it(k, n, kind, number)")]),
    "asked.in, kind": ("asking for a side with that number counts too", [within("asked.in", "M.is_it(k, n, kind, number)", "Nat.is_eq(n, number)")]),
    "asked.in, number": ("asking for that thing with any number counts", [within("asked.in", "M.is_it(k, n, kind, number)", "Nat.is_eq(k, kind)")]),
    "asked.in, everything": ("every new thing counts", [within("asked.in", f"one_if({HIT})", "1n"), within("asked.in", "M.Add{k, n, w, _}", "M.Add{_, _, _, _}")]),
    "asked.in, twice": ("asking once counts twice", [within("asked.in", f"Nat.add(one_if({HIT}), asked.in(", f"Nat.add(Nat.add(one_if({HIT}), one_if({HIT})), asked.in("), within("asked.in", "M.Add{k, n, w, _}", "M.Add{+k, +n, +w, _}")]),
    "asked.in, moving": ("moving or removing a thing counts as asking for it", [within("asked.in", "    case Con{_, rest}:\n      asked.in(rest, kind, number, which)",
        "    case Con{M.Set{k, n, _}, rest}:\n      Nat.add(one_if(M.is_it(k, n, kind, number)), asked.in(rest, kind, number, which))\n    case Con{M.Remove{k, n}, rest}:\n      Nat.add(one_if(M.is_it(k, n, kind, number)), asked.in(rest, kind, number, which))")]),
    "asked, nothing": ("no change ever asks for anything", [within("asked", "Nat.add(asked.in(edits, kind, number, which), asked(before, kind, number, which))", "asked(before, kind, number, which)")]),
    "asked, the latest": ("only the latest change counts", [within("asked", "Nat.add(asked.in(edits, kind, number, which), asked(before, kind, number, which))", "asked.in(edits, kind, number, which)")]),
    "asked, Undo": ("Undo, Redo and opening ask for everything again", [within("asked", "    case Con{_, before}:\n      asked(before, kind, number, which)", "    case Con{_, before}:\n      1n+asked(before, kind, number, which)")]),
    "asked, always": ("everything was asked for once", [within("asked", "      0n", "      1n")]),
}

# The same for the model, where a law could become easier: with a map on which less happens.
TAMER = {
    "on": ("no map has anything on it", [within("on", "      things", "      Nil{}")]),
    "on, the oldest": ("only the oldest thing counts", [within("on", "      things", "      List.take(&2, Thing, things, 1n)")]),
    "run, nothing": ("nothing happens", [within("run", "step(run(before), latest)", "run(before)")]),
    "run, the latest": ("only the latest step happens", [within("run", "step(run(before), latest)", "step(Sheet{Version{Nil{}, Nil{}}, Nil{}, Nil{}}, latest)")]),
    "run, no opening": ("opening does nothing", [within("run", "    case Con{latest, before}:", "    case Con{Reopen{}, before}:\n      run(before)\n    case Con{latest, before}:")]),
    "next, always 1": ("the game always offers 1", [within("next", "1n+highest(used, kind)", "1n")]),
    "next, one further": ("the game leaves a number out", [within("next", "1n+highest(used, kind)", "2n+highest(used, kind)")]),
    "next, of floors": ("the game offers the next floor's number for every kind", [within("next", "highest(used, kind)", "highest(used, 0n)")]),
    "is_it, never": ("no thing is ever found", [within("is_it", "Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))", "False{}")]),
    "is_it, always": ("every thing is the one", [within("is_it", "Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))", "True{}")]),
    "is_it, kind": ("the kind doesn't matter", [within("is_it", "Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))", "Nat.is_eq(n, number)")]),
    "is_it, number": ("the number doesn't matter", [within("is_it", "Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))", "Nat.is_eq(k, kind)")]),
    "has, never": ("no number is ever on the map", [within("has", "Bool.or(is_it(k, n, kind, number), has(rest, kind, number))", "has(rest, kind, number)")]),
    "has, the first": ("only the oldest thing counts", [within("has", "Bool.or(is_it(k, n, kind, number), has(rest, kind, number))", "is_it(k, n, kind, number)")]),
    "has, always": ("every number is on the map", [within("has", "      False{}", "      True{}")]),
    "reached, always": ("every number was given out", [within("reached", "      False{}", "      True{}")]),
    "reached, never": ("no number was given out", [within("reached", "Bool.or(Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n)), reached(rest, kind, number))", "reached(rest, kind, number)")]),
    "reached, the same": ("a lower number than the highest is free", [within("reached", "Nat.is_le(number, n)", "Nat.is_eq(number, n)")]),
    "reached, kind": ("the kinds share their numbers", [within("reached", "Bool.and(Nat.is_eq(k, kind), Nat.is_le(number, n))", "Nat.is_le(number, n)")]),
    "highest, 0": ("the highest is always 0", [within("highest", "Nat.max(Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n), highest(rest, kind))", "highest(rest, kind)")]),
    "highest, the latest": ("the latest number counts as the highest", [within("highest", "Nat.max(Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n), highest(rest, kind))", "Bool.pick(Nat, Nat.is_eq(k, kind), n, highest(rest, kind))")]),
    "highest, of all": ("the highest of all kinds counts", [within("highest", "Bool.pick(Nat, Nat.is_eq(k, kind), n, 0n)", "n")]),
    "highest, the sum": ("the numbers are added up", [within("highest", "Nat.max(", "Nat.add(")]),
    "set": ("nothing ever moves", [within("set", "Bool.pick(Nat, is_it(k, n, kind, number), state, old)", "old")]),
    "without": ("nothing is ever removed", [within("without", "without.if(is_it(k, n, kind, number), Thing{k, n, which, state}, without(rest, kind, number))", "Thing{k, n, which, state} <> without(rest, kind, number)")]),
    "without, everything": ("removing one thing removes all", [within("without", "without.if(is_it(k, n, kind, number), Thing{k, n, which, state}, without(rest, kind, number))", "Nil{}")]),
    "only_if": ("every edit is refused", [within("only_if", "      Some{map}", "      None{}")]),
    "claimed": ("a change may give out a number twice, if nothing has it", [within("claimed", "Bool.or(is_it(k, n, kind, number), claimed(rest, kind, number))", "claimed(rest, kind, number)")]),
    "claimed, always": ("one new thing a change", [within("claimed", "Bool.or(is_it(k, n, kind, number), claimed(rest, kind, number))", "True{}")]),
    "claim": ("the change doesn't remember what it gave out", [within("claim", "      Number{kind, number} <> claims", "      claims")]),
    "all_of": ("only the first edit of a change happens", [within("all_of", "all_of(rest, one(edit, map, claims, before), claim(edit, claims), before)", "one(edit, map, claims, before)")]),
    "all_of, refused": ("a refused edit is left out, and the rest happens", [within("all_of", "    case _ None{}:\n      None{}", "    case _ None{}:\n      Some{Version{Nil{}, before}}")]),
    "change": ("every change is refused", [within("change", "all_of(edits, Some{Version{things, used}}, Nil{}, used)", "None{}")]),
    "same, always": ("every change counts as none", [within("same", "Bool.and(same_things(things, others), same_numbers(used, numbers))", "True{}")]),
    "same, never": ("a change that changes nothing is a step for Undo", [within("same", "Bool.and(same_things(things, others), same_numbers(used, numbers))", "False{}")]),
    "same, only things": ("a change that only uses up a number is none", [within("same", "Bool.and(same_things(things, others), same_numbers(used, numbers))", "same_things(things, others)")]),
    "same, only numbers": ("a change that uses up no number is none", [within("same", "Bool.and(same_things(things, others), same_numbers(used, numbers))", "same_numbers(used, numbers)")]),
    "limit": ("Undo goes back 5 steps", [within("limit", "  50n", "  5n")]),
    "restore, the old numbers": ("Undo and Redo forget the numbers given out since", [within("restore", "List.append(&2, Number, since, used)", "used"), within("restore", "Version{_, since}", "Version{_, _}")]),
    "restore, the new numbers": ("Undo and Redo keep only the numbers from now", [within("restore", "List.append(&2, Number, since, used)", "since"), within("restore", "Version{things, used} Version{_, since}", "Version{things, _} Version{_, since}")]),
    "restore, nothing": ("Undo and Redo change nothing", [within("restore", "      Version{things, List.append(&2, Number, since, used)}", "      Version{others, List.append(&2, Number, since, used)}"), within("restore", "Version{things, used} Version{_, since}", "Version{_, used} Version{others, since}")]),
    "undo": ("Undo does nothing", [within("undo", "Sheet{restore(older, now), past, now <> future}", "Sheet{now, older <> past, future}")]),
    "redo": ("Redo does nothing", [within("redo", "Sheet{restore(newer, now), now <> past, future}", "Sheet{now, past, newer <> future}")]),
    "step, Reopen": ("opening does nothing", [within("step", "    case Sheet{now, _, _} Reopen{}:\n      Sheet{now, Nil{}, Nil{}}", "    case map Reopen{}:\n      map")]),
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


def check(bend, folder, name, *flags):
    run = subprocess.run([bend, f"{name}.bend", *(flags or ["--check-only"])], cwd=folder,
        capture_output=True, text=True, env={**os.environ, "BEND_NO_TELEMETRY": "1"})
    out = run.stdout + run.stderr
    return run.returncode == 0 and out.startswith("ALL PROOFS CHECK"), out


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
    """This case's refutation beside this model and these definitions."""
    law, body = CASES[name][3]
    refuted = ("import Base\nimport ./subject.bend as M\nimport ./statements.bend as L\nimport ./refute.bend as R\n\n"
        f"def refuted(claim: {law}()) -> Empty:\n  {body}\n")
    return fill(folder / name, [HERE / "refute.bend"], {name: refuted, "subject": subject, "statements": without_laws(statements)})


def main():
    part = sys.argv[2] if len(sys.argv) > 2 else ""
    if part not in ("models", "definitions", "verdict", "table", "write") or len(sys.argv) != (4 if part == "write" else 3):
        sys.exit(__doc__)
    bend = sys.argv[1]
    package = sorted(PACKAGE.glob("*.bend"))
    subject = (PACKAGE / "subject.bend").read_text()
    statements = (PACKAGE / "statements.bend").read_text()
    broken = {name: edited(subject, case[1]) for name, case in CASES.items()}
    number = {name: ["R.Never_twice", "R.Next_works", "R.Keeps_number"].index(case[3][0]) + 1 for name, case in CASES.items()}
    if part == "table":
        print("| Law | Changed | What happens |\n| --- | --- | --- |")
        for name, (what, _, story, _) in CASES.items():
            print(f"| {number[name]} | {what} | {story} |")
        return
    if part == "write":
        for name in CASES:
            print(put(pathlib.Path(sys.argv[3]), name, broken[name], statements))
        return
    failed = []

    def report(name, good, line, out):
        print(f"{'ok ' if good else 'BAD'} {line}", flush=True)
        if not good:
            failed.append(name)
            print(out)

    with tempfile.TemporaryDirectory() as scratch:
        scratch = pathlib.Path(scratch)
        if part != "definitions":
            flags = ["--verdict"] if part == "verdict" else []
            good, out = check(bend, fill(scratch / "law", [*package, HERE / "refute.bend", HERE / "law_is.bend"], {}), "law_is", *flags)
            report("law_is", good, "the claims that are refuted are the laws (law_is)", out)
            for name, (what, _, story, _) in CASES.items():
                false, out = check(bend, put(scratch / "broken", name, broken[name], statements), name, *flags)
                real, said = check(bend, put(scratch / "real", name, subject, statements), name)
                report(name, false and not real and place(said) == "refuted", f"law {number[name]} is false: {what}. {story[0].upper()}{story[1:]} ({name})",
                    "it also checks against the real model" if real else out if not false else said)
            print(f"{len(CASES)} broken models")
        else:
            examples = (PACKAGE / "examples.bend").read_text()
            # The stories by themselves, without the proof.
            stories = re.sub(r"(?m)^import ./(files|proof).bend .*\n", "", examples[:examples.index("# 7. The laws themselves")])
            for file, text, cases in ("statements", statements, WEAKER), ("subject", subject, TAMER):
                for count, (name, (what, edits)) in enumerate(cases.items()):
                    weak = edited(text, edits)
                    if weak == text:
                        sys.exit(f"{name} changes nothing")
                    folder = fill(scratch / f"{file}{count}", package, {file: weak})
                    alone = fill(scratch / f"{file}{count}" / "alone", [], {"stories": stories,
                        "subject": subject, "statements": without_laws(statements), file: without_laws(weak)})
                    good, out = check(bend, alone, "statements")
                    if not good:
                        report(name, False, f"{file}.bend, {name}: this isn't Bend any more", out)
                        continue
                    where = []
                    for entry, at, said in ("proof", folder, "The proof stops at {}."), ("stories", alone, "The story {} is false."):
                        good, out = check(bend, at, entry)
                        if not good:
                            where.append(said.format(place(out)))
                    if file == "statements" and not any("is false" in line for line in where):
                        for case in CASES:
                            if not check(bend, put(scratch / f"less{count}", case, broken[case], weak), case)[0]:
                                where.append(f"The laws no longer refuse {case}.")
                                break
                    report(name, bool(where), f"{file}.bend, {name}: {what}. {' '.join(where)}", "nothing notices it")
            print(f"{len(WEAKER)} and {len(TAMER)} weakened definitions")
    sys.exit(f"failed: {failed}" if failed else 0)


if __name__ == "__main__":
    main()
