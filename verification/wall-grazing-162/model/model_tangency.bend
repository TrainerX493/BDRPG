import Base
import ./approved_contact/contact.bend as C
import ./approved_arithmetic.bend as A
import ./add_1000_750.bend as K
import ./strict.bend as T

def expanded_z_contact() -> {Nat.add(Nat.max(1000n, 1000n), 750n) == 1750n : Nat}:
  %Equal.sym(Nat, Nat.max(1000n, 1000n), 1000n, A.max_self(1000n)) :
    {Nat.add(_, 750n) == 1750n : Nat}
  K.add_1000_750()

# Preserve the Base Bool.pick's unused comparison and possible gap. None follows
# from the first strict inequality alone; do not evaluate the other branch.
def axis_reject_first(-p: Nat, -lo: Nat, -size: Nat, -below: Nat, -above: Nat,
    miss: {Nat.is_lt(lo, Nat.add(Nat.max(p, p), above)) == False{} : Bool}) ->
    {C.axis(p, p, lo, size, below, above) == None{} : Maybe<&2, Nat>}:
  -end = Nat.add(lo, Nat.add(size, below))
  %Equal.sym(Bool, Nat.is_lt(lo, Nat.add(Nat.max(p, p), above)), False{}, miss) :
    {Bool.pick(Maybe<&2, Nat>, _ && Nat.is_lt(Nat.min(p, p), end),
      Some{Nat.max(Nat.sub(lo, Nat.add(p, above)), Nat.sub(p, end))}, None{}) ==
      None{} : Maybe<&2, Nat>}
  {==}

def model_z_misses() -> {Nat.is_lt(1750n, Nat.add(Nat.max(1000n, 1000n), 750n)) == False{} : Bool}:
  -extent = Nat.add(Nat.max(1000n, 1000n), 750n)
  %Equal.sym(Nat, extent, 1750n, expanded_z_contact()) :
    {Nat.is_lt(1750n, _) == False{} : Bool}
  T.lt_self_false(1750n)

def model_z_touches() -> {C.axis(1000n, 1000n, 1750n, 500n, 750n, 750n) ==
    None{} : Maybe<&2, Nat>}:
  axis_reject_first(1000n, 1750n, 500n, 750n, 750n, model_z_misses())
