import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# What BDRPG did before #352. Editor 1 is asked about an unreadable file. It is repaired while the
# question is open. Yes replaces the repaired project, without a copy and without asking again.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start()),
    1n, M.Yes{}, 6n, 101n)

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
