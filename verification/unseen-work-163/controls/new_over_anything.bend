import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# New in a folder that already holds a project.

def history() -> List<&2, M.Step>:
  R.saves(R.start(), 2n, M.New{1n}, 5n, 102n)

def shown() -> {L.showed(M.Go{2n, 102n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{102n, M.Project{0n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{100n, M.Project{10n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 2n, M.Version{1n, M.Manifest{100n, M.Project{10n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 2n, M.Version{1n, M.Manifest{100n, M.Project{10n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 2n, 102n, 1n, 1n, M.Manifest{102n, M.Project{0n}},
    M.Version{1n, M.Manifest{100n, M.Project{10n}}}, shown(), replaced(), never_agreed(), no_outsider())
