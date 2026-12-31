import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./marks.bend as K
import ./maps.bend as P
import ./places.bend as A
import ./steps.bend as S
import ./history.bend as H

# The two laws, from what history.bend says of every history. A supporting result is at the end.

# LAW 1. The flag is down and no map is marked. So the names are as in the copy, and nothing differs
# from it, also not at the first place where something would. So the project is the copy, which is
# what the file has.

def first_place(+w: M.World) -> Nat:
  P.place(S.maps_of(H.editor_of(w)), S.copy_of(H.editor_of(w)))

def not_marked(b: Bool, h: F.True_(F.alike(False{}, b))) -> {b == False{} : Bool}:
  Equal.sym(Bool, False{}, b, F.alike_eq(False{}, b, h))

def file_has_all(w: M.World, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, -renamed: Bool,
    facts: H.Facts(w, project, folder, saved, renamed, first_place(w)), no_mark: {M.mark(w) == False{} : Bool}) ->
    {M.file(w, folder) == Some{project} : Maybe<&2, List<&2, M.Sheet>>}:
  match w:
    case M.World{M.Editor{+mine, +copy, Nil{}, False{}}, there, disk}:
      (maps, rest) = facts
      (_, rest) = rest
      (file, rest) = rest
      (same_copy, rest) = rest
      (_, marks) = rest
      +a = P.same_names(mine, copy)
      +b = F.alike(False{}, P.differs.at(mine, copy, P.place(mine, copy)))
      +marks = {marks : F.True_(Bool.and(a, b))}
      +w = {M.World{M.Editor{mine, copy, Nil{}, False{}}, there, disk} : M.World}
      %maps : {M.file(w, folder) == Some{_} : Maybe<&2, List<&2, M.Sheet>>}
      %Equal.sym(List<&2, M.Sheet>, mine, copy, P.all_equal(mine, copy, F.first(a, b, marks),
          not_marked(P.differs.at(mine, copy, P.place(mine, copy)), F.second(a, b, marks)))) : {M.file(w, folder) == Some{_} : Maybe<&2, List<&2, M.Sheet>>}
      %Equal.sym(List<&2, M.Sheet>, copy, saved, same_copy) : {M.file(w, folder) == Some{_} : Maybe<&2, List<&2, M.Sheet>>}
      file
    case M.World{M.Editor{mine, copy, Nil{}, True{}}, there, disk}:
      Empty.absurd({M.file(M.World{M.Editor{mine, copy, Nil{}, True{}}, there, disk}, folder) == Some{project} : Maybe<&2, List<&2, M.Sheet>>},
        F.clash(True{}, no_mark, {==}))
    case M.World{M.Editor{mine, copy, Con{x, rest}, flag}, there, disk}:
      Empty.absurd({M.file(M.World{M.Editor{mine, copy, x <> rest, flag}, there, disk}, folder) == Some{project} : Maybe<&2, List<&2, M.Sheet>>},
        F.clash(True{}, no_mark, {==}))

def L.no_mark_means_all_is_saved(start, home, history, no_mark):
  +start = start
  +home = home
  +history = history
  file_has_all(M.run(start, home, history), L.project(start, history), L.folder(home, history), L.saved(start, history), L.renamed(history),
    H.always(start, home, history, first_place(M.run(start, home, history))), no_mark)

# LAW 2. The project is as it was saved, which is the copy. The flag can't be up: no map was renamed,
# and none is gone or new. And no map can be marked, not even the first one in the list, as none
# differs from the copy.

def first_marked(w: M.World) -> Nat:
  match w:
    case M.World{M.Editor{_, _, Con{x, _}, _}, _, _}:
      x
    case _:
      0n

def flag_down(renamed: Bool, +mine: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, up: F.True_(S.flag_right(True{}, renamed, mine, copy)),
    no: {renamed == False{} : Bool}, same: {mine == copy : List<&2, M.Sheet>}) -> Empty:
  F.clash(Bool.or(renamed, A.gone_or_new(mine, copy)),
    F.neither(renamed, A.gone_or_new(mine, copy), no, (%same : {A.gone_or_new(mine, _) == False{} : Bool}
      A.not_if_equal(mine))), up)

def none_marked(+mine: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, +x: Nat, +rest: List<&2, Nat>,
    marks: F.True_(S.marks_right(False{}, mine, copy, x <> rest, x)), same: {mine == copy : List<&2, M.Sheet>}) -> Empty:
  F.clash(P.differs.at(mine, copy, x), (%same : {P.differs.at(mine, _, x) == False{} : Bool}
      P.differs_refl(M.sheet(mine, x))),
    (%F.alike_eq(K.has(x <> rest, x), P.differs.at(mine, copy, x), F.second(P.same_names(mine, copy), S.marked_right(mine, copy, x <> rest, x), marks)) : F.True_(_)
      F.left(Nat.is_eq(x, x), K.has(rest, x), F.eq_refl(x))))

# So each case but the one without a mark is ruled out.
def shown(unsaved: List<&2, Nat>, flag: Bool, renamed: Bool, +mine: List<&2, M.Sheet>, +copy: List<&2, M.Sheet>, -there: Nat, -disk: List<&2, M.Written>,
    up: F.True_(S.flag_right(flag, renamed, mine, copy)), marks: F.True_(S.marks_right(flag, mine, copy, unsaved, first_marked(M.World{M.Editor{mine, copy, unsaved, flag}, there, disk}))),
    no: {renamed == False{} : Bool}, same: {mine == copy : List<&2, M.Sheet>}) -> {M.mark(M.World{M.Editor{mine, copy, unsaved, flag}, there, disk}) == False{} : Bool}:
  match unsaved flag:
    case Nil{} False{}:
      {==}
    case Nil{} True{}:
      Empty.absurd({True{} == False{} : Bool}, flag_down(renamed, mine, copy, up, no, same))
    case Con{_, _} True{}:
      Empty.absurd({True{} == False{} : Bool}, flag_down(renamed, mine, copy, up, no, same))
    case Con{+x, +rest} False{}:
      Empty.absurd({True{} == False{} : Bool}, none_marked(mine, copy, x, rest, marks, same))

def no_mark(w: M.World, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, +renamed: Bool,
    facts: H.Facts(w, project, folder, saved, renamed, first_marked(w)), as_saved: {project == saved : List<&2, M.Sheet>},
    no_new_name: {renamed == False{} : Bool}) -> {M.mark(w) == False{} : Bool}:
  match w:
    case M.World{M.Editor{+mine, +copy, +unsaved, flag}, there, disk}:
      (maps, rest) = facts
      (_, rest) = rest
      (_, rest) = rest
      (same_copy, rest) = rest
      (up, marks) = rest
      same = Equal.trans(List<&2, M.Sheet>, mine, project, copy, maps, Equal.trans(List<&2, M.Sheet>, project, saved, copy, as_saved, Equal.sym(List<&2, M.Sheet>, copy, saved, same_copy)))
      shown(unsaved, flag, renamed, mine, copy, there, disk, up, marks, no_new_name, same)

def L.the_mark_goes_away_again(start, home, history, as_saved, no_new_name):
  +start = start
  +home = home
  +history = history
  no_mark(M.run(start, home, history), L.project(start, history), L.folder(home, history), L.saved(start, history), L.renamed(history),
    H.always(start, home, history, first_marked(M.run(start, home, history))), as_saved, no_new_name)

# SUPPORTING. Not a law, and not signed. Mark or no mark, the project's file always has what the
# project had at the last save that worked, or when it was opened. It is why law 1 holds.

def file_of(-w: M.World, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, -renamed: Bool, -i: Nat,
    facts: H.Facts(w, project, folder, saved, renamed, i)) -> {M.file(w, folder) == Some{saved} : Maybe<&2, List<&2, M.Sheet>>}:
  (_, rest) = facts
  (_, rest) = rest
  (file, _) = rest
  file

def the_file_is_the_last_save(+start: List<&2, M.Sheet>, +home: Nat, +history: List<&2, M.Step>) ->
    {M.file(M.run(start, home, history), L.folder(home, history)) == Some{L.saved(start, history)} : Maybe<&2, List<&2, M.Sheet>>}:
  file_of(M.run(start, home, history), L.project(start, history), L.folder(home, history), L.saved(start, history), L.renamed(history), 0n,
    H.always(start, home, history, 0n))
