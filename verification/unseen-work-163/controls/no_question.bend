import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks a folder that holds another project, and nobody asks whether to replace it.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start()),
    1n, M.SaveAs{3n}, 6n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{3n, M.Version{3n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 3n) == Some{M.Version{3n, M.Manifest{103n, M.Project{30n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{3n, M.Manifest{103n, M.Project{30n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{3n, M.Manifest{103n, M.Project{30n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 3n, 3n, M.Manifest{101n, M.Project{11n}},
    M.Version{3n, M.Manifest{103n, M.Project{30n}}}, shown(), replaced(), never_agreed(), no_outsider())
