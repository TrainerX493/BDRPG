import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks a folder with another project for a Save As and says Yes. Another program takes
# that folder away. The editor makes the path lead to the open project's own folder, and saves
# over that one, which its user meant to keep.

def history() -> List<&2, M.Step>:
  L.goes_on(2n, 1n, 101n, M.Repoint{3n, None{}} <> M.Choose{1n, M.Yes{}} <>
    R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}, M.Choose{1n, M.SaveAs{3n}}], R.start()))

def linked() -> {M.at(M.run(M.Go{1n, 101n} <> history()), 3n) == Some{1n} : Maybe<&2, Nat>}:
  {==}

def lost() -> {M.inside(M.run(L.goes_on(8n, 1n, 101n, history())), 1n) == Some{M.Version{1n, M.Manifest{101n, M.Project{11n}}}} :
    Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.old_folder(1n, 4n, L.Keeps(M.kept_of(M.folder(M.run(history()), 1n)), M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history()), 1n))),
    {==}, R.leaves(history(), 1n, 101n, 1n, 3n, claim(history())(M.Go{1n, 101n})(1n)(3n)))
