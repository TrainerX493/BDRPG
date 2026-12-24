import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# An outside program changes the file in place. It is still the same file, so editor 1
# replaces bytes that it never showed.

def history() -> List<&2, M.Step>:
  R.saves(M.Rewrite{1n, Some{M.Manifest{100n, M.Project{99n}}}} <> R.start(), 1n, M.Save{}, 5n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{100n, M.Project{99n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{1n, M.Manifest{100n, M.Project{99n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{1n, M.Manifest{100n, M.Project{99n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.Version{1n, M.Manifest{100n, M.Project{99n}}}, shown(), replaced(), never_agreed(), no_outsider())
