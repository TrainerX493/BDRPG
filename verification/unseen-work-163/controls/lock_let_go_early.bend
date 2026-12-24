import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# The same story: editor 2 gets the lock that editor 1 gave up before it was done.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 5n, 101n), 2n, M.Save{}, 6n, 102n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n), M.Version{1n, M.Manifest{102n, M.Project{12n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
