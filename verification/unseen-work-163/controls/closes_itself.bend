import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves. Editor 2, who still has the version before, presses Save. Editor 2 closes, and
# its changes are gone.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 2n, 102n)

def shown() -> {L.showed(M.Go{2n, 102n}, history()) == M.Gone{} : M.Screen}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.disobeys(claim, history(), 2n, 102n, M.Gone{}, shown(), no => no)
