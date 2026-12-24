import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Short stories with hand-worked outcomes, for reading the model and the laws. Histories are
# written with the latest step last here, and turned round.

def H() -> Data:
  List<&2, M.Step>

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def then(history: List<&2, M.Step>, steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, history)

# Editor `e` presses a button and its save takes `n` steps. The new file gets number `id`.
def saves(history: List<&2, M.Step>, +e: Nat, button: M.Button, n: Nat, +id: Nat) -> List<&2, M.Step>:
  L.goes_on(n, e, id, M.Choose{e, button} <> history)

def project(folder: Nat, id: Nat, work: Nat) -> M.Version:
  M.Version{folder, M.Manifest{id, M.Project{work}}}

def damaged(folder: Nat, id: Nat, bytes: Nat) -> M.Version:
  M.Version{folder, M.Manifest{id, M.Damaged{bytes}}}

# What a folder holds, and what an editor shows.
def in_folder(history: List<&2, M.Step>, +f: Nat) -> Maybe<&2, M.Version>:
  M.inside(M.run(history), f)

def copies(history: List<&2, M.Step>, +f: Nat) -> List<&2, M.Content>:
  M.kept_of(M.folder(M.run(history), f))

def Holds(-history: List<&2, M.Step>, -f: Nat, -version: M.Version) -> Data:
  {in_folder(history, f) == Some{version} : Maybe<&2, M.Version>}

def Shows(-history: List<&2, M.Step>, -e: Nat, -screen: M.Screen) -> Data:
  {L.screen(history, e) == screen : M.Screen}

# Folder 1 is at path 1 and holds a project with work 10. Folder 2 is at path 2 and is empty.
# Editors 1 and 2 have both opened the project and changed it, to 11 and to 12.
def start() -> List<&2, M.Step>:
  then(Nil{}, [M.Repoint{1n, Some{1n}}, M.Rewrite{1n, Some{M.Manifest{100n, M.Project{10n}}}},
    M.Repoint{2n, Some{2n}}, M.Choose{1n, M.Open{1n}}, M.Choose{2n, M.Open{1n}}, M.Choose{1n, M.Edit{11n}},
    M.Choose{2n, M.Edit{12n}}])

def opened() -> Pair(Shows(start(), 1n, M.Editing{11n}),
    {L.project(start(), 1n) == Some{M.Held{1n, project(1n, 100n, 10n), M.Project{11n}}} : Maybe<&2, M.Held>}):
  ({==}, {==})

# 1. A Save takes six steps after the button and puts the work in the file.
def saved() -> List<&2, M.Step>:
  saves(start(), 1n, M.Save{}, 6n, 101n)

def a_save() -> Pair(Shows(saved(), 1n, M.Saved{1n, project(1n, 101n, 11n)}), Holds(saved(), 1n, project(1n, 101n, 11n))):
  ({==}, {==})

# 2. The other editor hasn't seen that version, so its Save stops and the file stays.
def late() -> List<&2, M.Step>:
  saves(saved(), 2n, M.Save{}, 6n, 102n)

def a_late_save() -> Pair(Shows(late(), 2n, M.Stopped{}), Holds(late(), 1n, project(1n, 101n, 11n))):
  ({==}, {==})

# 3. Both save at once. Editor 1 is about to rename when editor 2 tries: the folder is busy.
def race() -> List<&2, M.Step>:
  L.goes_on(1n, 1n, 101n, saves(saves(start(), 1n, M.Save{}, 5n, 101n), 2n, M.Save{}, 2n, 102n))

def a_race() -> Pair(Shows(race(), 2n, M.Stopped{}), Pair(Shows(race(), 1n, M.Saved{1n, project(1n, 101n, 11n)}),
    Holds(race(), 1n, project(1n, 101n, 11n)))):
  ({==}, ({==}, {==}))

# 4. Editor 1 crashes one step before its rename. The file is whole, and editor 2 can save.
def crashed() -> List<&2, M.Step>:
  saves(M.Crash{1n} <> saves(start(), 1n, M.Save{}, 5n, 101n), 2n, M.Save{}, 6n, 102n)

def a_crash() -> Pair(Shows(crashed(), 2n, M.Saved{1n, project(1n, 102n, 12n)}), Holds(crashed(), 1n, project(1n, 102n, 12n))):
  ({==}, {==})

# 5. Save As over that project asks first. Editor 3 has another project open, from folder 3.
def third() -> List<&2, M.Step>:
  then(start(), [M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}, M.Choose{3n, M.Open{3n}},
    M.Choose{3n, M.SaveAs{1n}}])

def it_asks() -> Pair(Shows(third(), 3n, M.Asks{1n, Some{project(1n, 100n, 10n)}}), Holds(third(), 1n, project(1n, 100n, 10n))):
  ({==}, {==})

# Yes replaces it, in seven steps: Save As first checks whether this is its own folder.
def agreed() -> List<&2, M.Step>:
  saves(third(), 3n, M.Yes{}, 7n, 104n)

def a_yes() -> Pair(Shows(agreed(), 3n, M.Saved{1n, project(1n, 104n, 30n)}), Holds(agreed(), 1n, project(1n, 104n, 30n))):
  ({==}, {==})

# 6. Editor 1 saves while the question is open. Yes then writes nothing, and asks about the
# version that is there now.
def outdated() -> List<&2, M.Step>:
  saves(saves(third(), 1n, M.Save{}, 6n, 101n), 3n, M.Yes{}, 5n, 104n)

def it_asks_again() -> Pair(Shows(outdated(), 3n, M.Asks{1n, Some{project(1n, 101n, 11n)}}),
    Holds(outdated(), 1n, project(1n, 101n, 11n))):
  ({==}, {==})

# 7. A file that this build can't read. Yes keeps a copy of exactly those bytes.
def broken() -> List<&2, M.Step>:
  then(third(), [M.Choose{3n, M.No{}}, M.Rewrite{1n, Some{M.Manifest{105n, M.Damaged{7n}}}}, M.Choose{3n, M.SaveAs{1n}}])

def kept() -> List<&2, M.Step>:
  saves(broken(), 3n, M.Yes{}, 7n, 106n)

def a_copy() -> Pair(Shows(broken(), 3n, M.Asks{1n, Some{damaged(1n, 105n, 7n)}}),
    Pair(Holds(kept(), 1n, project(1n, 106n, 30n)), {copies(kept(), 1n) == [M.Damaged{7n}] : List<&2, M.Content>})):
  ({==}, ({==}, {==}))

# It was repaired while the question was open: Yes writes nothing, keeps no copy and asks again.
def repaired() -> List<&2, M.Step>:
  saves(M.Rewrite{1n, Some{M.Manifest{105n, M.Project{70n}}}} <> broken(), 3n, M.Yes{}, 5n, 106n)

def a_repair() -> Pair(Shows(repaired(), 3n, M.Asks{1n, Some{project(1n, 105n, 70n)}}),
    Pair(Holds(repaired(), 1n, project(1n, 105n, 70n)), {copies(repaired(), 1n) == Nil{} : List<&2, M.Content>})):
  ({==}, ({==}, {==}))

# 8. Save As into an empty folder asks nothing. If a project appears there right before the
# rename, the rename refuses it.
def empty() -> List<&2, M.Step>:
  saves(start(), 1n, M.SaveAs{2n}, 7n, 101n)

def an_empty_folder() -> Pair(Shows(empty(), 1n, M.Saved{2n, project(2n, 101n, 11n)}), Holds(empty(), 2n, project(2n, 101n, 11n))):
  ({==}, {==})

def taken() -> List<&2, M.Step>:
  L.goes_on(2n, 1n, 101n, M.Rewrite{2n, Some{M.Manifest{107n, M.Project{20n}}}} <>
    saves(start(), 1n, M.SaveAs{2n}, 6n, 101n))

def a_taken_folder() -> Pair(Shows(taken(), 1n, M.Asks{2n, Some{project(2n, 107n, 20n)}}), Holds(taken(), 2n, project(2n, 107n, 20n))):
  ({==}, {==})

# 9. A path without a folder gets one, for Save As and for New.
def fresh() -> List<&2, M.Step>:
  saves(start(), 1n, M.New{9n}, 7n, 101n)

def a_new_folder() -> Pair(Shows(fresh(), 1n, M.Saved{9n, project(3n, 101n, 0n)}), Holds(fresh(), 3n, project(3n, 101n, 0n))):
  ({==}, {==})

# 10. The one gap the first law allows: an outside program rewrites the file between the last
# look and the rename. That version is lost, and the law's exception says so.
def gap() -> List<&2, M.Step>:
  M.Rewrite{1n, Some{M.Manifest{108n, M.Project{99n}}}} <> saves(start(), 1n, M.Save{}, 5n, 101n)

def the_gap() -> Pair(Holds(gap(), 1n, project(1n, 108n, 99n)), Pair(Holds(M.Go{1n, 101n} <> gap(), 1n, project(1n, 101n, 11n)),
    {L.meddled(gap(), 1n, 1n) == True{} : Bool})):
  ({==}, ({==}, {==}))

# One step earlier it is noticed.
def earlier() -> List<&2, M.Step>:
  L.goes_on(2n, 1n, 101n, M.Rewrite{1n, Some{M.Manifest{108n, M.Project{99n}}}} <> saves(start(), 1n, M.Save{}, 4n, 101n))

def not_earlier() -> Pair(Shows(earlier(), 1n, M.Stopped{}), Holds(earlier(), 1n, project(1n, 108n, 99n))):
  ({==}, {==})
