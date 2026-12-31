import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./marks.bend as K
import ./maps.bend as P
import ./places.bend as A
import ./steps.bend as S

# What stays true along every history, whatever the user does.

def editor_of(w: M.World) -> M.Editor:
  match w:
    case M.World{editor, _, _}:
      editor

def folder_of(w: M.World) -> Nat:
  match w:
    case M.World{_, folder, _}:
      folder

# Six facts, for a map i. The laws' words are on the right side of the first four.
#
#   1. the editor's maps are the project
#   2. the editor's folder is the project's folder
#   3. the file there has what the project had at the last save that worked
#   4. and so has the editor's copy
#   5. if the flag is up, a map was renamed since that save, or one is gone or new
#   6. unless the flag is up, map i is marked exactly when it isn't as in the copy
def Facts(-w: M.World, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, -renamed: Bool, -i: Nat) -> Type:
  {S.maps_of(editor_of(w)) == project : List<&2, M.Sheet>} & {folder_of(w) == folder : Nat} &
    {M.file(w, folder) == Some{saved} : Maybe<&2, List<&2, M.Sheet>>} & {S.copy_of(editor_of(w)) == saved : List<&2, M.Sheet>} &
    F.True_(S.flag_of(editor_of(w), renamed)) & F.True_(S.marks_of(editor_of(w), i))

# OPENING AND SAVING

# Right after either, nothing is marked and nothing differs.
def nothing_differs(+maps: List<&2, M.Sheet>, +i: Nat) -> F.True_(S.marks_right(False{}, maps, maps, Nil{}, i)):
  F.both(P.same_names(maps, maps), S.marked_right(maps, maps, Nil{}, i), P.same_names_refl(maps),
    (%Equal.sym(Bool, P.differs.at(maps, maps, i), False{}, P.differs_refl(M.sheet(maps, i))) : F.True_(F.alike(False{}, _))
      {==}))

# The file that was just written there is the one that is there.
def just_written(+folder: Nat, -maps: List<&2, M.Sheet>, -older: List<&2, M.Written>) ->
    {M.file.in(M.Written{folder, maps} <> older, folder) == Some{maps} : Maybe<&2, List<&2, M.Sheet>>}:
  %Equal.sym(Bool, Nat.is_eq(folder, folder), True{}, F.eq_refl(folder)) :
    {Bool.pick(Maybe<&2, List<&2, M.Sheet>>, _, Some{maps}, M.file.in(older, folder)) == Some{maps} : Maybe<&2, List<&2, M.Sheet>>}
  {==}

# A save that works, into any folder.
def saves(editor: M.Editor, +folder: Nat, disk: List<&2, M.Written>, -project: List<&2, M.Sheet>, +i: Nat,
    +maps: {S.maps_of(editor) == project : List<&2, M.Sheet>}) -> Facts(M.save(editor, folder, disk), project, folder, project, False{}, i):
  match editor:
    case M.Editor{+mine, _, _, _}:
      (maps, ({==}, (Equal.trans(Maybe<&2, List<&2, M.Sheet>>, M.file.in(M.Written{folder, mine} <> disk, folder), Some{mine}, Some{project}, just_written(folder, mine, disk),
          Equal.cong(List<&2, M.Sheet>, Maybe<&2, List<&2, M.Sheet>>, x => Some{x}, mine, project, maps)),
        (maps, ({==}, nothing_differs(mine, i))))))

def saved(w: M.World, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, -renamed: Bool, +i: Nat,
    facts: Facts(w, project, folder, saved, renamed, i)) -> Facts(M.step(w, M.Save{True{}}), project, folder, project, False{}, i):
  match w:
    case M.World{editor, +there, disk}:
      (maps, rest) = facts
      (home, _) = rest
      %home : Facts(M.save(editor, there, disk), project, _, project, False{}, i)
      saves(editor, there, disk, project, i, maps)

def saved_as(w: M.World, +to: Nat, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, -renamed: Bool, +i: Nat,
    facts: Facts(w, project, folder, saved, renamed, i)) -> Facts(M.step(w, M.SaveAs{to, True{}}), project, to, project, False{}, i):
  match w:
    case M.World{editor, _, disk}:
      (maps, _) = facts
      saves(editor, to, disk, project, i, maps)

# WHAT CHANGES THE PROJECT

def done(w: M.World, +m: Nat, +what: M.Act, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, +renamed: Bool, +i: Nat,
    facts: Facts(w, project, folder, saved, renamed, i)) -> Facts(M.step(w, M.On{m, what}), L.with(project, m, what), folder, saved, S.renames(what, renamed), i):
  match w:
    case M.World{M.Editor{+mine, +copy, +unsaved, +flag}, there, disk}:
      (maps, rest) = facts
      (home, rest) = rest
      (file, rest) = rest
      (same_copy, rest) = rest
      (why, marks) = rest
      +marks = {marks : F.True_(S.marks_right(flag, mine, copy, unsaved, i))}
      +now = M.sheet(mine, m)
      ((%maps : {S.maps_of(M.act(what, now, M.Editor{mine, copy, unsaved, flag}, m)) == L.with(_, m, what) : List<&2, M.Sheet>}
          Equal.trans(List<&2, M.Sheet>, S.maps_of(M.act(what, now, M.Editor{mine, copy, unsaved, flag}, m)), P.set(mine, m, L.after(what, now)), L.with(mine, m, what),
            S.act_maps(what, now, flag, mine, copy, unsaved, m, {==}), P.with_is_set(mine, m, what))),
        (home, (file,
        (Equal.trans(List<&2, M.Sheet>, S.copy_of(M.act(what, now, M.Editor{mine, copy, unsaved, flag}, m)), copy, saved,
          S.act_copy(what, now, flag, mine, copy, unsaved, m), same_copy),
        (S.keeps_flag(what, now, flag, mine, copy, unsaved, m, i, renamed, {==}, marks, why),
          S.keeps_marks(what, now, flag, mine, copy, unsaved, m, i, {==}, marks))))))

def added(w: M.World, +name: Nat, -project: List<&2, M.Sheet>, -folder: Nat, -saved: List<&2, M.Sheet>, +renamed: Bool, +i: Nat,
    facts: Facts(w, project, folder, saved, renamed, i)) -> Facts(M.step(w, M.Add{name}), A.add(project, M.Sheet{name, 0n, 0n}), folder, saved, renamed, i):
  match w:
    case M.World{M.Editor{+mine, +copy, +unsaved, +flag}, there, disk}:
      (maps, rest) = facts
      (home, rest) = rest
      (file, rest) = rest
      (same_copy, rest) = rest
      (why, marks) = rest
      (Equal.cong(List<&2, M.Sheet>, List<&2, M.Sheet>, x => A.add(x, M.Sheet{name, 0n, 0n}), mine, project, maps),
        (home, (file, (same_copy, (S.flag_added(flag, renamed, mine, copy, unsaved, i, M.Sheet{name, 0n, 0n}, marks, why), {==})))))

# WHAT CHANGES NOTHING

def refused(w: M.World) -> {M.step(w, M.Refused{}) == w : M.World}:
  match w:
    case M.World{_, _, _}:
      {==}

def not_saved(w: M.World) -> {M.step(w, M.Save{False{}}) == w : M.World}:
  match w:
    case M.World{_, _, _}:
      {==}

def not_saved_as(w: M.World, -to: Nat) -> {M.step(w, M.SaveAs{to, False{}}) == w : M.World}:
  match w:
    case M.World{_, _, _}:
      {==}

def unchanged(-start: List<&2, M.Sheet>, -home: Nat, -before: List<&2, M.Step>, -i: Nat, -after: M.World, same: {after == M.run(start, home, before) : M.World},
    facts: Facts(M.run(start, home, before), L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i)) ->
    Facts(after, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i):
  %Equal.sym(M.World, after, M.run(start, home, before), same) : Facts(_, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i)
  facts

# EVERY HISTORY

def always(+start: List<&2, M.Sheet>, +home: Nat, history: List<&2, M.Step>, +i: Nat) ->
    Facts(M.run(start, home, history), L.project(start, history), L.folder(home, history), L.saved(start, history), L.renamed(history), i):
  match history:
    case Nil{}:
      ({==}, ({==}, (just_written(home, start, Nil{}), ({==}, ({==}, nothing_differs(start, i))))))
    case Con{M.On{+m, M.Open{}}, +before}:
      done(M.run(start, home, before), m, M.Open{}, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.On{+m, M.Change{+d, +more}}, +before}:
      done(M.run(start, home, before), m, M.Change{d, more}, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.On{+m, M.Undo{+d}}, +before}:
      done(M.run(start, home, before), m, M.Undo{d}, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.On{+m, M.Rename{+n}}, +before}:
      done(M.run(start, home, before), m, M.Rename{n}, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.On{+m, M.Delete{}}, +before}:
      done(M.run(start, home, before), m, M.Delete{}, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.Add{+n}, +before}:
      added(M.run(start, home, before), n, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.Refused{}, +before}:
      unchanged(start, home, before, i, M.run(start, home, M.Refused{} <> before), refused(M.run(start, home, before)), always(start, home, before, i))
    case Con{M.Save{True{}}, +before}:
      saved(M.run(start, home, before), L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.Save{False{}}, +before}:
      unchanged(start, home, before, i, M.run(start, home, M.Save{False{}} <> before), not_saved(M.run(start, home, before)), always(start, home, before, i))
    case Con{M.SaveAs{+to, True{}}, +before}:
      saved_as(M.run(start, home, before), to, L.project(start, before), L.folder(home, before), L.saved(start, before), L.renamed(before), i, always(start, home, before, i))
    case Con{M.SaveAs{+to, False{}}, +before}:
      unchanged(start, home, before, i, M.run(start, home, M.SaveAs{to, False{}} <> before), not_saved_as(M.run(start, home, before), to), always(start, home, before, i))
