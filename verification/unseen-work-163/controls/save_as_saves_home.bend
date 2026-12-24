import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks path 3, where another project is, for a Save As. Without a question it saves over
# its own project at path 1 instead, which its user meant to keep.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start()),
    1n, M.SaveAs{3n}, 5n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{100n, M.Project{10n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{1n, M.Manifest{100n, M.Project{10n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{1n, M.Manifest{100n, M.Project{10n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}}, M.Version{1n, M.Manifest{100n, M.Project{10n}}},
    shown(), replaced(), never_agreed(), no_outsider())
