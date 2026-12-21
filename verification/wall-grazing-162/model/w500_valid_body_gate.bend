import Base
import ./subject.bend as M

def and_checked_true(+a: Bool, +b: Bool, left: {a == True{} : Bool},
    right: {b == True{} : Bool}) -> {Bool.and(a, b) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(a, b), Bool.and(True{}, b), True{},
    Equal.cong(Bool, Bool, bit => Bool.and(bit, b), a, True{}, left), right)

def support_from_checks(+r: Nat, +half: Nat, +h: Nat,
    r_pos: {Nat.is_lt(0n, r) == True{} : Bool},
    fits: {Nat.is_lt(r, half) == True{} : Bool},
    h_pos: {Nat.is_lt(0n, h) == True{} : Bool}) ->
    {M.supported(r, half, h) == True{} : Bool}:
  Equal.trans(Bool, M.supported(r, half, h),
    Bool.and(Bool.and(Nat.is_lt(0n, r), Nat.is_lt(r, half)), Nat.is_lt(0n, h)),
    True{}, {==},
    and_checked_true(Bool.and(Nat.is_lt(0n, r), Nat.is_lt(r, half)), Nat.is_lt(0n, h),
      and_checked_true(Nat.is_lt(0n, r), Nat.is_lt(r, half), r_pos, fits), h_pos))

def w500_positive_radius() -> {Nat.is_lt(0n, 750n) == True{} : Bool}:
  {==}

def w500_radius_below_half() -> {Nat.is_lt(750n, 1000n) == True{} : Bool}:
  {==}

def w500_positive_height() -> {Nat.is_lt(0n, 1800n) == True{} : Bool}:
  {==}

def w500_body_support_gate_true() -> {M.supported(750n, 1000n, 1800n) == True{} : Bool}:
  support_from_checks(750n, 1000n, 1800n,
    w500_positive_radius(), w500_radius_below_half(), w500_positive_height())
