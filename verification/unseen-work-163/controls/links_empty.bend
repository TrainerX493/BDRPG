import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks path 9, which leads nowhere, for a Save As. Another program is just replacing the
# open project's file, so that the project's own folder is empty for a moment. The editor takes
# that folder for the new one. Then the file is back, exactly as it was, and the save goes over it.

def was() -> M.Manifest:
  M.Manifest{100n, M.Project{10n}}

def history() -> List<&2, M.Step>:
  M.Rewrite{1n, None{}} <> R.saves(R.start(), 1n, M.SaveAs{9n}, 1n, 101n)

def linked() -> {M.at(M.run(M.Go{1n, 101n} <> history()), 9n) == Some{1n} : Maybe<&2, Nat>}:
  {==}

def lost() -> {M.inside(M.run(L.goes_on(10n, 1n, 101n, M.Rewrite{1n, Some{was()}} <> M.Go{1n, 101n} <> history())), 1n) ==
    Some{M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.old_folder(1n, 3n, L.Keeps(M.kept_of(M.folder(M.run(history()), 1n)), M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history()), 1n))),
    {==}, R.leaves(history(), 1n, 101n, 1n, 9n, claim(history())(M.Go{1n, 101n})(1n)(9n)))
