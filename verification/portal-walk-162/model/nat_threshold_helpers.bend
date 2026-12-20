import Base

# Nonnegative gaps sum to zero exactly when both gaps are zero.
def sum_zero(x: Nat, y: Nat) ->
    {Nat.is_eq(Nat.add(x, y), 0n) ==
      Bool.and(Nat.is_eq(x, 0n), Nat.is_eq(y, 0n)) : Bool}:
  match x:
    case 0n:
      {==}
    case 1n+_:
      {==}

# On the discrete naturals, strict distance above one excludes just 0 and 1.
def gt_one_cases(d: Nat) ->
    {Nat.is_gt(d, 1n) ==
      Bool.not(Bool.or(Nat.is_eq(d, 0n), Nat.is_eq(d, 1n))) : Bool}:
  match d:
    case 0n:
      {==}
    case 1n:
      {==}
    case 2n+_:
      {==}
