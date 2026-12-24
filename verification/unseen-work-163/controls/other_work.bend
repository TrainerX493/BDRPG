import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves, and an empty project is what gets written.

def history() -> List<&2, M.Step>:
  R.saves(R.start(), 1n, M.Save{}, 5n, 101n)

def wrong(rule: L.SavedRight(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{0n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n))) -> Empty:
  (_, rest) = rule
  (work, _) = rest
  R.contents_differ(M.Project{0n}, M.Project{11n}, {==}, work)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  wrong(claim(history())(step)(1n))
