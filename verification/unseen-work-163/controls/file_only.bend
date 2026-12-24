import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# An outside program changes the file in place. It is still the same file, so editor 1
# replaces bytes that it never showed.

def history() -> List<&2, M.Step>:
  R.saves(M.Rewrite{1n, Some{M.Manifest{100n, M.Project{99n}}}} <> R.start(), 1n, M.Save{}, 5n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n), M.Version{1n, M.Manifest{100n, M.Project{99n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
