import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# New at path 2, which holds a project. The path is made to lead to a new folder, and nothing leads
# to that project any more.

def history() -> List<&2, M.Step>:
  M.Choose{1n, M.New{2n}} <> R.tell([M.Rewrite{2n, Some{M.Manifest{103n, M.Project{20n}}}}], R.start())

def moved(left: Pair({M.at(M.run(M.Go{1n, 101n} <> history()), 2n) == Some{2n} : Maybe<&2, Nat>},
    L.Keeps(M.kept_of(M.folder(M.run(history()), 2n)), M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history()), 2n))))) -> Empty:
  (stays, _) = left
  R.folders_differ(3n, 2n, {==}, stays)

def refuted(claim: R.Law1()) -> Empty:
  moved(R.leaves(history(), 1n, 101n, 2n, 2n, claim(history())(M.Go{1n, 101n})(2n)(2n)))
