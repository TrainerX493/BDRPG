import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 2 undoes its change and saves. The bytes are what editor 1 opened, but the file is a
# later one, and editor 1 replaces it. Nothing is lost here. The law still says no.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(M.Choose{2n, M.Edit{10n}} <> R.start(), 2n, M.Save{}, 6n, 102n), 1n, M.Save{}, 5n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.unseen(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n), M.Version{1n, M.Manifest{102n, M.Project{10n}}}, {==}, {==}, {==},
    claim(history())(step)(1n))
