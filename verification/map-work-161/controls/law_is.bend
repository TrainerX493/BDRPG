import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./refute.bend as R

# The claim that every refutation refutes is the law: each gives the other.

def the_law() -> R.Law():
  start => history => map => L.every_map_keeps_its_own_work(start, history, map)

def the_claim(claim: R.Law(), start: List<&2, Nat>, history: List<&2, M.Step>, map: Nat) -> L.Keeps(start, history, map):
  claim(start)(history)(map)
