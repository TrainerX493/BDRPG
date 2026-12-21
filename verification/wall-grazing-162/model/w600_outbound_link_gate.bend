import Base
import ./subject.bend as M
import ./proof_support_nat.bend as N

# This is precisely the predicate used by frozen M.follow, before key lookup.
def scene_link_gate(s: M.Scene) -> Bool:
  M.Scene{_, a, b, wall, cell, _, _, _} = s
  M.linked(a, b, wall, cell)

def w600_ids_are_distinct() -> {Bool.not(Nat.is_eq(23n, 61n)) == True{} : Bool}:
  {==}

def w600_authored_link_gate() ->
    {scene_link_gate(M.fixture(M.W600{})) == True{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(61n, 61n), True{}, N.eq_refl(61n)) :
    {_ && Bool.not(Nat.is_eq(23n, 61n)) && Nat.is_eq(Nat.add(0n, 2000n), 2000n) &&
      Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) == True{} : Bool}
  %Equal.sym(Bool, Bool.not(Nat.is_eq(23n, 61n)), True{}, w600_ids_are_distinct()) :
    {True{} && _ && Nat.is_eq(Nat.add(0n, 2000n), 2000n) &&
      Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) == True{} : Bool}
  %Equal.sym(Bool, Nat.is_eq(Nat.add(0n, 2000n), 2000n), True{}, N.eq_refl(2000n)) :
    {True{} && True{} && _ && Nat.is_eq(0n, 0n) && Nat.is_eq(0n, 0n) == True{} : Bool}
  {==}
