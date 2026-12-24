import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./refute.bend as R

# The claims that the refutations refute are the two laws: each law gives its claim.

def law_1() -> R.Law1():
  history => step => folder => L.no_unseen_work_is_replaced(history, step, folder)

def law_2() -> R.Law2():
  history => e => button => id => path => version => quiet => wanted => there =>
    L.a_healthy_save_goes_through(history, e, button, id, path, version, quiet, wanted, there)
