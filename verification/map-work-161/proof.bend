import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./steps.bend as S
import ./rows.bend as W
import ./history.bend as H
import ./names.bend as N
import ./yes.bend as Y

# The law, from the files above it. README.md says what each file proves.

# A map that isn't on the screen.
def elsewhere(+start: List<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +map: Nat,
    other: F.False_(Nat.is_eq(map, L.open(start, history)))) -> L.Same(start, history, step, map):
  Equal.cong(Maybe<&2, M.Sheet>, Maybe<&2, L.Row>, s => L.row.of(s), S.sheet(M.run(start, step <> history), map),
    S.sheet(M.run(start, history), map),
    W.step_elsewhere(M.run(start, history), step, map,
      %Equal.sym(Nat, S.open_of(M.run(start, history)), L.open(start, history), H.opens(start, history)) : F.False_(Nat.is_eq(map, _))
      other))

# The one on the screen: what the step does, if a drag goes on exactly when the law says so.
def here(+start: List<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, -map: Nat, open: {S.open_of(M.run(start, history)) == map : Nat}) ->
    L.Becomes(start, history, step, map, W.does(S.effect(M.run(start, history), step), L.row(start, history, map))):
  %open : L.Becomes(start, history, step, _, W.does(S.effect(M.run(start, history), step), L.row(start, history, _)))
  W.step_row(M.run(start, history), step)

def pick_does(drag: Bool, -yes: S.Effect, -no: S.Effect, -row: Maybe<&2, L.Row>) ->
    {W.does(Bool.pick(S.Effect, drag, yes, no), row) == Bool.pick(Maybe<&2, L.Row>, drag, W.does(yes, row), W.does(no, row)) : Maybe<&2, L.Row>}:
  match drag:
    case True{}:
      {==}
    case False{}:
      {==}

def by_drag(+start: List<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +map: Nat, +yes: S.Effect, +no: S.Effect,
    row: L.Becomes(start, history, step, map,
      W.does(Bool.pick(S.Effect, S.is_drag(S.waiting_of(M.run(start, history))), yes, no), L.row(start, history, map)))) ->
    L.Becomes(start, history, step, map, Bool.pick(Maybe<&2, L.Row>, L.dragging(start, history),
      W.does(yes, L.row(start, history, map)), W.does(no, L.row(start, history, map)))):
  %H.drags(start, history) : L.Becomes(start, history, step, map, Bool.pick(Maybe<&2, L.Row>, _,
      W.does(yes, L.row(start, history, map)), W.does(no, L.row(start, history, map))))
  %pick_does(S.is_drag(S.waiting_of(M.run(start, history))), yes, no, L.row(start, history, map)) : L.Becomes(start, history, step, map, _)
  row

def on_screen(step: M.Step, +start: List<&2, Nat>, +history: List<&2, M.Step>, +map: Nat, +open: {S.open_of(M.run(start, history)) == map : Nat}) ->
    L.Does(step, start, history, map):
  match step:
    case M.Edit{+result}:
      here(start, history, M.Edit{result}, map, open)
    case M.Release{+result}:
      by_drag(start, history, M.Release{result}, map, S.Made{result}, S.Stays{}, here(start, history, M.Release{result}, map, open))
    case M.Yes{}:
      Y.answers(L.question(history), start, history, map, open, H.asks(start, history), here(start, history, M.Yes{}, map, open),
        n => N.lasts(start, history, map, n), Y.quiet(start, history, map))
    case M.Undo{}:
      by_drag(start, history, M.Undo{}, map, S.Stays{}, S.Turned{False{}}, here(start, history, M.Undo{}, map, open))
    case M.Redo{}:
      by_drag(start, history, M.Redo{}, map, S.Stays{}, S.Turned{True{}}, here(start, history, M.Redo{}, map, open))
    case M.Open{+opened}:
      here(start, history, M.Open{opened}, map, open)
    case M.Grab{}:
      here(start, history, M.Grab{}, map, open)
    case M.Ask{+result}:
      here(start, history, M.Ask{result}, map, open)
    case M.Cancel{}:
      here(start, history, M.Cancel{}, map, open)

def follows_if(shown: Bool, +start: List<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +map: Nat,
    is_shown: {Nat.is_eq(map, L.open(start, history)) == shown : Bool}) ->
    L.Choice(shown, L.Does(step, start, history, map), L.Same(start, history, step, map)):
  match shown:
    case True{}:
      on_screen(step, start, history, map,
        Equal.trans(Nat, S.open_of(M.run(start, history)), L.open(start, history), map, H.opens(start, history),
          Equal.sym(Nat, map, L.open(start, history), F.eq_true(map, L.open(start, history), is_shown))))
    case False{}:
      elsewhere(start, history, step, map, is_shown)

def keeps(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat) -> L.Keeps(start, history, map):
  match history:
    case Nil{}:
      F.opens(start, map)
    case Con{+step, +before}:
      follows_if(Nat.is_eq(map, L.open(start, before)), start, before, step, map, {==})

def L.every_map_keeps_its_own_work(start, history, map):
  keeps(start, history, map)
