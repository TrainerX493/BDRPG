import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Both editors save. Editor 1 is about to rename when editor 2 saves, all of it. Editor 1 then
# replaces editor 2's work, which it never showed.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 5n, 101n), 2n, M.Save{}, 6n, 102n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n), M.Version{1n, M.Manifest{102n, M.Project{12n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
