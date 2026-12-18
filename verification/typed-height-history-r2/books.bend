import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../wall-height-160/approved/apply_port.bend as P
import ./common.bend as O

type MovedBook is Data:
  Moved{status: K.Status, next: P.Snapshot}

def named_edge(edge: P.UndoEntry, +key: Nat, +issued: List<&2, Nat>) -> Maybe<&2, O.Edge>:
  match edge:
    case P.HeightEntry{a, b, ra, rb}:
      do Maybe<&2, O.Edge>:
        older : O.Point <- O.point(a, key, ra, issued)
        newer : O.Point <- O.point(b, key, rb, issued)
        return O.FromTo{older, newer}
    case P.PriorEntry{_}:
      None{}

# Keep both endpoints of each actual signed delta in its actual list order.
def named_edges(entries: List<&2, P.UndoEntry>, +key: Nat, +issued: List<&2, Nat>) ->
    Maybe<&2, List<&2, O.Edge>>:
  match entries:
    case Nil{}:
      Some{Nil{}}
    case entry <> tail:
      do Maybe<&2, List<&2, O.Edge>>:
        head : O.Edge <- named_edge(entry, key, issued)
        rest : List<&2, O.Edge> <- named_edges(tail, key, issued)
        return head <> rest

def view_book(+key: Nat, book: P.Snapshot) -> Maybe<&2, O.MapView>:
  P.Book{mm, revision, +issued, +past, +future, _, _} = book
  do Maybe<&2, O.MapView>:
    now : O.Point <- O.point(mm, key, revision, issued)
    undo_steps : List<&2, O.Edge> <- named_edges(past, key, issued)
    redo_steps : List<&2, O.Edge> <- named_edges(future, key, issued)
    return O.ObservedMap{key, now, undo_steps, redo_steps,
      Bool.not(List.is_empty(&2, P.UndoEntry, past)),
      Bool.not(List.is_empty(&2, P.UndoEntry, future)), O.tags(issued, key)}

def new_head(+prior: List<&2, Nat>, +revision: Nat, actual: List<&2, Nat>) -> Bool:
  match actual:
    case Nil{}:
      False{}
    case head <> tail:
      Bool.and(Nat.is_eq(head, revision),
        Bool.and(Bool.not(O.member(prior, revision)), O.same_raw_list(prior, tail)))

# Check the actual returned ledger; never replace it with this comparison.
def new_issuance(before: P.Snapshot, after: P.Snapshot) -> Bool:
  P.Book{_, _, prior, _, _, _, _} = before
  P.Book{_, r, actual, _, _, _, _} = after
  new_head(prior, r, actual)

def finish_move(ok: Bool, status: K.Status, next: P.Snapshot) -> Maybe<&2, MovedBook>:
  match ok:
    case True{}:
      Some{Moved{status, next}}
    case False{}:
      None{}

def undo(past: List<&2, P.UndoEntry>, wall: Nat, revision: Nat, issued: List<&2, Nat>,
    future: List<&2, P.UndoEntry>, unsaved: Bool, rest: P.Remainder) -> Maybe<&2, MovedBook>:
  match past:
    case Nil{}:
      Some{Moved{K.NoUndo{}, P.Book{wall, revision, issued, Nil{}, future, unsaved, rest}}}
    case P.HeightEntry{+old_h, +new_h, +old_r, +new_r} <> tail:
      entry = {P.HeightEntry{old_h, new_h, old_r, new_r} : P.UndoEntry}
      finish_move(Bool.and(Nat.is_eq(wall, new_h), Nat.is_eq(revision, new_r)),
        K.Undone{}, P.Book{old_h, old_r, issued, tail, entry <> future, unsaved, rest})
    case _ <> _:
      None{}

def redo(future: List<&2, P.UndoEntry>, wall: Nat, revision: Nat, issued: List<&2, Nat>,
    past: List<&2, P.UndoEntry>, unsaved: Bool, rest: P.Remainder) -> Maybe<&2, MovedBook>:
  match future:
    case Nil{}:
      Some{Moved{K.NoRedo{}, P.Book{wall, revision, issued, past, Nil{}, unsaved, rest}}}
    case P.HeightEntry{+old_h, +new_h, +old_r, +new_r} <> tail:
      entry = {P.HeightEntry{old_h, new_h, old_r, new_r} : P.UndoEntry}
      finish_move(Bool.and(Nat.is_eq(wall, old_h), Nat.is_eq(revision, old_r)),
        K.Redone{}, P.Book{new_h, new_r, issued, entry <> past, tail, unsaved, rest})
    case _ <> _:
      None{}

# This is the ordinary history move interpreted on the composed side's own deltas.
# Neither the issued ledger nor anything outside the height/history projection is
# reconstructed from the reference. B3 itself supplies no history moves.
def history(back: Bool, book: P.Snapshot) -> Maybe<&2, MovedBook>:
  match back book:
    case True{} P.Book{h, r, issued, past, future, unsaved, rest}:
      undo(past, h, r, issued, future, unsaved, rest)
    case False{} P.Book{h, r, issued, past, future, unsaved, rest}:
      redo(future, h, r, issued, past, unsaved, rest)
