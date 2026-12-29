import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Short stories with hand-worked outcomes, for reading the model and the words of the law. The steps
# are written in the order in which they happen. Maps 0 and 1 hold 10 and 20, and there is no map 2.

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

def two() -> List<&2, Nat>:
  [10n, 20n]

# After these steps, this map holds `now`, with these contents for Undo and for Redo.
def Has(-steps: List<&2, M.Step>, -map: Nat, -now: Nat, -undos: List<&2, Nat>, -redos: List<&2, Nat>) -> Type:
  {L.row(two(), after(steps), map) == Some{L.Row{now, undos, redos}} : Maybe<&2, L.Row>}

# 1. A project opens as it is.

def opens_0() -> Has([], 0n, 10n, [], []):
  {==}

def opens_1() -> Has([], 1n, 20n, [], []):
  {==}

def opens_no_other() -> {L.row(two(), [], 2n) == None{} : Maybe<&2, L.Row>}:
  {==}

def the_project_has() -> {L.opened(two(), 1n) == Some{L.Row{20n, [], []}} : Maybe<&2, L.Row>}:
  {==}

def and_no_other() -> {L.opened(two(), 2n) == None{} : Maybe<&2, L.Row>}:
  {==}

# 2. A change is one step for Undo, and leaves the other map.

def change_here() -> Has([M.Edit{Some{11n}}, M.Edit{Some{12n}}], 0n, 12n, [11n, 10n], []):
  {==}

def change_elsewhere() -> Has([M.Edit{Some{11n}}, M.Edit{Some{12n}}], 1n, 20n, [], []):
  {==}

# 3. Undo and Redo, on the map that is open.

def undo_1() -> Has([M.Edit{Some{11n}}, M.Edit{Some{12n}}, M.Undo{}], 0n, 11n, [10n], [12n]):
  {==}

def undo_2() -> Has([M.Edit{Some{11n}}, M.Edit{Some{12n}}, M.Undo{}, M.Undo{}], 0n, 10n, [], [11n, 12n]):
  {==}

def undo_too_often() -> Has([M.Edit{Some{11n}}, M.Undo{}, M.Undo{}, M.Redo{}, M.Redo{}], 0n, 11n, [10n], []):
  {==}

def undo_on_another() -> Has([M.Edit{Some{11n}}, M.Open{1n}, M.Undo{}], 0n, 11n, [10n], []):
  {==}

# 4. A change after Undo leaves nothing to redo. One that is refused, or that gives what is there
# already, leaves all of it.

def redo_goes() -> Has([M.Edit{Some{11n}}, M.Undo{}, M.Edit{Some{12n}}], 0n, 12n, [10n], []):
  {==}

def redo_stays() -> Has([M.Edit{Some{11n}}, M.Undo{}, M.Edit{None{}}], 0n, 10n, [], [11n]):
  {==}

def redo_stays_too() -> Has([M.Edit{Some{11n}}, M.Undo{}, M.Edit{Some{10n}}], 0n, 10n, [], [11n]):
  {==}

# 5. A drag changes the map when the button is let go. Escape, another map, Undo, Redo and any other
# change end it. The map that is open already doesn't, and neither does a map that isn't there.

def grab() -> Has([M.Grab{}], 0n, 10n, [], []):
  {==}

def let_go() -> Has([M.Grab{}, M.Release{Some{11n}}], 0n, 11n, [10n], []):
  {==}

def escape() -> Has([M.Grab{}, M.Cancel{}, M.Release{Some{11n}}], 0n, 10n, [], []):
  {==}

def grab_and_open() -> Has([M.Grab{}, M.Open{1n}, M.Release{Some{21n}}], 1n, 20n, [], []):
  {==}

def grab_and_open_nothing_else() -> Has([M.Grab{}, M.Open{0n}, M.Open{2n}, M.Release{Some{11n}}], 0n, 11n, [10n], []):
  {==}

def grab_and_undo() -> Has([M.Edit{Some{11n}}, M.Grab{}, M.Undo{}, M.Release{Some{12n}}], 0n, 11n, [10n], []):
  {==}

def grab_and_redo() -> Has([M.Edit{Some{11n}}, M.Undo{}, M.Grab{}, M.Redo{}], 0n, 10n, [], [11n]):
  {==}

def grab_and_change() -> Has([M.Grab{}, M.Edit{Some{11n}}, M.Release{Some{12n}}], 0n, 11n, [10n], []):
  {==}

def no_grab() -> Has([M.Release{Some{11n}}], 0n, 10n, [], []):
  {==}

# 6. Yes does what the question said, once. No, or a new drag, closes it.

def ask() -> Has([M.Ask{Some{11n}}], 0n, 10n, [], []):
  {==}

def ask_and_yes() -> Has([M.Ask{Some{11n}}, M.Yes{}], 0n, 11n, [10n], []):
  {==}

def yes_again() -> Has([M.Ask{Some{11n}}, M.Yes{}, M.Undo{}, M.Yes{}], 0n, 10n, [], [11n]):
  {==}

def no() -> Has([M.Ask{Some{11n}}, M.Cancel{}, M.Yes{}], 0n, 10n, [], []):
  {==}

def ask_and_grab() -> Has([M.Ask{Some{11n}}, M.Grab{}, M.Yes{}], 0n, 10n, [], []):
  {==}

def no_question() -> Has([M.Yes{}], 0n, 10n, [], []):
  {==}

def two_questions() -> Has([M.Ask{Some{11n}}, M.Ask{Some{12n}}, M.Yes{}], 0n, 12n, [10n], []):
  {==}

# 7. A late Yes: on another map, back on the first one, after a change, and after a refused one.

def yes_elsewhere() -> Has([M.Ask{Some{11n}}, M.Open{1n}, M.Yes{}], 1n, 20n, [], []):
  {==}

def yes_back_here() -> Has([M.Ask{Some{11n}}, M.Open{1n}, M.Edit{Some{21n}}, M.Open{0n}, M.Yes{}], 0n, 11n, [10n], []):
  {==}

def yes_after_a_change() -> Has([M.Ask{Some{11n}}, M.Edit{Some{12n}}, M.Yes{}], 0n, 12n, [10n], []):
  {==}

def yes_after_nothing() -> Has([M.Ask{Some{11n}}, M.Edit{None{}}, M.Yes{}], 0n, 11n, [10n], []):
  {==}

# 8. The map was changed and holds the same again. The law leaves open which of the two happens: after
# a change by hand the model does nothing, and after Undo it does what the question said.

def same_by_hand() -> Has([M.Ask{Some{11n}}, M.Edit{Some{12n}}, M.Edit{Some{10n}}, M.Yes{}], 0n, 10n, [12n, 10n], []):
  {==}

def same_by_undo() -> Has([M.Ask{Some{11n}}, M.Edit{Some{12n}}, M.Undo{}, M.Yes{}], 0n, 11n, [10n], []):
  {==}

# 9. Undo goes back 50 steps: after 51 changes, 10 is gone for good.
def edits(n: Nat, +content: Nat) -> List<&2, M.Step>:
  match n:
    case 0n:
      Nil{}
    case 1n+n:
      M.Edit{Some{content}} <> edits(n, 1n+content)

def undos(+n: Nat) -> List<&2, M.Step>:
  List.replicate(M.Step, n, M.Undo{})

def undoes_fifty() -> {L.now(L.row(two(), after(List.append(&2, M.Step, edits(50n, 11n), undos(50n))), 0n)) == Some{10n} : Maybe<&2, Nat>}:
  {==}

def and_no_more() -> {L.now(L.row(two(), after(List.append(&2, M.Step, edits(51n, 11n), undos(60n))), 0n)) == Some{11n} : Maybe<&2, Nat>}:
  {==}

# 10. The words of the law, by themselves.

def the_open_map() -> {L.open(two(), after([M.Open{1n}, M.Edit{Some{21n}}, M.Open{2n}, M.Undo{}])) == 1n : Nat}:
  {==}

def a_drag_goes_on() -> {L.dragging(two(), after([M.Grab{}, M.Yes{}, M.Open{0n}, M.Open{2n}])) == True{} : Bool}:
  {==}

def no_drag_goes_on() -> {L.dragging(two(), after([M.Grab{}, M.Open{1n}])) == False{} : Bool}:
  {==}

def nor_after_escape() -> {L.dragging(two(), after([M.Grab{}, M.Cancel{}])) == False{} : Bool}:
  {==}

def nor_after_undo() -> {L.dragging(two(), after([M.Grab{}, M.Undo{}])) == False{} : Bool}:
  {==}

def the_question() -> {L.question(after([M.Edit{Some{11n}}, M.Ask{Some{12n}}, M.Open{1n}, M.Edit{None{}}])) ==
    Some{L.Asked{Some{12n}, after([M.Edit{Some{11n}}])}} : Maybe<&2, L.Asked>}:
  {==}

def no_question_after_yes() -> {L.question(after([M.Ask{Some{12n}}, M.Yes{}])) == None{} : Maybe<&2, L.Asked>}:
  {==}

def nor_after_no() -> {L.question(after([M.Ask{Some{12n}}, M.Cancel{}])) == None{} : Maybe<&2, L.Asked>}:
  {==}

def nor_after_a_new_drag() -> {L.question(after([M.Ask{Some{12n}}, M.Grab{}])) == None{} : Maybe<&2, L.Asked>}:
  {==}

def a_change_of_a_row() -> {L.edited(Some{12n}, Some{L.Row{11n, [10n], [13n]}}) == Some{L.Row{12n, [11n, 10n], []}} : Maybe<&2, L.Row>}:
  {==}

def the_same_again() -> {L.edited(Some{11n}, Some{L.Row{11n, [10n], [13n]}}) == Some{L.Row{11n, [10n], [13n]}} : Maybe<&2, L.Row>}:
  {==}

def a_refused_change() -> {L.edited(None{}, Some{L.Row{11n, [10n], [13n]}}) == Some{L.Row{11n, [10n], [13n]}} : Maybe<&2, L.Row>}:
  {==}

# `n` numbers down from `n + 9`.
def down(n: Nat) -> List<&2, Nat>:
  match n:
    case 0n:
      Nil{}
    case 1n+(+n):
      Nat.add(n, 10n) <> down(n)

# The 51st change: 60 comes in front of 59 to 10, and 10 goes.
def the_51st_change() -> {L.edited(Some{61n}, Some{L.Row{60n, down(50n), []}}) == Some{L.Row{61n, L.up_to(down(51n), 50n), []}} : Maybe<&2, L.Row>}:
  {==}

def fifty_of_them() -> {L.up_to([12n, 11n, 10n], 2n) == [12n, 11n] : List<&2, Nat>}:
  {==}

def undo_of_a_row() -> {L.undone(Some{L.Row{11n, [10n], [13n]}}) == Some{L.Row{10n, [], [11n, 13n]}} : Maybe<&2, L.Row>}:
  {==}

def redo_of_a_row() -> {L.redone(Some{L.Row{11n, [10n], [13n]}}) == Some{L.Row{13n, [11n, 10n], []}} : Maybe<&2, L.Row>}:
  {==}

# 11. The law itself, applied to a late Yes: map 0 is untouched since the question, so it becomes what
# the question said, whatever happened on map 1.
def untouched() -> List<&2, M.Step>:
  after([M.Ask{Some{11n}}, M.Open{1n}, M.Edit{Some{21n}}, M.Open{0n}])

def second(-A: Type, -B: Type, both: Pair(A, B)) -> B:
  (_, b) = both
  b

def by_the_law() -> L.Becomes(two(), untouched(), M.Yes{}, 0n, Some{L.Row{11n, [10n], []}}):
  second(Or(L.Same(two(), untouched(), M.Yes{}, 0n), Pair({0n == 0n : Nat}, Pair({Some{10n} == Some{10n} : Maybe<&2, Nat>},
      L.Becomes(two(), untouched(), M.Yes{}, 0n, Some{L.Row{11n, [10n], []}})))),
    {0n == 0n : Nat} -> L.Untouched(untouched(), two(), 0n) -> L.Becomes(two(), untouched(), M.Yes{}, 0n, Some{L.Row{11n, [10n], []}}),
    L.every_map_keeps_its_own_work(two(), M.Yes{} <> untouched(), 0n))({==})(({==}, ({==}, ({==}, Unit{}))))
