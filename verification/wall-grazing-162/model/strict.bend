import Base

def lt_self_false(n: Nat) -> {Nat.is_lt(n, n) == False{} : Bool}:
  match n:
    case 0n: {==}
    case 1n+p: lt_self_false(p)

def strict_eq_false(-lhs: Nat, rhs: Nat, eq: {lhs == rhs : Nat}) ->
    {Nat.is_lt(lhs, rhs) == False{} : Bool}:
  %Equal.sym(Nat, lhs, rhs, eq) : {Nat.is_lt(_, rhs) == False{} : Bool}
  lt_self_false(rhs)
