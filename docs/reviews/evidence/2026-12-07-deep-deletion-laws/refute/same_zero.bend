import Base
import ./LAWS.bend as L
import ./clash.bend as C

# same(0n, 0n) is False.

law same_refl_false:
  for f: @a: Nat -> {L.same(a, a) == True{} : Bool}
  Empty

def same_refl_false(f):
  C.clash(f(0n))
