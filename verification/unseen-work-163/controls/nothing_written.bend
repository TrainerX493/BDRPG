import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 says Saved, and the file is still the old one.

def history() -> List<&2, M.Step>:
  R.saves(R.start(), 1n, M.Save{}, 5n, 101n)

def wrong(rule: L.SavedRight(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 1n))) -> Empty:
  (file, _) = rule
  R.files_differ(Some{M.Manifest{100n, M.Project{10n}}}, Some{M.Manifest{101n, M.Project{11n}}}, {==}, file)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  wrong(R.saved(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}}, shown()))
