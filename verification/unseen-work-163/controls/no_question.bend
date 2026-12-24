import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks a folder that holds another project, and nobody asks whether to replace it.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start()),
    1n, M.SaveAs{3n}, 6n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 3n, 3n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 3n), M.Version{3n, M.Manifest{103n, M.Project{30n}}}, {==}, {==}, {==},
    claim(history())(step)(3n))
