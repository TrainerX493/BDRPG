import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# New in a folder that already holds a project.

def history() -> List<&2, M.Step>:
  R.saves(R.start(), 2n, M.New{1n}, 5n, 102n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{2n, 102n} : M.Step}
  R.unseen(history(), 2n, 1n, 1n, M.Manifest{102n, M.Project{0n}},
    M.folder(M.run(M.Go{2n, 102n} <> history()), 1n), M.Version{1n, M.Manifest{100n, M.Project{10n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
