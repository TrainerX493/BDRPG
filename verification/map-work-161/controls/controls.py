#!/usr/bin/env python3
"""Show that the law is false for broken models, and that its words can't be weakened unnoticed.

    python3 -IB controls.py BEND models|verdict|definitions|write DIR

BEND is the pinned bend.

models: each case below edits subject.bend. Its refutation derives Empty from the unchanged statement
of the law, at one written-out history. It must check against the broken model, and must not check
against the real one. law_is.bend shows that the refuted claim is the law. `verdict` also has the
pinned kernel check each refutation (Lean on PATH).

definitions: each entry of WEAKER and TAMER edits one definition that the law uses. The unchanged
proof or the examples must refuse it, or one of the refutations must stop going through.

write: put each case into DIR/NAME, to read it or run it by hand.
"""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
PACKAGE = HERE.parent


def row(now, undos="", redos=""):
    return f"Some{{L.Row{{{now}n, [{undos}], [{redos}]}}}}"


def down(first, last):
    return ", ".join(f"{n}n" for n in range(first, last - 1, -1))


# Places in subject.bend that several cases change.
KEEP = "  keep(maps, open, new, used(new, last), waiting)"
CHECK = "Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, number(at(Sheet, maps, open))))"
CANCEL = "    case World{+maps, +open, +last, +waiting} Cancel{}:\n      World{maps, open, last, Nothing{}}\n"
FRESH = "      Sheet{Version{0n, content}, Nil{}, Nil{}} <> fresh(rest)"
RUN = "World{fresh(start), 0n, 0n, Nothing{}}"
GO = "      World{maps, map, last, no_drag(waiting)}"
DRAWN = "      edit(maps, open, result, last, Nothing{})\n    case waiting:\n      World{maps, open, last, waiting}"
SAID = "      edit(maps, open, result, last, Nothing{})\n    case False{}:\n      World{maps, open, last, Nothing{}}"
NO_UNDO = "    case Drag{}:\n      World{maps, open, last, Nothing{}}\n    case waiting:\n      keep("
REDO = "      undo(maps, open, last, waiting, True{})"
FORWARD = "      Some{Sheet{newer, now <> past, future}}"
GRAB = "Grab{}:\n      World{maps, open, last, Drag{}}"
# And the headings before which they add a definition.
CHANGE, KEEPS, COMMIT = "\ndef change(", "\n# The world with this new state", "\ndef commit.if("
UNDO, GOES, YES, STEP = ("\n# Undo and Redo during a drag only", "\n# Only for a map that is there.",
    "\n# Only if the same version", "\ndef step(w: World, step: Step) -> World:")
RELEASE = "\ndef release("

OR = """
def or(a: Maybe<&2, Sheet>, b: Maybe<&2, Sheet>) -> Sheet:
  match a b:
    case Some{x} _:
      x
    case None{} Some{y}:
      y
    case None{} None{}:
      Sheet{Version{0n, 0n}, Nil{}, Nil{}}
"""
SWEEP = """
def sweep(map: Maybe<&2, Sheet>) -> Maybe<&2, Sheet>:
  match map:
    case Some{Sheet{now, past, _}}:
      Some{Sheet{now, past, Nil{}}}
    case None{}:
      None{}
"""
SWEEP_ALL = """
def sweep(maps: List<&2, Sheet>) -> List<&2, Sheet>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{Sheet{now, past, _}, rest}:
      Sheet{now, past, Nil{}} <> sweep(rest)
"""
SHOW = """
def show(w: World, shown: Nat) -> World:
  match w:
    case World{maps, _, last, waiting}:
      World{maps, shown, last, waiting}
"""
BEHIND = """
def behind(+map: Nat, n: Nat, +maps: List<&2, Sheet>, +last: Nat, result: Maybe<&2, Nat>) -> World:
  yes.if(Nat.is_eq(n, number(at(Sheet, maps, map))), maps, map, last, result)
"""
AGAIN = """
def again(w: World, waiting: Waiting) -> World:
  match w:
    case World{maps, open, last, _}:
      World{maps, open, last, waiting}
"""
PUSH = """
def room(+full: Bool, now: Version, past: List<&2, Version>) -> List<&2, Version>:
  match full:
    case True{}:
      past
    case False{}:
      now <> past

def push(now: Version, +past: List<&2, Version>) -> List<&2, Version>:
  room(Nat.is_eq(List.length(&2, Version, past), 50n), now, past)
"""
DREW = """
def drew(+maps: List<&2, Sheet>, +open: Nat, result: Maybe<&2, Nat>, +last: Nat) -> World:
  match result:
    case None{}:
      World{maps, open, last, Drag{}}
    case Some{new}:
      edit(maps, open, Some{new}, last, Nothing{})
"""
FORGET = """
def forget(maps: List<&2, Sheet>, open: Nat) -> List<&2, Sheet>:
  match maps open:
    case Nil{} _:
      Nil{}
    case Con{Sheet{now, _, future}, rest} 0n:
      Sheet{now, Nil{}, future} <> rest
    case Con{map, rest} 1n+open:
      map <> forget(rest, open)
"""


def before(heading, definition):
    return heading, definition + heading


# name: (the point of the law that is false, what is wrong, the edits, what happened so far, the
#        step, the map, its row then, its row by the law, how a Yes breaks the law)
# A number of steps stands for as many changes of map 0, to 11, 12 and so on.
# The last one is None for all but a Yes. "map" and "content": the map isn't the one that was asked
# about, or doesn't hold what it held then. ("sure", R): nothing has changed the map since, and its
# row was R, so the Yes had to do what the question said.
CASES = {
    "there_are_no_maps": (1, "the project opens without its maps", [(FRESH, "      Nil{}")],
        "", None, 0, "None{}", row(10), None),
    "every_map_opens_empty": (1, "every map opens empty",
        [("    case Con{content, rest}:\n" + FRESH, "    case Con{_, rest}:\n" + FRESH.replace("content", "0n"))],
        "", None, 0, row(0), row(10), None),
    "maps_open_in_each_others_place": (1, "the maps open in each other's place",
        [(RUN, RUN.replace("fresh(start)", "List.reverse(&2, Sheet, fresh(start))"))],
        "", None, 0, row(20), row(10), None),
    "undo_before_the_first_change": (1, "a map opens with something to undo",
        [(FRESH, FRESH.replace("content}, Nil{}", "content}, [Version{1n, 99n}]")), (RUN, RUN.replace("0n, 0n", "0n, 1n"))],
        "", None, 0, row(10, "99n"), row(10), None),

    "edit_goes_to_map_0": (2, "a change goes to map 0",
        [("change(at(Sheet, maps, open), result, 1n+last)", "change(at(Sheet, maps, 0n), result, 1n+last)"),
         (KEEP, "  World{put(Sheet, maps, 0n, or(new, at(Sheet, maps, 0n))), open, used(new, last), waiting}"),
         before(CHANGE, OR)],
        "M.Open{1n}", "M.Edit{Some{21n}}", 1, row(20), row(21, "20n"), None),
    "undo_goes_to_map_0": (2, "Undo goes to map 0",
        [("      keep(maps, open, turn(at(Sheet, maps, open), forwards), last, waiting)",
          "      show(keep(maps, 0n, turn(at(Sheet, maps, 0n), forwards), last, waiting), open)"), before(UNDO, SHOW)],
        "M.Edit{Some{11n}}, M.Open{1n}", "M.Undo{}", 0, row(10, "", "11n"), row(11, "10n"), None),
    "redo_goes_to_map_0": (2, "Redo goes to map 0",
        [(REDO, "      show(undo(maps, 0n, last, waiting, True{}), open)"), before(STEP, SHOW)],
        "M.Edit{Some{11n}}, M.Undo{}, M.Open{1n}", "M.Redo{}", 0, row(11, "10n"), row(10, "", "11n"), None),
    "drag_goes_to_the_next_map": (2, "a drag goes on after another map is opened",
        [(GO, "      World{maps, map, last, waiting}")],
        "M.Grab{}, M.Open{1n}", "M.Release{Some{21n}}", 1, row(21, "20n"), row(20), None),
    "yes_goes_to_the_open_map": (2, "a Yes goes to whatever map is open",
        [(CHECK, "Nat.is_eq(n, number(at(Sheet, maps, open)))")],
        "M.Ask{Some{11n}}, M.Open{1n}", "M.Yes{}", 1, row(11, "20n"), row(20), "map"),
    "yes_edits_its_map_behind_the_screen": (2, "a Yes changes its map while another one is open",
        [(f"      yes.if({CHECK}, maps, open, last, result)", "      show(behind(map, n, maps, last, result), open)"),
         ("\ndef yes(", SHOW + BEHIND + "\ndef yes(")],
        "M.Ask{Some{11n}}, M.Open{1n}", "M.Yes{}", 0, row(11, "10n"), row(10), None),
    "an_edit_clears_redo_of_every_map": (2, "a change clears Redo of every map",
        [("      World{put(Sheet, maps, open, map), open, last, waiting}",
          "      World{put(Sheet, sweep(maps), open, map), open, last, waiting}"), before(KEEPS, SWEEP_ALL)],
        "M.Edit{Some{11n}}, M.Undo{}, M.Open{1n}", "M.Edit{Some{21n}}", 0, row(10), row(10, "", "11n"), None),
    "opening_clears_redo": (2, "opening a map clears Redo of the last one",
        [before(GOES, OR + SWEEP), ("there: Bool, maps: List<&2, Sheet>, open: Nat", "there: Bool, +maps: List<&2, Sheet>, +open: Nat"),
         (GO, "      keep(put(Sheet, maps, open, or(sweep(at(Sheet, maps, open)), None{})), map, None{}, last, no_drag(waiting))")],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Open{1n}", 0, row(10), row(10, "", "11n"), None),
    "a_map_that_isnt_there_opens": (2, "a map that isn't there opens, and changes go nowhere",
        [("is_some(Sheet, at(Sheet, maps, map)), maps", "True{}, maps")],
        "M.Open{2n}", "M.Edit{Some{11n}}", 0, row(10), row(11, "10n"), None),
    "only_the_first_map_opens": (2, "only the first map can be opened, and changes go there",
        [("    case Con{content, rest}:\n" + FRESH, "    case Con{content, _}:\n      [Sheet{Version{0n, content}, Nil{}, Nil{}}]")],
        "M.Open{1n}", "M.Edit{Some{11n}}", 0, row(11, "10n"), row(10), None),

    "nothing_happens": (3, "a change does nothing", [(KEEP, "  World{maps, open, used(new, last), waiting}")],
        "", "M.Edit{Some{11n}}", 0, row(10), row(11, "10n"), None),
    "edit_keeps_redo": (3, "a change leaves the old Redo",
        [("past: List<&2, Version>, new: Version)", "past: List<&2, Version>, future: List<&2, Version>, new: Version)"),
         ("limit()), Nil{}}}", "limit()), future}}"), ("    case Sheet{Version{n, +old}, past, _} Some", "    case Sheet{Version{n, +old}, past, future} Some"),
         ("Version{n, old}, past, Version{number", "Version{n, old}, past, future, Version{number")],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Edit{Some{12n}}", 0, row(12, "10n", "11n"), row(12, "10n"), None),
    "undo_goes_back_49": (3, "Undo keeps 49 steps", [("  50n", "  49n")],
        49, "M.Edit{Some{60n}}", 0, row(60, down(59, 11)), row(60, down(59, 10)), None),
    "undo_goes_back_51": (3, "Undo keeps 51 steps", [("  50n", "  51n")],
        50, "M.Edit{Some{61n}}", 0, row(61, down(60, 10)), row(61, down(60, 11)), None),
    "the_51st_change_cant_be_undone": (3, "with 50 steps for Undo, a change doesn't become one",
        [before(COMMIT, PUSH), ("first(Version, now <> past, limit())", "push(now, past)")],
        50, "M.Edit{Some{61n}}", 0, row(61, down(59, 10)), row(61, down(60, 11)), None),

    "equal_edit_is_a_step": (4, "a change that gives what is there is a step for Undo",
        [("    case True{}:\n      None{}\n    case False{}:\n      Some{Sheet{new,", "    case _:\n      Some{Sheet{new,")],
        "", "M.Edit{Some{10n}}", 0, row(10, "10n"), row(10), None),
    "refused_edit_clears_redo": (4, "a refused change clears Redo",
        [("    case _ None{}:\n      None{}\n    case Sheet{Version{n,",
          "    case Sheet{now, past, _} None{}:\n      Some{Sheet{now, past, Nil{}}}\n    case Sheet{Version{n,")],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Edit{None{}}", 0, row(10), row(10, "", "11n"), None),

    "release_without_a_drag": (5, "letting go changes the map without a drag",
        [(DRAWN, DRAWN.replace("World{maps, open, last, waiting}", "edit(maps, open, result, last, waiting)"))],
        "", "M.Release{Some{11n}}", 0, row(11, "10n"), row(10), None),
    "release_after_escape": (5, "a drag goes on after Escape", [(CANCEL, CANCEL.replace("Nothing{}", "waiting"))],
        "M.Grab{}, M.Cancel{}", "M.Release{Some{11n}}", 0, row(11, "10n"), row(10), None),
    "undo_during_a_drag": (5, "Undo during a drag also undoes", [(NO_UNDO, "    case waiting:\n      keep(")],
        "M.Edit{Some{11n}}, M.Grab{}", "M.Undo{}", 0, row(10, "", "11n"), row(11, "10n"), None),
    "undo_leaves_the_drag_on": (5, "a drag goes on after Undo",
        [(NO_UNDO, NO_UNDO.replace("Nothing{}", "Drag{}"))],
        "M.Grab{}, M.Undo{}", "M.Release{Some{11n}}", 0, row(11, "10n"), row(10), None),
    "redo_during_a_drag": (5, "Redo during a drag also redoes", [(REDO, REDO.replace("waiting", "no_drag(waiting)"))],
        "M.Edit{Some{11n}}, M.Undo{}, M.Grab{}", "M.Redo{}", 0, row(11, "10n"), row(10, "", "11n"), None),
    "redo_leaves_the_drag_on": (5, "a drag goes on after Redo",
        [before(STEP, AGAIN), (REDO, "      again(undo(maps, open, last, waiting, True{}), waiting)")],
        "M.Grab{}, M.Redo{}", "M.Release{Some{11n}}", 0, row(11, "10n"), row(10), None),
    "a_refused_drag_goes_on": (5, "a drag that drew nothing allowed goes on",
        [("    case Drag{}:\n      edit(maps, open, result, last, Nothing{})", "    case Drag{}:\n      drew(maps, open, result, last)"),
         before(RELEASE, DREW)],
        "M.Grab{}, M.Release{None{}}", "M.Release{Some{11n}}", 0, row(11, "10n"), row(10), None),

    "yes_does_nothing": (6, "a Yes does nothing", [(CHECK, "False{}")],
        "M.Ask{Some{11n}}", "M.Yes{}", 0, row(10), row(11, "10n"), ("sure", row(10))),
    "yes_to_an_older_version": (6, "a Yes counts though the map has changed", [(CHECK, "Nat.is_eq(map, open)")],
        "M.Ask{Some{11n}}, M.Edit{Some{12n}}", "M.Yes{}", 0, row(11, "12n, 10n"), row(12, "10n"), "content"),
    "numbers_come_again": (6, "every change has the same number", [("    case Some{_}:\n      1n+last", "    case Some{_}:\n      last")],
        "M.Edit{Some{12n}}, M.Ask{Some{13n}}, M.Edit{Some{14n}}", "M.Yes{}", 0, row(13, "14n, 12n, 10n"), row(14, "12n, 10n"), "content"),
    "a_number_comes_again_after_undo": (6, "a number comes again after Undo",
        [("change(at(Sheet, maps, open), result, 1n+last)", "change(at(Sheet, maps, open), result, 1n+number(at(Sheet, maps, open)))")],
        "M.Edit{Some{12n}}, M.Ask{Some{13n}}, M.Undo{}, M.Edit{Some{14n}}", "M.Yes{}", 0, row(13, "14n, 10n"), row(14, "10n"), "content"),
    "a_late_yes_clears_redo": (6, "a Yes that comes too late clears Redo",
        [(SAID, SAID.replace("World{maps, open, last, Nothing{}}", "keep(maps, open, sweep(at(Sheet, maps, open)), last, Nothing{})")),
         before(YES, SWEEP)],
        "M.Edit{Some{12n}}, M.Ask{Some{13n}}, M.Undo{}", "M.Yes{}", 0, row(10), row(10, "", "12n"), "content"),
    "yes_after_a_no": (6, "No leaves the question open", [(CANCEL, CANCEL.replace("Nothing{}", "waiting"))],
        "M.Ask{Some{11n}}, M.Cancel{}", "M.Yes{}", 0, row(11, "10n"), row(10), None),
    "one_question_two_yeses": (6, "Yes leaves the question open",
        [before(STEP, AGAIN), ("      yes(maps, open, last, waiting)", "      again(yes(maps, open, last, waiting), waiting)")],
        "M.Ask{Some{11n}}, M.Yes{}, M.Undo{}", "M.Yes{}", 0, row(11, "10n"), row(10, "", "11n"), None),
    "yes_forgets_the_steps_before": (6, "a Yes throws the steps for Undo away",
        [(SAID, SAID.replace("edit(maps,", "edit(forget(maps, open),")), before(YES, FORGET)],
        "M.Edit{Some{12n}}, M.Ask{Some{11n}}", "M.Yes{}", 0, row(11, "12n"), row(11, "12n, 10n"), ("sure", row(12, "10n"))),
    "letting_go_closes_the_question": (6, "letting go closes a question that came up during the drag",
        [(DRAWN, DRAWN.replace("case waiting:\n      World{maps, open, last, waiting}", "case _:\n      World{maps, open, last, Nothing{}}"))],
        "M.Grab{}, M.Ask{Some{11n}}, M.Release{Some{12n}}", "M.Yes{}", 0, row(10), row(11, "10n"), ("sure", row(10))),
    "a_refused_change_closes_the_question": (6, "a change that does nothing closes the question",
        [("      edit(maps, open, result, last, no_drag(waiting))", "      edit(maps, open, result, last, Nothing{})")],
        "M.Ask{Some{11n}}, M.Edit{None{}}", "M.Yes{}", 0, row(10), row(11, "10n"), ("sure", row(10))),
    "opening_a_map_closes_the_question": (6, "opening another map closes the question",
        [(GO, "      World{maps, map, last, Nothing{}}")],
        "M.Ask{Some{11n}}, M.Open{1n}, M.Open{0n}", "M.Yes{}", 0, row(10), row(11, "10n"), ("sure", row(10))),

    "undo_forgets": (7, "Undo leaves nothing to redo", [("      Some{Sheet{older, past, now <> future}}", "      Some{Sheet{older, past, future}}")],
        "M.Edit{Some{11n}}", "M.Undo{}", 0, row(10), row(10, "", "11n"), None),
    "redo_comes_back_in_the_wrong_order": (7, "Redo comes back in the wrong order",
        [("now <> future}}", "List.append(&2, Version, future, [now])}}")],
        "M.Edit{Some{11n}}, M.Edit{Some{12n}}, M.Undo{}", "M.Undo{}", 0, row(10, "", "12n, 11n"), row(10, "", "11n, 12n"), None),
    "redo_does_nothing": (7, "Redo does nothing", [(FORWARD, "      None{}")],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Redo{}", 0, row(10, "", "11n"), row(11, "10n"), None),
    "redo_forgets_the_rest": (7, "Redo leaves nothing more to redo", [(FORWARD, FORWARD.replace("future", "Nil{}"))],
        "M.Edit{Some{11n}}, M.Edit{Some{12n}}, M.Undo{}, M.Undo{}", "M.Redo{}", 0, row(11, "10n"), row(11, "10n", "12n"), None),
    "redo_cant_be_undone": (7, "Redo leaves nothing to undo", [(FORWARD, FORWARD.replace("now <> past", "past"))],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Redo{}", 0, row(11), row(11, "10n"), None),

    "cancel_clears_redo": (8, "Escape or No clears Redo",
        [before(STEP, SWEEP), (CANCEL, CANCEL.replace("World{maps, open, last, Nothing{}}", "keep(maps, open, sweep(at(Sheet, maps, open)), last, Nothing{})"))],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Cancel{}", 0, row(10), row(10, "", "11n"), None),
    "cancel_undoes": (8, "Escape or No undoes the last change",
        [(CANCEL, CANCEL.replace("World{maps, open, last, Nothing{}}", "undo(maps, open, last, Nothing{}, False{})"))],
        "M.Edit{Some{11n}}", "M.Cancel{}", 0, row(10, "", "11n"), row(11, "10n"), None),
    "a_new_drag_clears_redo": (8, "a new drag clears Redo",
        [before(STEP, SWEEP), (GRAB, "Grab{}:\n      keep(maps, open, sweep(at(Sheet, maps, open)), last, Drag{})")],
        "M.Edit{Some{11n}}, M.Undo{}", "M.Grab{}", 0, row(10), row(10, "", "11n"), None),
    "the_question_does_it": (8, "the question itself makes the change",
        [("World{maps, open, last, Question{open, number(at(Sheet, maps, open)), result}}", "edit(maps, open, result, last, Nothing{})")],
        "", "M.Ask{Some{11n}}", 0, row(11, "10n"), row(10), None),
}

# The refutations. `got` is the row in the broken model and `law` the one by the law.
BODY = {
    None: "  R.differ({got}, {law}, {{==}}, {{==}}, {claim})\n",
    "sure": "  R.differ({got}, {law}, {{==}}, {{==}}, R.right({either}, {promise}, {claim})({{==}})({untouched}))\n",
    "map": """  R.neither({same}, Pair({map}, Pair({shown}, {new})), R.left({either}, {promise}, {claim}),
    same => R.differ({got}, {law}, {{==}}, {{==}}, same),
    other => R.wrong_map(R.left({map}, Pair({shown}, {new}), other)))
""",
    "content": """  R.neither({same}, Pair({map}, Pair({shown}, {new})), R.left({either}, {promise}, {claim}),
    same => R.differ({got}, {law}, {{==}}, {{==}}, same),
    other => R.other_content({now}, {then}, {{==}},
      R.left({shown}, {new}, R.right({map}, Pair({shown}, {new}), other)), {{==}}))
""",
}


def long(count, step, got, law):
    """The same after many changes, with the world after each one."""
    text = "def after_0() -> List<&2, M.Step>:\n  Nil{}\n\n"
    text += "def world_0() -> {M.run(R.two(), after_0()) == M.World{[M.Sheet{M.Version{0n, 10n}, [], []}, M.Sheet{M.Version{0n, 20n}, [], []}], 0n, 0n, M.Nothing{}} : M.World}:\n  {==}\n"
    world = lambda n: (f"M.World{{[M.Sheet{{M.Version{{{n}n, {10 + n}n}}, [{', '.join(f'M.Version{{{i}n, {10 + i}n}}' for i in range(n - 1, -1, -1))}], []}}, "
        f"M.Sheet{{M.Version{{0n, 20n}}, [], []}}], 0n, {n}n, M.Nothing{{}}}}")
    for n in range(1, count + 1):
        change = f"M.Edit{{Some{{{10 + n}n}}}}"
        text += f"\ndef after_{n}() -> List<&2, M.Step>:\n  {change} <> after_{n - 1}()\n"
        text += f"\ndef world_{n}() -> {{M.run(R.two(), after_{n}()) == {world(n)} : M.World}}:\n"
        text += f"  R.next(after_{n - 1}(), {change}, {world(n - 1)}, world_{n - 1}())\n"
    return text + f"""
def refuted(claim: R.Law()) -> Empty:
  R.differ({got}, {law}, {{==}}, {{==}},
    R.then_edit(claim, after_{count}(), {world(count)}, {step.split("Some{")[1].rstrip("}")}, world_{count}(), {{==}}))
"""


def refutation(case):
    _, _, _, tape, step, number, got, law, how = case
    head = "import Base\nimport ./subject.bend as M\nimport ./statements.bend as L\nimport ./refute.bend as R\n\n"
    if isinstance(tape, int):
        return head + long(tape, step, got, law)
    history = f"{step} <> R.after([{tape}])" if step else "Nil{}"
    words = dict(got=got, law=law, claim=f"claim(R.two())({history})({number}n)")
    if how:
        # The parts of what the law says of this Yes. The second one is what it promises if every step
        # since the question left the map as it was. `was` is the row before the Yes.
        how, was = how if isinstance(how, tuple) else (how, law)
        now = was[len("Some{L.Row{"):].split(",")[0]
        then = "12n" if how == "content" and "Edit" in tape.split("M.Ask")[0] else "10n" if how == "content" else now
        asked = tape.split("Ask{")[1].split("}")[0] + "}"
        words |= dict(now=now, then=then, map=f"{{0n == {number}n : Nat}}",
            shown=f"{{Some{{{now}}} == Some{{{then}}} : Maybe<&2, Nat>}}", same=f"{{{got} == {was} : Maybe<&2, L.Row>}}",
            new=f"{{{got} == L.edited({asked}, {was}) : Maybe<&2, L.Row>}}")
        words["either"] = "Or({same}, Pair({map}, Pair({shown}, {new})))".format(**words)
        words["promise"] = f"({{0n == {number}n : Nat}} -> L.Untouched(R.after([{tape}]), R.two(), {number}n) -> {words['new']})"
        words["untouched"] = "Unit{}"
        for _ in range(tape.split("M.Ask")[1].count(", M.")):
            words["untouched"] = f"({{==}}, {words['untouched']})"
    return head + "def refuted(claim: R.Law()) -> Empty:\n" + BODY[how].format(**words)


# Lines of statements.bend that are weakened below.
ROW = "      Some{Row{now, contents(past), contents(future)}}"
AT = "  row.of(M.at(M.Sheet, maps(M.run(start, history)), map))"
OPENED = "      Some{Row{content, Nil{}, Nil{}}}"
OPEN = """  match history:
    case Nil{}:
      0n
    case Con{M.Open{+map}, before}:
      Bool.pick(Nat, has(start, map), map, open(start, before))
    case Con{_, before}:
      open(start, before)
"""
DRAGGING = """  match history:
    case Nil{}:
      False{}
    case Con{M.Grab{}, _}:
      True{}
    case Con{M.Yes{}, before}:
      dragging(start, before)
    case Con{M.Open{+map}, +before}:
      Bool.and(Nat.is_eq(open(start, M.Open{map} <> before), open(start, before)), dragging(start, before))
    case Con{_, _}:
      False{}
"""
OTHERS = "    case Con{M.Yes{}, before}:\n      dragging(start, before)\n"
ASKED = "      Some{Asked{result, before}}"
CLOSED = "    case Con{M.%s{}, _}:\n      None{}\n"
CLOSES = CLOSED % "Yes" + CLOSED % "Cancel"
LEAVES = "      Row{now, undos, redos}\n"
MAKES = "      Row{new, up_to(now <> undos, 50n), Nil{}}"
UNDONE = "    case Some{Row{now, Con{older, undos}, redos}}:\n      Some{Row{older, undos, now <> redos}}"
REDONE = "    case Some{Row{now, undos, Con{newer, redos}}}:\n      Some{Row{newer, now <> undos, redos}}"
SAME = "  Becomes(start, history, step, map, row(start, history, map))"
ASK_UNIT = "    case Con{M.Ask{_}, _}:\n      Unit\n    case Con{+step, +before}:"
STILL = "      Pair(Same(start, before, step, map), Untouched(before, start, map))"
NOTHING = "    case None{}:\n      Same(start, history, M.Yes{}, map)"
ABOUT = "          Pair({open(start, before) == map : Nat},\n            Pair("
HELD = "            Pair({now(row(start, history, map)) == now(row(start, before, map)) : Maybe<&2, Nat>},"
BECAME = "              Becomes(start, history, M.Yes{}, map, edited(result, row(start, history, map)))))),"
PROMISE = "{open(start, before) == map : Nat} -> Untouched(history, start, map) ->\n          Becomes(start, history, M.Yes{}, map, edited(result, row(start, history, map))))"
DID = "      Becomes(start, history, M.Edit{result}, map, edited(result, row(start, history, map)))"

# Definitions of the law with which it would say less, or something else. name: (what it would say, edits)
WEAKER = {
    "row.of, now": ("every map counts as empty", [(ROW, "      Some{Row{0n, contents(past), contents(future)}}")]),
    "row.of, undos": ("the steps for Undo don't count", [(ROW, "      Some{Row{now, Nil{}, contents(future)}}")]),
    "row.of, redos": ("the steps for Redo don't count", [(ROW, "      Some{Row{now, contents(past), Nil{}}}")]),
    "contents": ("no step for Undo or Redo counts", [("      content <> contents(rest)", "      Nil{}")]),
    "maps": ("no map counts", [("    case M.World{maps, _, _, _}:\n      maps", "    case M.World{_, _, _, _}:\n      Nil{}")]),
    "row": ("no map counts", [(AT, "  None{}")]),
    "row, map 0": ("only map 0 counts", [(AT, AT.replace(", map))", ", 0n))"))]),
    "row, now": ("what happened since the project was opened doesn't count", [(AT, AT.replace("(start, history)", "(start, Nil{})"))]),
    "opened": ("a project has no maps", [(OPENED, "      None{}")]),
    "opened, the model's": ("a project opens in whatever way the model opens it",
        [("  match start map:\n    case Nil{} _:\n      None{}\n    case Con{content, _} 0n:\n" + OPENED
          + "\n    case Con{_, rest} 1n+map:\n      opened(rest, map)", "  row(start, Nil{}, map)")]),
    "now": ("what the map held when the question came up doesn't count", [("      Some{now}\n", "      None{}\n")]),
    "has": ("every map is there", [("    case Nil{} _:\n      False{}\n    case Con{_, _} 0n:\n      True{}", "    case Nil{} _:\n      True{}\n    case Con{_, _} 0n:\n      True{}")]),
    "open": ("the first map is always open", [(OPEN, "  0n\n")]),
    "open, any": ("a map that isn't there can be open", [("Bool.pick(Nat, has(start, map), map, open(start, before))", "map")]),
    "open, the model's": ("the open map is whatever the model has open",
        [("def open(+start", "def shown(w: M.World) -> Nat:\n  match w:\n    case M.World{_, open, _, _}:\n      open\n\ndef open(+start"),
         (OPEN, "  shown(M.run(start, history))\n")]),
    "dragging, never": ("there are no drags", [("    case Con{M.Grab{}, _}:\n      True{}", "    case Con{M.Grab{}, _}:\n      False{}")]),
    "dragging, Escape": ("a drag goes on after Escape", [(OTHERS, OTHERS + OTHERS.replace("Yes", "Cancel"))]),
    "dragging, Undo": ("a drag goes on after Undo", [(OTHERS, OTHERS + OTHERS.replace("Yes", "Undo"))]),
    "dragging, Open": ("a drag goes on on another map",
        [("Bool.and(Nat.is_eq(open(start, M.Open{map} <> before), open(start, before)), dragging(start, before))", "dragging(start, before)")]),
    "dragging, the model's": ("a drag goes on whenever the model says so",
        [("def dragging(+start", "def drag_in(w: M.World) -> Bool:\n  match w:\n    case M.World{_, _, _, M.Drag{}}:\n      True{}\n    case _:\n      False{}\n\ndef dragging(+start"),
         (DRAGGING, "  drag_in(M.run(start, history))\n")]),
    "question": ("there are no questions", [(ASKED, "      None{}")]),
    "question, its answer": ("no question is about anything", [(ASKED, "      Some{Asked{None{}, before}}")]),
    "question, Yes": ("a question stays after a Yes", [(CLOSED % "Yes", "")]),
    "question, No": ("a question stays after a No", [(CLOSED % "Cancel", "")]),
    "question, Grab": ("a question stays during a new drag", [(CLOSED % "Grab" + CLOSES, CLOSES)]),
    "question, at once": ("only a Yes right away counts", [(CLOSES, CLOSES + "    case Con{M.Open{_}, _}:\n      None{}\n    case Con{M.Edit{_}, _}:\n      None{}\n")]),
    "up_to": ("Undo has no limit", [("    case Con{_, _} 0n:\n      Nil{}\n    case Con{item, rest} 1n+n:\n      item <> up_to(rest, n)",
        "    case Con{item, rest} 0n:\n      item <> rest\n    case Con{item, rest} 1n+n:\n      item <> up_to(rest, n)")]),
    "edited, the limit": ("Undo goes back as far as the model does", [("up_to(now <> undos, 50n)", "up_to(now <> undos, M.limit())")]),
    "edited, 49": ("Undo keeps 49 steps", [("up_to(now <> undos, 50n)", "up_to(now <> undos, 49n)")]),
    "edited, new": ("a change changes nothing", [(MAKES, "      Row{now, undos, redos}")]),
    "edited, undos": ("a change is no step for Undo", [(MAKES, "      Row{new, undos, Nil{}}")]),
    "edited, redos": ("a change leaves Redo", [(MAKES, MAKES.replace("Nil{}", "redos"))]),
    "edited, same": ("an equal change clears Redo", [(LEAVES, "      Row{now, undos, Nil{}}\n")]),
    "edited, refused": ("a refused change takes the map away", [("    case None{} row:\n      row", "    case None{} _:\n      None{}")]),
    "undone": ("Undo does nothing", [(UNDONE, UNDONE.replace("      Some{Row{older, undos, now <> redos}}", "      Some{Row{now, older <> undos, redos}}"))]),
    "undone, redos": ("Undo leaves nothing to redo", [(UNDONE, UNDONE.replace("now <> redos", "redos"))]),
    "redone": ("Redo does nothing", [(REDONE, REDONE.replace("      Some{Row{newer, now <> undos, redos}}", "      Some{Row{now, undos, newer <> redos}}"))]),
    "redone, undos": ("Redo leaves nothing to undo", [(REDONE, REDONE.replace("now <> undos", "undos"))]),
    "Becomes": ("nothing is said of the open map", [("  {row(start, step <> history, map) == new : Maybe<&2, Row>}", "  Unit")]),
    "Same": ("nothing is said of the other maps", [(SAME, "  Unit")]),
    "Same, now": ("nothing is said of Undo and Redo on the other maps",
        [(SAME, "  {now(row(start, step <> history, map)) == now(row(start, history, map)) : Maybe<&2, Nat>}")]),
    "Untouched": ("no map is ever untouched", [(ASK_UNIT, ASK_UNIT.replace("Unit", "Empty"))]),
    "Untouched, once": ("a map is untouched only right after the question", [(STILL, "      Empty")]),
    "Answers, no question": ("nothing is said of a Yes without a question", [(NOTHING, "    case None{}:\n      Unit")]),
    "Answers, what": ("nothing is said of what a Yes may do", [("        Or(Same(start, history, M.Yes{}, map),\n" + ABOUT + HELD.strip()[5:] + "\n" + BECAME, "        Unit,")]),
    "Answers, the map": ("a Yes may change another map than its own", [(ABOUT, ABOUT.replace("{open(start, before) == map : Nat}", "Unit"))]),
    "Answers, held": ("a Yes may count though the map has changed", [(HELD, "            Pair(Unit,")]),
    "Answers, becomes": ("a Yes may do anything to a map that it finds", [(BECAME, "              Unit))),")]),
    "Answers, promise": ("nothing is said of whether a Yes works", [(PROMISE, "Unit)")]),
    "Does, Edit": ("nothing is said of a change", [(DID, "      Unit")]),
    "Does, Release": ("nothing is said of letting go", [("      Becomes(start, history, M.Release{result}, map,\n        Bool.pick(Maybe<&2, Row>, dragging(start, history), edited(result, row(start, history, map)), row(start, history, map)))", "      Unit")]),
    "Does, Yes": ("nothing is said of a Yes", [("      Answers(question(history), start, history, map)", "      Unit")]),
    "Does, Undo": ("nothing is said of Undo", [("      Becomes(start, history, M.Undo{}, map,\n        Bool.pick(Maybe<&2, Row>, dragging(start, history), row(start, history, map), undone(row(start, history, map))))", "      Unit")]),
    "Does, Redo": ("nothing is said of Redo", [("      Becomes(start, history, M.Redo{}, map,\n        Bool.pick(Maybe<&2, Row>, dragging(start, history), row(start, history, map), redone(row(start, history, map))))", "      Unit")]),
    "Does, the rest": ("nothing is said of Escape, No, a new drag, a question or opening a map, on the open map",
        [("    case step:\n      Same(start, history, step, map)", "    case _:\n      Unit")]),
    "Choice, yes": ("nothing is said of the open map", [("    case True{}:\n      yes\n", "    case True{}:\n      Unit\n")]),
    "Choice, no": ("nothing is said of the other maps", [("    case False{}:\n      no\n", "    case False{}:\n      Unit\n")]),
    "Follows": ("the open map counts as another one, and the others as open", [("Choice(Nat.is_eq(map, open(start, history)),", "Choice(Bool.not(Nat.is_eq(map, open(start, history))),")]),
    "Keeps, first": ("nothing is said of a project as it opens", [("      {row(start, Nil{}, map) == opened(start, map) : Maybe<&2, Row>}", "      Unit")]),
    "Keeps, steps": ("nothing is said of any step", [("      Follows(start, before, step, map)", "      Unit")]),
}

# The same in subject.bend: a world in which less can go wrong.
TAMER = {
    "at": ("no map is there", [("    case Con{first, _} 0n:\n      Some{first}", "    case Con{_, _} 0n:\n      None{}")]),
    "at, the first": ("only the first map is there", [("      at(A, rest, i)", "      None{}")]),
    "put": ("no map ever changes", [("    case Con{_, rest} 0n:\n      new <> rest", "    case Con{first, rest} 0n:\n      first <> rest")]),
    "first": ("there is no Undo", [("      item <> first(A, rest, n)", "      Nil{}")]),
    "run, nothing": ("nothing happens", [("      step(run(start, before), latest)", "      run(start, before)")]),
    "run, the latest": ("only the latest step happens", [("      step(run(start, before), latest)", "      step(World{fresh(start), 0n, 0n, Nothing{}}, latest)")]),
    "fresh": ("a project has no maps", [(FRESH, "      Nil{}")]),
    "commit": ("every change is refused", [("      commit.if(Nat.is_eq(new, old), Version{n, old}, past, Version{number, new})", "      None{}")]),
    "limit": ("Undo goes back 5 steps", [("  50n", "  5n")]),
    "back": ("Undo does nothing", [("      Some{Sheet{older, past, now <> future}}", "      None{}")]),
    "forward": ("Redo does nothing", [("      Some{Sheet{newer, now <> past, future}}", "      None{}")]),
    "go": ("no other map can be opened", [(GO, "      World{maps, open, last, waiting}")]),
    "step, Grab": ("there are no drags", [("Grab{}:\n      World{maps, open, last, Drag{}}", "Grab{}:\n      World{maps, open, last, waiting}")]),
    "step, Ask": ("there are no questions", [("World{maps, open, last, Question{open, number(at(Sheet, maps, open)), result}}", "World{maps, open, last, waiting}")]),
    "step, Yes": ("a Yes does nothing", [("      yes(maps, open, last, waiting)", "      World{maps, open, last, Nothing{}}")]),
    "number": ("every version has the same number", [("    case Some{Sheet{Version{n, _}, _, _}}:\n      n", "    case Some{_}:\n      0n")]),
}


def without_laws(text):
    """statements.bend with its definitions only, so that nothing is left open."""
    return re.sub(r"(?m)^law .*\n(?:  .*\n?)*", "", text)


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


def fill(folder, sources, texts):
    folder.mkdir(parents=True, exist_ok=True)
    for source in sources:
        (folder / source.name).write_bytes(source.read_bytes())
    for name, text in texts.items():
        (folder / f"{name}.bend").write_text(text)
    return folder


def put(folder, name, subject, statements):
    """This case's refutation beside this model and these definitions."""
    return fill(folder / name, [HERE / "refute.bend"],
        {name: refutation(CASES[name]), "subject": subject, "statements": without_laws(statements)})


def main():
    part = sys.argv[2] if len(sys.argv) > 2 else ""
    if part not in ("models", "definitions", "verdict", "write") or len(sys.argv) != (4 if part == "write" else 3):
        sys.exit(__doc__)
    bend = sys.argv[1]
    package = sorted(PACKAGE.glob("*.bend"))
    subject = (PACKAGE / "subject.bend").read_text()
    statements = (PACKAGE / "statements.bend").read_text()
    broken = {name: edited(subject, case[2]) for name, case in CASES.items()}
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
            good, out = check(bend, fill(scratch / "law", [*package, HERE / "refute.bend", HERE / "law_is.bend"], {}), "law_is")
            report("law_is", good, "the claim that is refuted is the law (law_is)", out)
            flags = ["--verdict"] if part == "verdict" else []
            for name, (point, what, *_) in CASES.items():
                false, out = check(bend, put(scratch / "broken", name, broken[name], statements), name, *flags)
                real, said = check(bend, put(scratch / "real", name, subject, statements), name)
                report(name, false and not real and place(said) == "refuted", f"point {point} is false when {what} ({name})",
                    "it also checks against the real model" if real else out if not false else said)
            print(f"{len(CASES)} broken models")
        else:
            examples = (PACKAGE / "examples.bend").read_text()
            # The stories by themselves, without the proof.
            stories = examples[:examples.index("# 11. The law itself")].replace("import ./proof.bend as P\n", "")
            for file, text, cases in ("statements", statements, WEAKER), ("subject", subject, TAMER):
                for number, (name, (what, edits)) in enumerate(cases.items()):
                    weak = edited(text, edits)
                    folder = fill(scratch / f"{file}{number}", package, {file: weak})
                    alone = fill(scratch / f"{file}{number}" / "alone", [], {"stories": stories,
                        "subject": subject, "statements": without_laws(statements), file: without_laws(weak)})
                    good, out = check(bend, alone, "statements")
                    if not good:
                        report(name, False, f"{file}.bend, {name}: this isn't Bend any more", out)
                        continue
                    where = []
                    for entry, at, said in (("proof", folder, "The proof stops at {}."), ("stories", alone, "The story {} is false."),
                            ("examples", folder, "The example {} is false.")):
                        if entry != "examples" or not where:
                            good, out = check(bend, at, entry)
                            if not good:
                                where.append(said.format(place(out)))
                    if file == "statements" and not any("is false" in line for line in where):
                        for case in CASES:
                            if not check(bend, put(scratch / f"less{number}", case, broken[case], weak), case)[0]:
                                where.append(f"The law no longer refuses {case}.")
                                break
                    report(name, bool(where), f"{file}.bend, {name}: {what}. {' '.join(where)}", "nothing notices it")
            print(f"{len(WEAKER)} and {len(TAMER)} weakened definitions")
    sys.exit(f"failed: {failed}" if failed else 0)


if __name__ == "__main__":
    main()
