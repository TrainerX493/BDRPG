import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# The same story: editor 2 gets the lock that editor 1 gave up before it was done.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 5n, 101n), 2n, M.Save{}, 6n, 102n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{102n, M.Project{12n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{1n, M.Manifest{102n, M.Project{12n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{1n, M.Manifest{102n, M.Project{12n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.Version{1n, M.Manifest{102n, M.Project{12n}}}, shown(), replaced(), never_agreed(), no_outsider())
