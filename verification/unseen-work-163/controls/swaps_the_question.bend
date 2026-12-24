import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks path 3 for a Save As and is asked about the project there. By itself the question
# turns into one about path 4, where somebody else's project is.

def asked() -> List<&2, M.Step>:
  R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}, M.Repoint{4n, Some{4n}},
    M.Rewrite{4n, Some{M.Manifest{104n, M.Project{40n}}}}, M.Choose{1n, M.SaveAs{3n}}], R.start())

def theirs() -> M.Screen:
  M.Asks{4n, Some{M.Version{4n, M.Manifest{104n, M.Project{40n}}}}}

def shown() -> {L.showed(M.Go{1n, 101n}, asked()) == theirs() : M.Screen}:
  {==}

# The Yes that was meant for the first question replaces that project.
def lost() -> {M.inside(M.run(R.saves(M.Go{1n, 101n} <> asked(), 1n, M.Yes{}, 7n, 101n)), 4n) ==
    Some{M.Version{4n, M.Manifest{101n, M.Project{11n}}}} : Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.disobeys(claim, asked(), 1n, 101n, theirs(), shown(), same => R.none_picked(4n, same))
