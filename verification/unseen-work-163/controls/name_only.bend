import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves. Editor 2 still knows the version before that, and replaces it anyway.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 5n, 102n)

def shown() -> {L.showed(M.Go{2n, 102n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{102n, M.Project{12n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 2n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 2n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 2n, 102n, 1n, 1n, M.Manifest{102n, M.Project{12n}},
    M.Version{1n, M.Manifest{101n, M.Project{11n}}}, shown(), replaced(), never_agreed(), no_outsider())
