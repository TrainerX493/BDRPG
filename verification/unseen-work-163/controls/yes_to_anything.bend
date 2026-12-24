import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# What BDRPG did before #352. Editor 1 is asked about an unreadable file. It is repaired while the
# question is open. Yes replaces the repaired project, without a copy and without asking again.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start()),
    1n, M.Yes{}, 6n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 3n, 3n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 3n), M.Version{3n, M.Manifest{103n, M.Project{30n}}}, {==}, {==}, {==},
    claim(history())(step)(3n))
