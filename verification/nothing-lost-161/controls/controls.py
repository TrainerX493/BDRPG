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
UP_LIST = """    case Con{Floor{n, at}, rest}:
      Floor{n, lifted(at, before, cells, height)} <> lift_floors(rest, before, cells, height)
"""
ERASED = "      Some{Version{erase(things, floors, sides), f, s, p}}"
ALONG = "Side{n, Bool.pick(Line, beside(floors, line), line, raise(line, height)), sort} <> lift_sides(rest, floors, height)"
NEITHER = "    case False{} False{}:\n      things\n    case False{} True{}:\n      end(no_start"
HERE_ALREADY = "    case True{} _:\n      things\n"
FREE_PLACE = "    case True{}:\n      None{}\n    case False{}:\n      Some{add_floor(False{}, map, place)}"
NEW_SIDE = "    case False{} False{} True{} Version{things, floors, +sides, portals}:\n      Some{"
SET = "Alone{k, n, Bool.pick(Nat, Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number)), state, old)} <>"
STEPPED = "      Sheet{new, List.take(&2, Version, now <> past, limit()), Nil{}}"
UNDONE = "      Sheet{restore(older, now), past, now <> future}"
REDONE = "      Sheet{restore(newer, now), now <> past, future}"
REOPENED = "    case Sheet{now, _, _} Reopen{}:\n      Sheet{now, Nil{}, Nil{}}"
ENDS = "      Bool.and(has(things, from), has(things, to))"
# Headings before which they add a definition.
ERASE, PASTE, ONE, REFUSED, STEP, NEXT = ("\n# Without the floors at these places", "\n# New floors at these places. None", "\n# ONE STEP\n",
    "\ndef commit(new: Maybe", "\ndef undo(sheet: Sheet)", "\n# A change is one step for Undo, and")

OVER = """
def same_cell(a: Place, b: Place) -> Bool:
  match a b:
    case Place{x, z, _} Place{y, w, _}:
      Bool.and(Nat.is_eq(x, y), Nat.is_eq(z, w))

def over(places: List<&2, Place>, +place: Place) -> Bool:
  match places:
    case Nil{}:
      False{}
    case Con{p, rest}:
      Bool.or(same_cell(p, place), over(rest, place))
"""
EAST = """
def east(place: Place) -> Place:
  match place:
    case Place{x, z, h}:
      Place{1n+x, z, h}
"""
CLEAR = """
def clear(map: Version, +place: Place) -> Version:
  match map:
    case Version{things, +floors, sides, portals}:
      Version{end(erase(things, [place], Nil{}), Floor{1n+floors, place}), 1n+floors, sides, portals}
"""
BARE = """
def bare(map: Version) -> Version:
  match map:
    case Version{_, f, s, p}:
      Version{Nil{}, f, s, p}
"""
FULL = """
def is_full(past: List<&2, Version>, n: Nat) -> Bool:
  match past n:
    case Nil{} _:
      False{}
    case Con{_, _} 0n:
      True{}
    case Con{_, rest} 1n+n:
      is_full(rest, n)

def full(yes: Bool, new: Version, past: List<&2, Version>) -> Sheet:
  match yes new:
    case True{} Version{things, f, s, p}:
      Sheet{Version{no_portal(things), f, s, p}, past, Nil{}}
    case False{} new:
      Sheet{new, past, Nil{}}
"""
NORTHWARD = """
def northward(things: List<&2, Thing>) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Start{floor, _}, rest}:
      Start{floor, 0n} <> northward(rest)
    case Con{thing, rest}:
      thing <> northward(rest)
"""
FIRST = """
def first(places: List<&2, Place>) -> List<&2, Place>:
  match places:
    case Nil{}:
      Nil{}
    case Con{place, _}:
      [place]
"""
SHIFTED = """
def shift.if(here: Bool, +n: Nat, at: Place) -> Thing:
  match here at:
    case True{} Place{_, z, h}:
      Floor{n, Place{Nat.add(100n, n), z, h}}
    case False{} at:
      Floor{n, at}

def shifted(things: List<&2, Thing>, +floors: List<&2, Place>) -> List<&2, Thing>:
  match things:
    case Nil{}:
      Nil{}
    case Con{Floor{n, +at}, rest}:
      shift.if(one_of(floors, at), n, at) <> shifted(rest, floors)
    case Con{thing, rest}:
      thing <> shifted(rest, floors)
"""
RELAID = """
def relaid(places: List<&2, Place>, map: Version) -> Version:
  match places map:
    case Nil{} map:
      map
    case Con{Place{+x, +z, +h}, rest} Version{+things, f, s, p}:
      relaid(rest, add_floor(stands(things, Place{x, z, 1n+h}), Version{things, f, s, p}, Place{x, z, 1n+h}))
"""


def no_more(name, pattern):
    """A definition that leaves out one kind of thing."""
    return f"""
def no_{name}(things: List<&2, Thing>) -> List<&2, Thing>:
  match things:
    case Nil{{}}:
      Nil{{}}
    case Con{{{pattern}, rest}}:
      no_{name}(rest)
    case Con{{thing, rest}}:
      thing <> no_{name}(rest)
"""


def forgets(name, pattern, step):
    """Undo, Redo or opening leaves out one kind of thing."""
    clean = f"\ndef clean(map: Version) -> Version:\n  match map:\n    case Version{{things, f, s, p}}:\n      Version{{no_{name}(things), f, s, p}}\n"
    where = {
        "Undo": (UNDONE, UNDONE.replace("restore(older, now)", "clean(restore(older, now))")),
        "Redo": (REDONE, REDONE.replace("restore(newer, now)", "clean(restore(newer, now))")),
        "Reopen": (REOPENED, REOPENED.replace("Sheet{now, Nil", "Sheet{clean(now), Nil")),
    }[step]
    return [(STEP, no_more(name, pattern) + clean + STEP), where]


def loses(pattern):
    """Painting a floor at another height drops one kind of thing."""
    return [(UP_LIST, UP_LIST + f"    case Con{{{pattern}, rest}}:\n      lift_floors(rest, before, cells, height)\n")]


def p(x, z, h):
    return f"T.p({x}n, {z}n, {h}n)"


def west(x, z=0, h=0):
    return f"T.west({x}n, {z}n, {h}n)"


def north(x, z=0, h=0):
    return f"T.north({x}n, {z}n, {h}n)"


def floor(number, x, h=0):
    return f"M.Floor{{{number}n, {p(x, 0, h)}}}"


def erase(*floors, sides=()):
    return f"M.Erase{{[{', '.join(floors)}], [{', '.join(sides)}]}}"


def paint(x, height, finish=0):
    return f"M.Paint{{[T.c({x}n, 0n)], {height}n, {finish}n, True{{}}}}"


def paste(floors="", sides=""):
    return f"M.Paste{{[{floors}], [{sides}], [], []}}"


def change(request):
    return f"M.Change{{{request}}}"


def some(*things):
    return f"T.map([{', '.join(things)}])"


def gone(request, thing, start="T.two()", history="Nil{}"):
    """Law 1 fails: this thing was there, and the request doesn't say why it isn't."""
    return "R.Nothing_else_goes", f"R.false(claim({start})({history})({request})({thing})({{==}}))"


def still(floors, sides, thing):
    """Law 2 fails: this thing is there after these floors and sides were erased."""
    return "R.Picked_is_gone", f"R.false(claim(T.two())(Nil{{}})([{floors}])([{sides}])({thing})({{==}}))"


def untidy(request, start="T.two()"):
    """Law 3 fails: something lacks what it needs, or is on top of something else."""
    return "R.Has_its_place", f"R.false(claim({start})([{change(request)}])({{==}}))"


def lost(*steps, history=None):
    """Law 4 fails: Undo, Redo or opening doesn't give what was there."""
    return "R.Comes_back", f"R.lost(T.two(), {history or 'T.steps([' + ', '.join(steps) + '])'}, {{==}}, {{==}}, claim)"


UNDO, REDO, REOPEN = "M.Undo{}", "M.Redo{}", "M.Reopen{}"
SECOND, UP = erase(p(1, 0, 0)), paint(0, 10)
DOOR, WALL = f"M.Side{{1n, {west(1)}, 1n}}", f"M.Side{{2n, {north(0)}, 0n}}"
NEAR = some(floor(1, 0), floor(2, 0, 60))

# name: (what is broken, the changes to subject.bend, what happens, the refutation). On T.two() are two
# floors side by side with a door between them, a wall, a portal, a Ramp, the Start, an anchor and two
# settings.
CASES = {
    # Law 1
    "above_and_below": ("Erase takes the floors above and below too", [("put(Bool.not(one_of(floors, at)), Floor", "put(Bool.not(over(floors, at)), Floor"), (ERASE, OVER + ERASE)],
        "a floor at 0 and one at 0.90, erase the lower one", gone(erase(p(0, 0, 0)), floor(2, 0, 90), some(floor(1, 0), floor(2, 0, 90)))),
    "one_too_far": ("Erase takes a floor beside the erased one", [("put(Bool.not(one_of(floors, at)), Floor", "put(Bool.not(Bool.or(one_of(floors, at), one_of(floors, east(at)))), Floor"), (ERASE, EAST + ERASE)],
        "erase the second floor", gone(SECOND, floor(1, 0))),
    "shared_side": ("A side that two floors share goes with one of them",
        [("Bool.or(stands(things, Place{1n+x, z, h}), stands(things, Place{x, z, h}))", "Bool.and(stands(things, Place{1n+x, z, h}), stands(things, Place{x, z, h}))")],
        "erase the second floor: the door goes", gone(SECOND, DOOR)),
    "every_portal": ("Any Erase takes every portal", [(ENDS, "      False{}")],
        "three floors, erase the one without a portal", gone(erase(p(2, 0, 0)), "M.Portal{1n, 1n, 2n}", "T.three()")),
    "comes_up_without_wall": ("A floor that comes up loses its wall", [(ALONG, "put(beside(floors, line), Side{n, line, sort}, lift_sides(rest, floors, height))")],
        "paint the first floor at 0.10", gone(UP, WALL)),
    "comes_up_with_door": ("A door between two floors comes up with one of them", [(ALONG, ALONG.replace("beside(floors, line), line, raise(line, height)", "beside(floors, raise(line, height)), raise(line, height), line"))],
        "the same", gone(UP, DOOR)),
    "comes_up_without_portals": ("A floor that comes up loses its portals", loses("Portal{_, _, _}"),
        "the same", gone(UP, "M.Portal{1n, 1n, 2n}")),
    "comes_up_without_ramp": ("A floor that comes up loses its Steps and Ramps", loses("Finish{_, _, _}"),
        "a floor at 0.30 beside one at 0, paint it at 0.71", gone(paint(0, 71), "M.Finish{1n, 2n, 1n}", some(floor(1, 0, 30), floor(2, 1), "M.Finish{1n, 2n, 1n}"))),
    "comes_up_without_start": ("A floor that comes up loses the Start", loses("Start{_, _}"),
        "paint the first floor at 0.10", gone(UP, "M.Start{1n, 3n}")),
    "comes_up_without_anchors": ("A floor that comes up loses its anchors", loses("Hung{_, _, _, _}"),
        "the same", gone(UP, "M.Hung{0n, 1n, 1n, 7n}")),
    "comes_up_renumbered": ("A floor that comes up gets another number", [("Floor{n, lifted(at, before, cells, height)} <>", "Floor{1n+n, lifted(at, before, cells, height)} <>")],
        "the same", gone(UP, floor(1, 0))),
    "from_any_height": ("Floor takes a floor from any height", [("  Bool.and(Nat.is_le(a, Nat.add(70n, b)), Nat.is_le(b, Nat.add(70n, a)))", "  Bool.or(Nat.is_le(a, b), Nat.is_le(b, a))")],
        "paint at 0.71 over a floor at 0", gone(paint(0, 71), floor(1, 0))),
    "floors_around": ("Floor moves the floors around it too", [("Bool.pick(Place, Bool.and(covers(cells, x, z), Bool.and(", "Bool.pick(Place, Bool.and(True{}, Bool.and(")],
        "paint the first floor at 0.10: the second comes too", gone(UP, floor(2, 1))),
    "every_connection": ("Painting a floor gives every connection the brush's finish", [("Bool.pick(Nat, is_pair(a, b, one, other), sort, old)", "sort")],
        "three floors, paint the third", gone(paint(2, 0), "M.Finish{1n, 2n, 1n}", "T.three()")),
    "side_beside": ("Painting a wall changes the side next to it", [("Side{n, l, Bool.pick(Nat, same_line(l, line), sort, old)} <>", "Side{n, l, sort} <>")],
        "draw on the wall: the door changes", gone(f"M.Draw{{[{north(0)}], 2n}}", DOOR)),
    "paste_over_floor": ("A paste takes the floor that is in the way", [(FREE_PLACE, FREE_PLACE.replace("None{}", "Some{clear(map, place)}")), (PASTE, CLEAR + PASTE)],
        "paste a floor over the second one", gone(paste(p(1, 0, 0)), floor(2, 1))),
    "paste_over_door": ("A paste turns the door that is in the way into a wall",
        [(NEW_SIDE, "    case False{} True{} _ Version{things, floors, sides, portals}:\n      Some{Version{resort(things, line, sort), floors, sides, portals}}\n" + NEW_SIDE)],
        "paste a wall over the door", gone(paste(sides=f"M.Drawn{{{west(1)}, 0n}}"), DOOR)),
    "start_nowhere": ("Set start here on a floor that isn't there takes the Start away", [(NEITHER, NEITHER.replace("things\n", "no_start(things)\n", 1))],
        "set the Start on floor 7", gone("M.Begin{7n}", "M.Start{1n, 3n}")),
    "start_turned": ("Set start here, on the floor where the Start is, turns it back to North", [(HERE_ALREADY + NEITHER, HERE_ALREADY.replace("things", "northward(things)") + NEITHER), ("\n# Nothing changes when the Start is there already", NORTHWARD + "\n# Nothing changes when the Start is there already")],
        "the Start faces West, set it where it is", gone("M.Begin{1n}", "M.Start{1n, 3n}")),
    "refused_erases": ("A refused stroke erases the floors that were in its way", [("    case None{}:\n      Sheet{now, past, future}\n", "    case None{}:\n      Sheet{bare(now), past, future}\n"), (REFUSED, BARE + REFUSED)],
        "floors at 0 and 0.60 in one cell, paint at 0.30", gone(paint(0, 30), floor(1, 0), NEAR)),
    "other_setting": ("Setting the wall height turns Auto Wall off", [(SET, SET.replace("state, old", "state, 0n"))],
        "set the wall height", gone("M.Set{1n, 0n, 25n}", "M.Alone{2n, 0n, 1n}")),
    "turning_moves": ("Turning the Start moves it", [("      Start{floor, facing} <> face(rest, facing)", "      Start{1n+floor, facing} <> face(rest, facing)")],
        "turn the Start", gone("M.Face{2n}", "M.Start{1n, 3n}")),
    "forgets_after_fifty": ("With 50 steps to undo, a change forgets the portals", [(STEPPED, "      full(is_full(past, 49n), new, List.take(&2, Version, now <> past, limit()))"),
        ("new: Version, +now: Version, past: List<&2, Version>, future", "new: Version, +now: Version, +past: List<&2, Version>, future"), (NEXT, no_more("portal", "Portal{_, _, _}") + FULL + NEXT)],
        "turn the Start 50 times, set the wall height", gone("M.Set{1n, 0n, 25n}", "M.Portal{1n, 1n, 2n}", history="T.turns(50n)")),
    # Law 2
    "erase_nothing": ("Erase does nothing", [(ERASED, "      Some{Version{things, f, s, p}}")],
        "erase the second floor", still(p(1, 0, 0), "", floor(2, 1))),
    "picked_walls_stay": ("Delete leaves the picked walls", [("put(Bool.not(among(sides, line)), Side{n, line, sort}, without(rest, floors, sides))", "Side{n, line, sort} <> without(rest, floors, sides)")],
        "delete the wall", still("", north(0), WALL)),
    "only_the_first": ("Erase takes only one floor of a stroke", [("  +left = without(things, floors, sides)", "  +left = without(things, first(floors), sides)"), ("\ndef erase(things", FIRST + "\ndef erase(things")],
        "erase both floors", still(f"{p(1, 0, 0)}, {p(0, 0, 0)}", "", floor(1, 0))),
    "put_elsewhere": ("Erase puts the floor somewhere else on the map", [(ERASED, ERASED.replace("erase(things, floors, sides)", "erase(shifted(things, floors), Nil{}, sides)")), ("case Erase{floors, sides}", "case Erase{+floors, sides}"), (ONE, SHIFTED + ONE)],
        "erase the second floor", still(p(1, 0, 0), "", floor(2, 102))),
    "laid_again": ("Erase lays a new floor 0.01 above the erased one", [(ERASED, "      Some{relaid(floors, Version{erase(things, floors, sides), f, s, p})}"), ("case Erase{floors, sides}", "case Erase{+floors, sides}"), (ONE, RELAID + ONE)],
        "the same", still(p(1, 0, 0), "", floor(10, 1, 1))),
    # Law 3
    "nothing_goes_along": ("Erase leaves everything that hung on the floor", [("  hold(left, left)", "  left")],
        "erase the first floor", untidy(erase(p(0, 0, 0)))),
    "portal_to_nowhere": ("Erase leaves a portal that leads to the erased floor", [(ENDS, "      has(things, from)")],
        "erase the second floor", untidy(SECOND)),
    "wall_left_behind": ("A floor that comes up leaves its wall behind", [(ALONG, ALONG.replace("Bool.pick(Line, beside(floors, line), line, raise(line, height))", "line"))],
        "paint the first floor at 0.10", untidy(UP)),
    "two_in_one_place": ("Two floors that are near come to one place", [("      unless(crowded(all),", "      unless(False{},")],
        "floors at 0 and 0.60 in one cell, paint at 0.30", untidy(paint(0, 30), NEAR)),
    "paste_on_a_floor": ("A paste lays a floor over another one", [(FREE_PLACE, "    case _:\n      Some{add_floor(False{}, map, place)}")],
        "paste a floor over the second one", untidy(paste(p(1, 0, 0)))),
    "second_side": ("Wall draws a second side over the door", [("draw.if(on(things, line), beside", "draw.if(False{}, beside")],
        "draw on the door", untidy(f"M.Draw{{[{west(1)}], 0n}}")),
    "wall_in_the_air": ("Wall draws where no floor is", [("draw.if(on(things, line), beside(things, line),", "draw.if(on(things, line), True{},")],
        "draw five cells away", untidy(f"M.Draw{{[{west(5)}], 0n}}")),
    # Law 4
    "undo_without_start": ("Undo leaves the Start out", forgets("begin", "Start{_, _}", "Undo"),
        "erase, Undo", lost(change(SECOND), UNDO)),
    "undo_without_sides": ("Undo leaves the doors and walls out", forgets("side", "Side{_, _, _}", "Undo"),
        "erase, Undo", lost(change(SECOND), UNDO)),
    "redo_without_portals": ("Redo leaves the portals out", forgets("portal", "Portal{_, _, _}", "Redo"),
        "paint at 0.10, Undo, Redo", lost(change(UP), UNDO, REDO)),
    "file_without_ramps": ("Opening leaves the Steps and Ramps out", forgets("finish", "Finish{_, _, _}", "Reopen"),
        "save and open", lost(REOPEN)),
    "file_without_anchors": ("Opening leaves the anchors out", forgets("hung", "Hung{_, _, _, _}", "Reopen"),
        "save and open", lost(REOPEN)),
    "undo_nothing": ("Undo does nothing", [(UNDONE, "      Sheet{now, older <> past, future}")],
        "erase, Undo", lost(change(SECOND), UNDO)),
    "undo_49": ("Undo goes back 49 steps", [("def limit() -> Nat:\n  50n", "def limit() -> Nat:\n  49n")],
        "turn the Start 50 times, Undo 50 times", lost(history="T.often(50n, M.Undo{}, T.turns(50n))")),
    "costs_redo": ("A stroke that changes nothing costs you Redo", [("    case True{}:\n      Sheet{now, past, future}\n", "    case True{}:\n      Sheet{now, past, Nil{}}\n")],
        "erase, Undo, Set start here where it is, Redo", lost(change(SECOND), UNDO, change("M.Begin{1n}"), REDO)),
    "undo_two": ("Undo takes back two changes", [("def undo(sheet: Sheet) -> Sheet:\n  match sheet:\n", "def undo(sheet: Sheet) -> Sheet:\n  match sheet:\n    case Sheet{+now, Con{_, Con{older, past}}, future}:\n      Sheet{restore(older, now), past, now <> future}\n")],
        "erase, turn the Start, Undo", lost(change(SECOND), change("M.Face{2n}"), UNDO)),
}
CLAIMS = ["R.Nothing_else_goes", "R.Picked_is_gone", "R.Has_its_place", "R.Comes_back"]


def within(name, old, new):
    """An edit inside one definition: from its `def` to the next blank line."""
    return name, old, new


def search(name, hit, *arguments, what, gap=" "):
    """Three ways to break a definition that looks through a list for something."""
    rest = f"{name}({', '.join(['rest', *arguments])})"
    return {
        f"{name}, never": (f"no {what} is ever found", [within(name, f"Bool.or({hit},{gap}{rest})", rest)]),
        f"{name}, the first": (f"only the first {what} counts", [within(name, f"Bool.or({hit},{gap}{rest})", hit)]),
        f"{name}, always": (f"every {what} is found", [within(name, "      False{}", "      True{}")]),
    }


def each(name, text, *parts):
    """`text` asks for several things at once. Each of them is left out once."""
    return {f"{name}, {what}": (f"{what} doesn't matter", [within(name, text, text.replace(part, "True{}", 1))]) for what, part in parts}


NORTH_TWO = "Bool.or({0}(things, {1}Place{{x, 1n+z, h}}), {0}(things, {1}Place{{x, z, h}}))"
WEST_TWO = "Bool.or({0}(things, {1}Place{{1n+x, z, h}}), {0}(things, {1}Place{{x, z, h}}))"


def lines(at, module=""):
    """The definition of `beside`, which the laws and the model have both."""
    west_two, north_two = WEST_TWO.format(at, module), NORTH_TWO.format(at, module)
    found = {}
    for side, two in ("west", west_two), ("north", north_two):
        this, across = (f"{at}(things, {part}" for part in two.removeprefix("Bool.or(").removesuffix(")").split(f"{at}(things, ")[1:])
        this = this.removesuffix(", ")
        found |= {
            f"beside, {side}, both": (f"a {side} side needs both floors", [within("beside", two, two.replace("Bool.or", "Bool.and", 1))]),
            f"beside, {side}, this": (f"only the floor whose {side} side it is counts", [within("beside", two, this)]),
            f"beside, {side}, across": (f"only the floor across counts for a {side} side", [within("beside", two, across)]),
            f"beside, {side}, any": (f"every {side} side has a floor", [within("beside", two, "True{}")]),
        }
    for side, place in ("west", "Place{0n, z, h}"), ("north", "Place{x, 0n, h}"):
        found[f"beside, {side}, the edge"] = (f"a {side} side at the edge has a floor", [within("beside", f"          {at}(things, {module}{place})", "          True{}")])
        found[f"beside, {side}, never at the edge"] = (f"a {side} side at the edge has none", [within("beside", f"          {at}(things, {module}{place})", "          False{}")])
    return found


def needs(look, places, module=""):
    """The definition of `held`, which the laws and the model have both."""
    m, start = module, "number" if module else "floor"
    portal, finish = f"Bool.and({look}(things, from), {look}(things, to))", f"Bool.and({look}(things, one), {look}(things, other))"
    number = f"      {look}(things, {start})"
    return {
        "held, floors": ("a floor is never held", [within("held", f"    case {m}Floor{{_, _}}:\n      True{{}}", f"    case {m}Floor{{_, _}}:\n      False{{}}")]),
        "held, sides": ("a side needs nothing", [within("held", f"      beside(things, line)", "      True{}")]),
        "held, no side": ("a side is never held", [within("held", f"      beside(things, line)", "      False{}")]),
        "held, portals": ("a portal needs nothing", [within("held", portal, "True{}")]),
        "held, a portal's end": ("a portal needs only the floor that it starts from", [within("held", portal, f"{look}(things, from)")]),
        "held, a portal's start": ("a portal needs only the floor that it leads to", [within("held", portal, f"{look}(things, to)")]),
        "held, a portal's either": ("a portal needs one of its floors", [within("held", portal, portal.replace("Bool.and", "Bool.or"))]),
        "held, finishes": ("a Step or Ramp needs nothing", [within("held", finish, "True{}")]),
        "held, a finish's other": ("a Step or Ramp needs only its first floor", [within("held", finish, f"{look}(things, one)")]),
        "held, a finish's one": ("a Step or Ramp needs only its second floor", [within("held", finish, f"{look}(things, other)")]),
        "held, a finish's either": ("a Step or Ramp needs one of its floors", [within("held", finish, finish.replace("Bool.and", "Bool.or"))]),
        "held, the Start": ("the Start needs nothing", [within("held", f"Start{{{start}, _}}:\n{number}", f"Start{{{start}, _}}:\n      True{{}}")]),
        "held, anchors": ("an anchor needs nothing", [within("held", f"Hung{{_, _, {start}, _}}:\n{number}", f"Hung{{_, _, {start}, _}}:\n      True{{}}")]),
        "held, settings": ("a setting is never held", [within("held", f"    case {m}Alone{{_, _, _}}:\n      True{{}}", f"    case {m}Alone{{_, _, _}}:\n      False{{}}")]),
    }


NEAR_70 = "Bool.and(cell_in(cells, x, z), Bool.and(Nat.is_le(h, Nat.add(70n, height)), Nat.is_le(height, Nat.add(70n, h))))"
PAINTED = "Bool.and(Nat.is_eq(n, number), Bool.and(cell_in(cells, x, z), Nat.is_eq(h, height)))"
TWO_WAYS = "Bool.or(Bool.and(Nat.is_eq(a, one), Nat.is_eq(b, other)), Bool.and(Nat.is_eq(a, other), Nat.is_eq(b, one)))"
FINISHED = "Bool.or(painted(things, cells, height, a), painted(things, cells, height, b))"
BEGUN = "Bool.pick(M.Thing, Bool.and(floor(things, number), Bool.not(Nat.is_eq(old, number))), M.Start{number, 0n}, M.Start{old, facing})"
ONE_SETTING = "Bool.and(Nat.is_eq(k, kind), Nat.is_eq(n, number))"
ERASE_SAFE = "Bool.or(there(things, thing), Bool.or(picked(floors, sides, thing), Bool.not(held(things, thing))))"
OTHER_SAFE = "Bool.or(there(things, thing), there(things, changed(request, things, thing)))"
CELL = "Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z))"
MOVED = "      Trail{new, up_to(here <> undos, 50n), Nil{}}"
CHANGED_NOW = "moved(M.same_all(after(start, before, request), now(start, before)), after(start, before, request), trail(start, before))"

# Definitions of the laws with which they would say less, or something else. name: (what it would say, edits)
WEAKER = {
    "now": ("nothing ever happens", [within("now", "M.on_map(M.run(start, history))", "M.things(start)")]),
    "now, nothing": ("no map has anything on it", [within("now", "M.on_map(M.run(start, history))", "Nil{}")]),
    "after": ("the change doesn't happen", [within("after", "M.Change{request} <> history", "history")]),
    **search("there", "M.same(first, thing)", "thing", what="thing"),
    "there, two": ("two copies cancel out", [within("there", "Bool.or(", "Bool.xor(")]),
    **search("floor", "Nat.is_eq(n, number)", "number", what="floor"),
    "floor, any": ("any floor counts", [within("floor", "Nat.is_eq(n, number)", "True{}")]),
    **search("floor_at", "M.same_place(at, place)", "place", what="floor at a place"),
    **lines("floor_at", "M."),
    **needs("floor", "floor_at", "M."),
    "all_held, the first": ("only the first thing is looked at", [within("all_held", "Bool.and(held(map, thing), all_held(rest, map))", "held(map, thing)")]),
    "all_held, nothing": ("nothing is looked at", [within("all_held", "Bool.and(held(map, thing), all_held(rest, map))", "all_held(rest, map)")]),
    **search("side_on", "M.same_line(on, line)", "line", what="side"),
    "apart, floors": ("two floors may be in one place", [within("apart", "Bool.and(Bool.not(floor_at(rest, at)), apart(rest))", "apart(rest)")]),
    "apart, sides": ("two sides may be on one line", [within("apart", "Bool.and(Bool.not(side_on(rest, line)), apart(rest))", "apart(rest)")]),
    "apart, only the first floor": ("only the first floor is looked at", [within("apart", "Bool.and(Bool.not(floor_at(rest, at)), apart(rest))", "Bool.not(floor_at(rest, at))")]),
    "apart, only the first side": ("nothing after the first side is looked at", [within("apart", "Bool.and(Bool.not(side_on(rest, line)), apart(rest))", "Bool.not(side_on(rest, line))")]),
    "apart, up to another": ("nothing after a portal is looked at", [within("apart", "    case Con{_, rest}:\n      apart(rest)", "    case Con{_, rest}:\n      True{}")]),
    "in_order, held": ("two things may be in one place", [within("in_order", "Bool.and(all_held(things, things), apart(things))", "all_held(things, things)")]),
    "in_order, apart": ("things may lack what they need", [within("in_order", "Bool.and(all_held(things, things), apart(things))", "apart(things)")]),
    "in_order, always": ("every map is in order", [within("in_order", "Bool.and(all_held(things, things), apart(things))", "True{}")]),
    **search("place_in", "M.same_place(p, place)", "place", what="place"),
    **search("line_in", "M.same_line(l, line)", "line", what="line"),
    **search("cell_in", CELL, "x", "z", what="cell"),
    **each("cell_in", CELL, ("x", "Nat.is_eq(y, x)"), ("z", "Nat.is_eq(w, z)")),
    **search("pair_in", TWO_WAYS, "one", "other", what="pair", gap="\n        "),
    "pair_in, one way": ("a pair counts only in the order in which it was asked for", [within("pair_in", TWO_WAYS, "Bool.and(Nat.is_eq(a, one), Nat.is_eq(b, other))")]),
    "pair_in, one floor": ("every pair with the first floor counts", [within("pair_in", TWO_WAYS, "Bool.or(Nat.is_eq(a, one), Nat.is_eq(a, other))")]),
    "picked, no floor": ("no floor was ever picked", [within("picked", "      place_in(floors, at)", "      False{}")]),
    "picked, every floor": ("every floor was picked", [within("picked", "      place_in(floors, at)", "      True{}")]),
    "picked, no side": ("no side was ever picked", [within("picked", "      line_in(sides, line)", "      False{}")]),
    "picked, every side": ("every side was picked", [within("picked", "      line_in(sides, line)", "      True{}")]),
    "picked, the rest": ("portals, Ramps, the Start, anchors and settings were always picked", [within("picked", "    case _:\n      False{}", "    case _:\n      True{}")]),
    **search("painted", PAINTED, "cells", "height", "number", what="painted floor"),
    **each("painted", PAINTED, ("which floor", "Nat.is_eq(n, number)"), ("the cell", "cell_in(cells, x, z)"), ("the height", "Nat.is_eq(h, height)")),
    **each("lifted", NEAR_70, ("the cell", "cell_in(cells, x, z)"), ("how far down", "Nat.is_le(h, Nat.add(70n, height))"), ("how far up", "Nat.is_le(height, Nat.add(70n, h))")),
    "lifted, never": ("no floor may come to the painted height", [within("lifted", NEAR_70, "False{}")]),
    "lifted, 0.71": ("a floor may come from 0.71 away", [within("lifted", NEAR_70, NEAR_70.replace("70n", "71n"))]),
    "lifted, 0.69": ("a floor may come from 0.69 away", [within("lifted", NEAR_70, NEAR_70.replace("70n", "69n"))]),
    "lifted, elsewhere": ("it comes to another cell", [within("lifted", "M.Place{x, z, height}", "M.Place{z, x, height}")]),
    "raised, always": ("a side comes along even when a floor is left beside it", [within("raised", "Bool.pick(M.Line, beside(things, line), line, M.raise(line, height))", "M.raise(line, height)")]),
    "raised, never": ("a side never comes along", [within("raised", "Bool.pick(M.Line, beside(things, line), line, M.raise(line, height))", "line")]),
    "changed, floors": ("no floor may move", [within("changed", "lifted(cells, height, at)", "at")]),
    "changed, a Fill": ("a Fill may move floors too", [within("changed", "M.Paint{cells, height, _, True{}} M.Floor", "M.Paint{cells, height, _, _} M.Floor")]),
    "changed, sides": ("no side may come along", [within("changed", "raised(things, height, line)", "line")]),
    "changed, sides of a Fill": ("with a Fill sides may move too", [within("changed", "M.Paint{_, height, _, True{}} M.Side", "M.Paint{_, height, _, _} M.Side")]),
    "changed, every finish": ("Floor may change every Step and Ramp", [within("changed", f"Bool.pick(Nat, {FINISHED}, finish, sort)", "finish")]),
    "changed, no finish": ("Floor may change none", [within("changed", f"Bool.pick(Nat, {FINISHED}, finish, sort)", "sort")]),
    "changed, both painted": ("Floor may change only those between two painted floors", [within("changed", FINISHED, FINISHED.replace("Bool.or", "Bool.and"))]),
    "changed, every side": ("Wall may change every side", [within("changed", "Bool.pick(Nat, line_in(lines, line), sort, old)", "sort")]),
    "changed, no side": ("Wall may change none", [within("changed", "Bool.pick(Nat, line_in(lines, line), sort, old)", "old")]),
    "changed, every pair": ("Finish only may change every Step and Ramp", [within("changed", "Bool.pick(Nat, pair_in(pairs, a, b), finish, sort)", "finish")]),
    "changed, no pair": ("Finish only may change none", [within("changed", "Bool.pick(Nat, pair_in(pairs, a, b), finish, sort)", "sort")]),
    "changed, the Start, always": ("Set start here may turn the Start where it is", [within("changed", BEGUN, "M.Start{number, 0n}")]),
    "changed, the Start, never": ("the Start may never move", [within("changed", BEGUN, "M.Start{old, facing}")]),
    "changed, the Start, nowhere": ("the Start may go to a floor that isn't there", [within("changed", "Bool.and(floor(things, number), Bool.not(Nat.is_eq(old, number)))", "Bool.not(Nat.is_eq(old, number))")]),
    "changed, the Start's facing": ("the Start keeps its facing when it moves", [within("changed", "M.Start{number, 0n}", "M.Start{number, facing}"), within("changed", "M.Start{+old, facing}", "M.Start{+old, +facing}")]),
    "changed, facing": ("the Start may never turn", [within("changed", "    case M.Face{facing} M.Start{number, _}:", "    case M.Face{_} M.Start{number, facing}:")]),
    "changed, every setting": ("one setting may change every setting", [within("changed", f"Bool.pick(Nat, {ONE_SETTING}, state, old)", "state")]),
    "changed, no setting": ("no setting may change", [within("changed", f"Bool.pick(Nat, {ONE_SETTING}, state, old)", "old")]),
    **each("changed", ONE_SETTING, ("the kind of setting", "Nat.is_eq(k, kind)"), ("which setting", "Nat.is_eq(n, number)")),
    "changed, the rest": ("everything else may turn into a portal", [within("changed", "    case _ thing:\n      thing", "    case _ _:\n      M.Portal{0n, 0n, 0n}")]),
    "safe, Erase, anything": ("Erase may take everything away", [within("safe", ERASE_SAFE, "True{}")]),
    "safe, Erase, nothing": ("Erase may take nothing away", [within("safe", ERASE_SAFE, "there(things, thing)")]),
    "safe, Erase, only picked": ("nothing may go along", [within("safe", ERASE_SAFE, "Bool.or(there(things, thing), picked(floors, sides, thing))")]),
    "safe, Erase, only unheld": ("what was picked may not go", [within("safe", ERASE_SAFE, "Bool.or(there(things, thing), Bool.not(held(things, thing)))")]),
    "safe, the rest, anything": ("every other tool may take everything away", [within("safe", OTHER_SAFE, "True{}")]),
    "safe, the rest, nothing": ("every other tool may change nothing", [within("safe", OTHER_SAFE, "there(things, thing)")]),
    "safe, the rest, unheld": ("every other tool may leave out what isn't held", [within("safe", OTHER_SAFE, f"Bool.or({OTHER_SAFE}, Bool.not(held(things, thing)))")]),
    "up_to, all": ("Undo goes back without end", [within("up_to", "    case Con{_, _} 0n:\n      Nil{}", "    case Con{map, rest} 0n:\n      map <> up_to(rest, 0n)")]),
    "up_to, none": ("Undo has nothing to bring back", [within("up_to", "      map <> up_to(rest, n)", "      up_to(rest, n)")]),
    "up_to, one": ("Undo goes back one step", [within("up_to", "      map <> up_to(rest, n)", "      [map]")]),
    "moved, 49": ("Undo goes back 49 steps", [within("moved", "50n", "49n")]),
    "moved, 51": ("Undo goes back 51 steps", [within("moved", "50n", "51n")]),
    "moved, still": ("a change that changes nothing leaves nothing to redo", [within("moved", "    case True{} trail:\n      trail", "    case True{} Trail{here, undos, _}:\n      Trail{here, undos, Nil{}}")]),
    "moved, a step": ("a change that changes nothing is a step too", [within("moved", "    case True{} trail:\n      trail\n", "")] + [within("moved", "case False{} Trail", "case _ Trail")]),
    "moved, never": ("no change is a step", [within("moved", MOVED, "      Trail{new, undos, Nil{}}")]),
    "moved, redo": ("a change leaves Redo", [within("moved", "    case False{} Trail{here, undos, _}:\n" + MOVED, "    case False{} Trail{here, undos, redos}:\n" + MOVED.replace("Nil{}}", "redos}"))]),
    "back, nothing": ("Undo brings nothing back", [within("back", "      Trail{older, undos, here <> redos}", "      Trail{here, undos, older <> redos}")]),
    "back, no redo": ("Undo leaves nothing to redo", [within("back", "here <> redos", "redos")]),
    "forth, nothing": ("Redo brings nothing back", [within("forth", "      Trail{newer, here <> undos, redos}", "      Trail{here, newer <> undos, redos}")]),
    "forth, no undo": ("Redo leaves nothing to undo", [within("forth", "here <> undos", "undos")]),
    "opened, undo": ("Undo works after opening", [within("opened", "Trail{here, _, _}", "Trail{here, undos, _}"), within("opened", "Trail{here, Nil{}, Nil{}}", "Trail{here, undos, Nil{}}")]),
    "opened, redo": ("Redo works after opening", [within("opened", "Trail{here, _, _}", "Trail{here, _, redos}"), within("opened", "Trail{here, Nil{}, Nil{}}", "Trail{here, Nil{}, redos}")]),
    "opened, empty": ("the file is empty", [within("opened", "Trail{here, Nil{}, Nil{}}", "Trail{Nil{}, Nil{}, Nil{}}")]),
    "trail, Undo": ("Undo is expected to do nothing", [within("trail", "back(trail(start, before))", "trail(start, before)")]),
    "trail, Redo": ("Redo is expected to do nothing", [within("trail", "forth(trail(start, before))", "trail(start, before)")]),
    "trail, Reopen": ("opening is expected to change nothing, also not what can be undone", [within("trail", "opened(trail(start, before))", "trail(start, before)")]),
    "trail, changes": ("a change is expected to do nothing", [within("trail", CHANGED_NOW, "trail(start, before)")]),
    "trail, now": ("what is there now is what is expected, whatever the step was",
        [within("trail", "    case Con{M.Undo{}, before}:\n      back(trail(start, before))", "    case Con{M.Undo{}, +before}:\n      Trail{now(start, M.Undo{} <> before), Nil{}, Nil{}}")]),
    "trail, the start": ("the map is expected to be empty at first", [within("trail", "Trail{M.things(start), Nil{}, Nil{}}", "Trail{Nil{}, Nil{}, Nil{}}")]),
    "here": ("the law expects an empty map", [within("here", "      here", "      Nil{}")]),
}

NEAR = "Bool.and(Nat.is_le(a, Nat.add(70n, b)), Nat.is_le(b, Nat.add(70n, a)))"
COMES = "Bool.and(covers(cells, x, z), Bool.and(near(h, height), Bool.not(stands(before, Place{x, z, height}))))"
MEETS = """Bool.and(Bool.or(Bool.and(Nat.is_eq(x, y), one_apart(z, w)), Bool.and(one_apart(x, y), Nat.is_eq(z, w))),
        Bool.and(near(h, i), Bool.and(Nat.is_eq(count_near(things, y, w, h), 1n), Nat.is_eq(count_near(things, x, z, i), 1n))))"""
SAME_LINE = "Bool.and(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Bool.and(Nat.is_eq(h, i), same_bool(west, other))))"
SAME_PLACE = "Bool.and(Nat.is_eq(x, y), Bool.and(Nat.is_eq(z, w), Nat.is_eq(h, i)))"
PAIR = "Bool.or(Bool.and(Nat.is_eq(a, c), Nat.is_eq(b, d)), Bool.and(Nat.is_eq(a, d), Nat.is_eq(b, c)))"
# Every kind of thing, how `same` compares two of them, and what each part of that is.
KINDS = {
    "a floor": ("Bool.and(Nat.is_eq(n, m), same_place(p, q))", ("number", "Nat.is_eq(n, m)"), ("place", "same_place(p, q)")),
    "a side": ("Bool.and(Nat.is_eq(n, m), Bool.and(same_line(l, k), Nat.is_eq(s, t)))", ("number", "Nat.is_eq(n, m)"), ("line", "same_line(l, k)"), ("sort", "Nat.is_eq(s, t)")),
    "a portal": ("Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(f, g), Nat.is_eq(t, u)))", ("number", "Nat.is_eq(n, m)"), ("start", "Nat.is_eq(f, g)"), ("end", "Nat.is_eq(t, u)")),
    "a finish": ("Bool.and(Nat.is_eq(a, c), Bool.and(Nat.is_eq(b, d), Nat.is_eq(s, t)))", ("first floor", "Nat.is_eq(a, c)"), ("second floor", "Nat.is_eq(b, d)"), ("sort", "Nat.is_eq(s, t)")),
    "the Start": ("      Bool.and(Nat.is_eq(f, g), Nat.is_eq(s, t))", ("floor", "Nat.is_eq(f, g)"), ("facing", "Nat.is_eq(s, t)")),
    "an anchor": ("Bool.and(Nat.is_eq(k, l), Bool.and(Nat.is_eq(n, m), Bool.and(Nat.is_eq(f, g), Nat.is_eq(s, t))))",
        ("kind", "Nat.is_eq(k, l)"), ("number", "Nat.is_eq(n, m)"), ("floor", "Nat.is_eq(f, g)"), ("state", "Nat.is_eq(s, t)")),
    "a setting": ("Bool.and(Nat.is_eq(k, l), Bool.and(Nat.is_eq(n, m), Nat.is_eq(s, t)))", ("kind", "Nat.is_eq(k, l)"), ("number", "Nat.is_eq(n, m)"), ("state", "Nat.is_eq(s, t)")),
}

# The same for the model, where a law could become easier: with things that count as the same, or a map
# on which less happens.
TAMER = {
    "same_bool": ("a west side is a north side too", [within("same_bool", "      Bool.not(b)", "      True{}")]),
    **each("same_place", SAME_PLACE, ("x", "Nat.is_eq(x, y)"), ("z", "Nat.is_eq(z, w)"), ("the height", "Nat.is_eq(h, i)")),
    **each("same_line", SAME_LINE, ("x", "Nat.is_eq(x, y)"), ("z", "Nat.is_eq(z, w)"), ("the height", "Nat.is_eq(h, i)"), ("west or north", "same_bool(west, other)")),
    **{f"same, {kind}, {what}": (f"the {what} of {kind} doesn't matter", [within("same", text, text.replace(part, "True{}", 1))])
        for kind, (text, *parts) in KINDS.items() for what, part in parts},
    "same, kinds": ("two things of different kinds are the same", [within("same", "    case _ _:\n      False{}", "    case _ _:\n      True{}")]),
    **search("stands", "same_place(at, place)", "place", what="floor at a place"),
    **search("has", "Nat.is_eq(n, number)", "number", what="floor"),
    **lines("stands"),
    **needs("has", "stands"),
    **search("one_of", "same_place(p, place)", "place", what="place"),
    **search("among", "same_line(l, line)", "line", what="line"),
    "put": ("nothing is ever left out", [within("put", "      rest", "      thing <> rest")]),
    "without, floors": ("no floor is erased", [within("without", "put(Bool.not(one_of(floors, at)), Floor{n, at}, without(rest, floors, sides))", "Floor{n, at} <> without(rest, floors, sides)")]),
    "without, sides": ("no side is erased", [within("without", "put(Bool.not(among(sides, line)), Side{n, line, sort}, without(rest, floors, sides))", "Side{n, line, sort} <> without(rest, floors, sides)")]),
    "without, everything": ("everything else goes", [within("without", "      thing <> without(rest, floors, sides)", "      without(rest, floors, sides)")]),
    "hold": ("nothing goes along", [within("hold", "put(held(left, thing), thing, hold(rest, left))", "thing <> hold(rest, left)")]),
    "erase, by the map before": ("what goes along goes by the map before", [within("erase", "def erase(things", "def erase(+things"), within("erase", "hold(left, left)", "hold(left, things)")]),
    **search("covers", CELL, "x", "z", what="cell"),
    "near, 0.71": ("0.71 is near", [within("near", NEAR, NEAR.replace("70n", "71n"))]),
    "near, 0.69": ("0.70 isn't near", [within("near", NEAR, NEAR.replace("70n", "69n"))]),
    "near, never": ("nothing is near", [within("near", NEAR, "False{}")]),
    **each("near", NEAR, ("how far down", "Nat.is_le(a, Nat.add(70n, b))"), ("how far up", "Nat.is_le(b, Nat.add(70n, a))")),
    "lifted, never": ("no floor ever moves", [within("lifted", COMES, "False{}")]),
    "lifted, anyway": ("a floor also comes to a place that is taken", [within("lifted", "Bool.and(near(h, height), Bool.not(stands(before, Place{x, z, height})))", "near(h, height)")]),
    "lift_floors": ("no floor ever moves", [within("lift_floors", "lifted(at, before, cells, height)", "at")]),
    "raise": ("a side keeps its height", [within("raise", "Line{x, z, _, west}", "Line{x, z, old, west}"), within("raise", "      Line{x, z, height, west}", "      Line{x, z, old, west}")]),
    "lift_sides": ("no side goes along", [within("lift_sides", "Bool.pick(Line, beside(floors, line), line, raise(line, height))", "line")]),
    **search("on", "same_line(l, line)", "line", what="side"),
    "crowded, never": ("no stroke is refused", [within("crowded", "Bool.or(stands(rest, at), crowded(rest))", "crowded(rest)"), within("crowded", "Bool.or(on(rest, line), crowded(rest))", "crowded(rest)")]),
    "crowded, floors": ("two sides may come to one line", [within("crowded", "Bool.or(on(rest, line), crowded(rest))", "crowded(rest)")]),
    "crowded, sides": ("two floors may come to one place", [within("crowded", "Bool.or(stands(rest, at), crowded(rest))", "crowded(rest)")]),
    "crowded, always": ("every stroke that moves floors is refused", [within("crowded", "    case Nil{}:\n      False{}", "    case Nil{}:\n      True{}")]),
    "end": ("nothing new ever comes", [within("end", "List.append(&2, Thing, things, [thing])", "things")]),
    "add_floor": ("no floor is ever new", [within("add_floor", "Version{end(things, Floor{1n+floors, place}), 1n+floors, sides, portals}", "Version{things, floors, sides, portals}")]),
    "add_floors, the first": ("only the first painted cell gets a floor", [within("add_floors", "add_floors(rest, ", ""), within("add_floors", "Place{x, z, height}), height)", "Place{x, z, height})")]),
    "is_pair, one way": ("a pair counts only in one order", [within("is_pair", PAIR, "Bool.and(Nat.is_eq(a, c), Nat.is_eq(b, d))")]),
    "is_pair, one floor": ("every pair with that floor counts", [within("is_pair", PAIR, "Bool.or(Nat.is_eq(a, c), Nat.is_eq(a, d))")]),
    **search("joined", "is_pair(a, b, one, other)", "one", "other", what="finish"),
    "refinish": ("no Step or Ramp ever changes", [within("refinish", "Bool.pick(Nat, is_pair(a, b, one, other), sort, old)", "old")]),
    "finish.if": ("a finish needs no floors", [within("finish.if", "    case False{} False{}:\n      things", "    case False{} False{}:\n      end(things, Finish{one, other, sort})")]),
    "finish.if, none": ("no finish is ever new", [within("finish.if", "      end(things, Finish{one, other, sort})", "      things")]),
    "connect": ("only the first pair gets the finish", [within("connect", "connect(rest, ", ""), within("connect", "one, other, sort), sort)", "one, other, sort)")]),
    "one_apart": ("a floor also shares a finish with one in the same cell", [within("one_apart", "    case 0n 0n:\n      False{}", "    case 0n 0n:\n      True{}")]),
    "count_near": ("floors in other cells count too", [within("count_near", "Bool.and(Bool.and(Nat.is_eq(y, x), Nat.is_eq(w, z)), near(h, height))", "near(h, height)")]),
    **each("meet", MEETS, ("how high it is", "near(h, i)"), ("how many are across", "Nat.is_eq(count_near(things, y, w, h), 1n)"), ("how many are here", "Nat.is_eq(count_near(things, x, z, i), 1n)")),
    "meet, corners": ("floors across a corner share a finish", [within("meet", "Bool.or(Bool.and(Nat.is_eq(x, y), one_apart(z, w)), Bool.and(one_apart(x, y), Nat.is_eq(z, w)))", "Bool.or(one_apart(z, w), one_apart(x, y))")]),
    "meet, never": ("no floors share a finish", [within("meet", MEETS, "False{}")]),
    "put_pair": ("every floor pairs with every other", [within("put_pair", "    case False{}:\n      rest", "    case False{}:\n      pair <> rest")]),
    "painted, always": ("every connection gets the brush's finish", [within("painted", "Bool.and(covers(cells, x, z), Nat.is_eq(h, height))", "True{}")]),
    "painted, any height": ("so do those of other floors in the cell", [within("painted", "Bool.and(covers(cells, x, z), Nat.is_eq(h, height))", "covers(cells, x, z)")]),
    "unless": ("every stroke is refused", [within("unless", "      Some{map}", "      None{}")]),
    "lift": ("Floor moves no floor", [within("lift", "      unless(crowded(all), Version{all, floors, sides, portals})", "      Some{Version{things, floors, sides, portals}}")]),
    "paint.if": ("Floor sets no Steps or Ramps", [within("paint.if", "Some{finish_all(add_floors(cells, map, height), cells, height, finish)}", "Some{add_floors(cells, map, height)}")]),
    "resort": ("no side ever changes", [within("resort", "Bool.pick(Nat, same_line(l, line), sort, old)", "old")]),
    "draw.if": ("a side needs no floor", [within("draw.if", "    case False{} False{} map:\n      map", "    case False{} False{} Version{things, floors, +sides, portals}:\n      Version{end(things, Side{1n+sides, line, sort}), floors, 1n+sides, portals}")]),
    "draw": ("only the first line is drawn", [within("draw", "      draw(rest, ", "      "), within("draw", "line, sort), sort)", "line, sort)")]),
    **search("starts", "Nat.is_eq(f, floor)", "floor", what="Start"),
    "no_start": ("the old Start stays", [within("no_start", "    case Con{Start{_, _}, rest}:\n      no_start(rest)", "    case Con{Start{f, s}, rest}:\n      Start{f, s} <> no_start(rest)")]),
    "begin, facing": ("the Start faces South when it moves", [within("begin", "Start{number, 0n}", "Start{number, 2n}")]),
    "begin, nowhere": ("the Start may go where no floor is", [within("begin", "    case False{} False{}:\n      things", "    case False{} False{}:\n      end(no_start(things), Start{number, 0n})")]),
    "begin, never": ("the Start never moves", [within("begin", "      end(no_start(things), Start{number, 0n})", "      things")]),
    "face": ("the Start never turns", [within("face", "Start{floor, _}", "Start{floor, old}"), within("face", "Start{floor, facing} <>", "Start{floor, old} <>")]),
    **search("is_set", ONE_SETTING, "kind", "number", what="setting"),
    **each("reset", ONE_SETTING, ("the kind of setting", "Nat.is_eq(k, kind)"), ("which setting", "Nat.is_eq(n, number)")),
    "reset, never": ("no setting ever changes", [within("reset", f"Bool.pick(Nat, {ONE_SETTING}, state, old)", "old")]),
    "lay_floor": ("a floor that is in the way is passed over", [within("lay_floor", "    case True{}:\n      None{}", "    case True{}:\n      Some{map}")]),
    **search("is_side", "Bool.and(same_line(l, line), Nat.is_eq(s, sort))", "line", "sort", what="side of that sort"),
    "is_side, any sort": ("a side of another sort stays, and the rest is pasted", [within("is_side", "Bool.and(same_line(l, line), Nat.is_eq(s, sort))", "same_line(l, line)")]),
    "lay_side, in the air": ("a pasted side needs no floor", [within("lay_side", "    case False{} False{} True{} Version", "    case False{} False{} _ Version")]),
    "lay_side, on another": ("a pasted side comes beside the one that is there", [within("lay_side", "    case False{} False{} True{} Version", "    case False{} _ True{} Version")]),
    "number_at": ("every place has the first floor's number", [within("number_at", "Bool.pick(Maybe<&2, Nat>, same_place(at, place), Some{n}, number_at(rest, place))", "Some{n}")]),
    "lay_finish, older": ("a paste may join a new floor to an older one", [within("lay_finish", "    case Some{a} Some{b} True{} Version", "    case Some{a} Some{b} _ Version")]),
    "lay_portal": ("no portal is pasted", [within("lay_portal", "Some{Version{end(things, Portal{1n+portals, a, b}), floors, sides, 1n+portals}}", "Some{Version{things, floors, sides, portals}}")]),
    "made, Erase": ("every Erase is refused", [within("made", ERASED.strip(), "None{}")]),
    "made, Paint": ("every Floor stroke is refused", [within("made", "paint.if(lift(moves, map, cells, height), cells, height, finish)", "None{}")]),
    "made, Draw": ("every Wall stroke is refused", [within("made", "Some{draw(lines, map, sort)}", "None{}")]),
    "made, Connect": ("every Finish only is refused", [within("made", "Some{Version{connect(pairs, things, finish), f, s, p}}", "None{}")]),
    "made, Begin": ("Set start here is always refused", [within("made", "Some{Version{begin(starts(things, floor), has(things, floor), things, floor), f, s, p}}", "None{}")]),
    "made, Face": ("turning the Start is always refused", [within("made", "Some{Version{face(things, facing), f, s, p}}", "None{}")]),
    "made, Set": ("every setting is refused", [within("made", "Some{Version{set(is_set(things, kind, number), things, kind, number, state), f, s, p}}", "None{}")]),
    "made, Paste": ("every Paste is refused", [within("made", "lay_portals(portals, lay_finishes(finishes, lay_sides(sides, lay_floors(floors, Some{map})), floors))", "None{}")]),
    "things": ("no map has anything on it", [within("things", "      things", "      Nil{}")]),
    "things, the first": ("only the oldest thing counts", [within("things", "      things", "      List.take(&2, Thing, things, 1n)")]),
    "same_all, always": ("every change counts as none", [within("same_all", "    case Con{x, a} Con{y, b}:\n      Bool.and(same(x, y), same_all(a, b))\n    case _ _:\n      False{}", "    case _ _:\n      True{}")]),
    "same_all, never": ("a change that changes nothing is a step for Undo", [within("same_all", "    case Nil{} Nil{}:\n      True{}", "    case Nil{} Nil{}:\n      False{}")]),
    "same_all, how many": ("a change that only adds or removes at the end is none", [within("same_all", "    case _ _:\n      False{}", "    case _ _:\n      True{}")]),
    "limit, 49": ("Undo goes back 49 steps", [within("limit", "50n", "49n")]),
    "limit, 51": ("Undo goes back 51 steps", [within("limit", "50n", "51n")]),
    "commit.if, a step": ("a change that changes nothing leaves nothing to redo", [within("commit.if", "      Sheet{now, past, future}", "      Sheet{now, past, Nil{}}")]),
    "commit.if, redo": ("a change leaves Redo", [within("commit.if", "limit()), Nil{}}", "limit()), future}")]),
    "commit": ("no change ever happens", [within("commit", "commit.if(same_all(things(new), things(now)), new, now, past, future)", "Sheet{now, past, future}")]),
    "restore, things": ("Undo and Redo change nothing", [within("restore", "Version{things, _, _, _} Version{_, floors, sides, portals}", "Version{_, _, _, _} Version{things, floors, sides, portals}")]),
    "restore, numbers": ("Undo and Redo forget the numbers given out since", [within("restore", "Version{things, _, _, _} Version{_, floors, sides, portals}", "Version{things, floors, sides, portals} Version{_, _, _, _}")]),
    "undo": ("Undo does nothing", [within("undo", UNDONE.strip(), "Sheet{now, older <> past, future}")]),
    "undo, no redo": ("Undo leaves nothing to redo", [within("undo", "now <> future", "future")]),
    "redo": ("Redo does nothing", [within("redo", REDONE.strip(), "Sheet{now, past, newer <> future}")]),
    "redo, no undo": ("Redo leaves nothing to undo", [within("redo", "now <> past", "past")]),
    "step, Reopen": ("opening changes nothing, also not what can be undone", [within("step", REOPENED, "    case sheet Reopen{}:\n      sheet")]),
    "run, nothing": ("nothing happens", [within("run", "step(run(start, before), latest)", "run(start, before)")]),
    "run, the latest": ("only the latest step happens", [within("run", "    case Con{latest, before}:\n      step(run(start, before), latest)", "    case Con{latest, _}:\n      step(Sheet{start, Nil{}, Nil{}}, latest)")]),
    "on_map": ("the map is always empty", [within("on_map", "      things(map)", "      Nil{}")]),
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
    refuted = ("import Base\nimport ./subject.bend as M\nimport ./statements.bend as L\nimport ./refute.bend as R\nimport ./maps.bend as T\n\n"
        f"def refuted(claim: {law}()) -> Empty:\n  {body}\n")
    return fill(folder / name, [HERE / "refute.bend", PACKAGE / "maps.bend"], {name: refuted, "subject": subject, "statements": without_laws(statements)})


def main():
    part = sys.argv[2] if len(sys.argv) > 2 else ""
    if part not in ("models", "definitions", "verdict", "table", "write") or len(sys.argv) != (4 if part == "write" else 3):
        sys.exit(__doc__)
    bend = sys.argv[1]
    package = sorted(PACKAGE.glob("*.bend"))
    subject = (PACKAGE / "subject.bend").read_text()
    statements = (PACKAGE / "statements.bend").read_text()
    broken = {name: edited(subject, case[1]) for name, case in CASES.items()}
    number = {name: CLAIMS.index(case[3][0]) + 1 for name, case in CASES.items()}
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
            stories = re.sub(r"(?m)^import ./proof.bend .*\n", "", examples[:examples.index("# 6. THE LAWS THEMSELVES")])
            for file, text, cases in ("statements", statements, WEAKER), ("subject", subject, TAMER):
                for count, (name, (what, edits)) in enumerate(cases.items()):
                    weak = edited(text, edits)
                    if weak == text:
                        sys.exit(f"{name} changes nothing")
                    folder = fill(scratch / f"{file}{count}", package, {file: weak})
                    alone = fill(scratch / f"{file}{count}" / "alone", [PACKAGE / "maps.bend"], {"stories": stories,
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
