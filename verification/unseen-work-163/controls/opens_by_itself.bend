import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves. Editor 2, who still has the version before, presses Save, and that is refused.
# By itself editor 2 opens what is there now, and then puts its own work back on top.

def refused() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 2n, 102n)

def shown() -> {L.showed(M.Go{2n, 102n}, refused()) == M.Opened{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

# Its user presses Save once more. Editor 1's work is gone, without a question.
def again() -> List<&2, M.Step>:
  R.saves(L.goes_on(2n, 2n, 102n, refused()), 2n, M.Save{}, 6n, 102n)

def lost() -> {M.inside(M.run(again()), 1n) == Some{M.Version{1n, M.Manifest{102n, M.Project{12n}}}} : Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.disobeys(claim, refused(), 2n, 102n, M.Opened{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}}, shown(), no => no)
