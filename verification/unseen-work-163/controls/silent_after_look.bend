import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# The only look is followed by a step that shows nothing, in which the new file is written. An
# outside program rewrites the file before that step. That isn't the last instant.

def history() -> List<&2, M.Step>:
  M.Go{1n, 101n} <> M.Rewrite{1n, Some{M.Manifest{108n, M.Project{99n}}}} <>
    R.saves(R.start(), 1n, M.Save{}, 3n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{108n, M.Project{99n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{1n, M.Manifest{108n, M.Project{99n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{1n, M.Manifest{108n, M.Project{99n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}}, M.Version{1n, M.Manifest{108n, M.Project{99n}}},
    shown(), replaced(), never_agreed(), no_outsider())
