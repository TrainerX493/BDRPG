import Base
import ./approved_arithmetic.bend as A

# Prove the shape with symbolic operands; only increment certificates compute.
# Rewrite forward: each left endpoint is the term in the body and the right
# endpoint is the external goal. k is live because assoc recurses on it.
def prepend(k: Nat, -a: Nat, -b: Nat, -c: Nat, -next_a: Nat, -next_c: Nat,
    ea: {Nat.add(k, a) == next_a : Nat}, ec: {Nat.add(k, c) == next_c : Nat},
    e: {Nat.add(a, b) == c : Nat}) ->
    {Nat.add(next_a, b) == next_c : Nat}:
  %ea : {Nat.add(_, b) == next_c : Nat}
  %ec : {Nat.add(Nat.add(k, a), b) == _ : Nat}
  %e : {Nat.add(Nat.add(k, a), b) == Nat.add(k, _) : Nat}
  A.assoc(k, a, b)
