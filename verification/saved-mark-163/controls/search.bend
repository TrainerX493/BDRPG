import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Counts the histories of a few steps that make a law false, for the wrong editors that pass both
# laws. That none is found is no proof.

def steps() -> List<&2, M.Step>:
  [M.Refused{}, M.On{0n, M.Open{}}, M.On{1n, M.Open{}},
   M.On{0n, M.Change{11n, 0n}}, M.On{0n, M.Change{10n, 0n}}, M.On{1n, M.Change{21n, 1n}}, M.On{2n, M.Change{9n, 0n}},
   M.On{0n, M.Undo{10n}}, M.On{0n, M.Undo{11n}}, M.On{1n, M.Undo{20n}},
   M.On{0n, M.Rename{7n}}, M.On{0n, M.Rename{1n}}, M.On{1n, M.Rename{7n}},
   M.On{0n, M.Delete{}}, M.On{1n, M.Delete{}}, M.On{2n, M.Delete{}}, M.Add{8n},
   M.Save{True{}}, M.Save{False{}}, M.SaveAs{5n, True{}}, M.SaveAs{5n, False{}}, M.SaveAs{0n, True{}}]

def one_if(b: Bool) -> U32:
  match b:
    case True{}:
      1
    case False{}:
      0

# These are what refute.bend's `lost` and `stays` ask for.
def first_false(+history: List<&2, M.Step>) -> Bool:
  Bool.and(Bool.not(M.mark(M.run(R.start(), 0n, history))), Bool.not(R.equal(R.in_the_file(history), R.in_the_project(history))))

def second_false(+history: List<&2, M.Step>) -> Bool:
  Bool.and(M.mark(M.run(R.start(), 0n, history)),
    Bool.and(R.equal_maps(L.project(R.start(), history), L.saved(R.start(), history)), Bool.not(L.renamed(history))))

# Over every history of this many more steps. One that is shorter has `Refused` in it.
def count(more: Nat, next: List<&2, M.Step>, +second: Bool, +history: List<&2, M.Step>) -> U32:
  match more next:
    case 0n _:
      one_if(Bool.pick(Bool, second, second_false(history), first_false(history)))
    case 1n+_ Nil{}:
      0
    case 1n+(+more) Con{step, rest}:
      (count(more, steps(), second, step <> history) + count(1n+more, rest, second, history) : U32)

def main() -> IO(Unit):
  IO.print("law 1 false after " ++ U32.show(count(4n, steps(), False{}, Nil{})) ++
    ", law 2 false after " ++ U32.show(count(4n, steps(), True{}, Nil{})))
