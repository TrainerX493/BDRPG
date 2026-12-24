import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves. Editor 2 still knows the version before that, and replaces it anyway.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 5n, 102n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{2n, 102n} : M.Step}
  R.unseen(history(), 2n, 1n, 1n, M.Manifest{102n, M.Project{12n}},
    M.folder(M.run(M.Go{2n, 102n} <> history()), 1n), M.Version{1n, M.Manifest{101n, M.Project{11n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
