import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Short stories with ends worked out by hand, for reading the model and the words of the laws. The
# steps are written in the order in which they happen.

# The project is in folder 0. Map 0 is called 1, holds 10 and has used 3 numbers. Map 1 is called 2,
# holds 20 and has used none.
def opened() -> List<&2, M.Sheet>:
  [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}]

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

# A change that uses no new number, such as a setting, and one that does, such as a new floor.
def change(map: Nat, content: Nat) -> M.Step:
  M.On{map, M.Change{content, 0n}}

def new_floor(map: Nat, content: Nat) -> M.Step:
  M.On{map, M.Change{content, 1n}}

def undo(map: Nat, content: Nat) -> M.Step:
  M.On{map, M.Undo{content}}

def open(map: Nat) -> M.Step:
  M.On{map, M.Open{}}

def rename(map: Nat, name: Nat) -> M.Step:
  M.On{map, M.Rename{name}}

def delete(map: Nat) -> M.Step:
  M.On{map, M.Delete{}}

def save() -> M.Step:
  M.Save{True{}}

# After these steps, the editor shows the mark, or it doesn't.
def Mark(-steps: List<&2, M.Step>) -> Type:
  {M.mark(M.run(opened(), 0n, after(steps))) == True{} : Bool}

def NoMark(-steps: List<&2, M.Step>) -> Type:
  {M.mark(M.run(opened(), 0n, after(steps))) == False{} : Bool}

# And the project file in this folder has these maps.
def InFile(-steps: List<&2, M.Step>, -folder: Nat, -maps: List<&2, M.Sheet>) -> Type:
  {M.file(M.run(opened(), 0n, after(steps)), folder) == Some{maps} : Maybe<&2, List<&2, M.Sheet>>}

# 1. A change brings the mark, and a save takes it away. Then the file has the change.

def just_opened() -> NoMark([]):
  {==}

def changed() -> Mark([change(0n, 11n)]):
  {==}

def not_in_the_file_yet() -> InFile([change(0n, 11n)], 0n, [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def saved() -> NoMark([change(0n, 11n), save()]):
  {==}

def in_the_file() -> InFile([change(0n, 11n), save()], 0n, [M.Sheet{1n, 11n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def nothing_changed() -> NoMark([change(0n, 10n), open(1n), M.Refused{}]):
  {==}

# 2. Undo back to what was saved takes the mark away, but not after a new floor: its number stays
# used, and the file doesn't say so yet.

def undone() -> NoMark([change(0n, 11n), undo(0n, 10n)]):
  {==}

def number_used() -> Mark([new_floor(0n, 11n), undo(0n, 10n)]):
  {==}

def number_saved() -> InFile([new_floor(0n, 11n), undo(0n, 10n), save()], 0n, [M.Sheet{1n, 10n, 4n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def undone_after_the_save() -> Mark([change(0n, 11n), save(), undo(0n, 10n)]):
  {==}

def and_redone() -> NoMark([change(0n, 11n), save(), undo(0n, 10n), undo(0n, 11n)]):
  {==}

# 3. Every map counts, not only the one on the screen.

def other_map() -> Mark([change(0n, 11n), open(1n)]):
  {==}

def one_of_two() -> Mark([change(0n, 11n), open(1n), change(1n, 21n), undo(1n, 20n)]):
  {==}

def both_back() -> NoMark([change(0n, 11n), open(1n), change(1n, 21n), undo(1n, 20n), open(0n), undo(0n, 10n)]):
  {==}

# 4. A save that fails changes neither the mark nor the file.

def failed() -> Mark([change(0n, 11n), M.Save{False{}}]):
  {==}

def file_as_before() -> InFile([change(0n, 11n), M.Save{False{}}], 0n, [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def failed_with_nothing_new() -> NoMark([M.Save{False{}}]):
  {==}

# 5. After adding, renaming or deleting a map, only a save takes the mark away.

def renamed() -> Mark([rename(1n, 7n)]):
  {==}

def renamed_back() -> Mark([rename(1n, 7n), rename(1n, 2n)]):
  {==}

def same_name() -> NoMark([rename(1n, 2n)]):
  {==}

def added() -> Mark([M.Add{7n}]):
  {==}

def added_and_saved() -> InFile([M.Add{7n}, save()], 0n, [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}, M.Sheet{7n, 0n, 0n}]):
  {==}

# The new map is gone again, but its number was used.
def added_and_deleted() -> Mark([M.Add{7n}, delete(2n)]):
  {==}

def its_place_stays() -> InFile([M.Add{7n}, delete(2n), save()], 0n, [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}, M.Gone{}]):
  {==}

def deleted() -> InFile([delete(0n), save(), M.Add{7n}, save()], 0n, [M.Gone{}, M.Sheet{2n, 20n, 0n}, M.Sheet{7n, 0n, 0n}]):
  {==}

# 6. After Save As the project is in the new folder. The old file stays as it was.

def saved_as() -> NoMark([change(0n, 11n), M.SaveAs{5n, True{}}]):
  {==}

def old_file() -> InFile([change(0n, 11n), M.SaveAs{5n, True{}}, change(0n, 12n), save()], 0n,
    [M.Sheet{1n, 10n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def new_file() -> InFile([change(0n, 11n), M.SaveAs{5n, True{}}, change(0n, 12n), save()], 5n,
    [M.Sheet{1n, 12n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

def stays_after_a_failed_save_as() -> InFile([M.SaveAs{5n, False{}}, change(0n, 11n), save()], 0n,
    [M.Sheet{1n, 11n, 3n}, M.Sheet{2n, 20n, 0n}]):
  {==}

# 7. The words of the laws, by themselves.

def story() -> List<&2, M.Step>:
  after([new_floor(0n, 11n), M.SaveAs{5n, True{}}, rename(1n, 7n), undo(0n, 10n), M.Add{8n}, M.SaveAs{6n, False{}}])

def in_the_project() -> {L.project(opened(), story()) ==
    [M.Sheet{1n, 10n, 4n}, M.Sheet{7n, 20n, 0n}, M.Sheet{8n, 0n, 0n}] : List<&2, M.Sheet>}:
  {==}

def at_the_last_save() -> {L.saved(opened(), story()) == [M.Sheet{1n, 11n, 4n}, M.Sheet{2n, 20n, 0n}] : List<&2, M.Sheet>}:
  {==}

def in_folder_5() -> {L.folder(0n, story()) == 5n : Nat}:
  {==}

def in_folder_0() -> {L.folder(0n, after([change(0n, 11n), save(), M.SaveAs{6n, False{}}])) == 0n : Nat}:
  {==}

def there_was_a_rename() -> {L.renamed(story()) == True{} : Bool}:
  {==}

def but_not_since_the_save() ->
    {L.renamed(after([rename(1n, 7n), M.Add{8n}, delete(0n), save(), change(1n, 21n)])) == False{} : Bool}:
  {==}

def nothing_happens_to_a_map_that_is_not_there() ->
    {L.project(opened(), after([delete(0n), change(0n, 11n), rename(4n, 7n)])) == [M.Gone{}, M.Sheet{2n, 20n, 0n}] : List<&2, M.Sheet>}:
  {==}

# 8. The laws, for one more story. Both premises of the second law are met, although a change, a
# rename and a Save As came before.

def told() -> List<&2, M.Step>:
  after([change(0n, 11n), rename(1n, 7n), M.SaveAs{5n, True{}}, new_floor(1n, 21n), save(), change(0n, 12n), undo(0n, 11n)])

def it_is_as_saved() -> {L.project(opened(), told()) == L.saved(opened(), told()) : List<&2, M.Sheet>}:
  {==}

def so_no_mark() -> {M.mark(M.run(opened(), 0n, told())) == False{} : Bool}:
  L.the_mark_goes_away_again(opened(), 0n, told(), it_is_as_saved(), {==})

def so_the_file_has_it() -> {M.file(M.run(opened(), 0n, told()), 5n) == Some{[M.Sheet{1n, 11n, 3n}, M.Sheet{7n, 21n, 1n}]} : Maybe<&2, List<&2, M.Sheet>>}:
  L.no_mark_means_all_is_saved(opened(), 0n, told(), so_no_mark())
