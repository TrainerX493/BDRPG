import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 is asked about an unreadable file and says Yes. No copy is made of the bytes that it
# replaces.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}], R.start()),
    1n, M.Yes{}, 6n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.uncopied(history(), M.Manifest{101n, M.Project{11n}}, M.folder(M.run(M.Go{1n, 101n} <> history()), 3n), {==}, {==},
    {==}, {==}, claim(history())(step)(3n))
