import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_start_west_top.bend as T
import ./w500_start_west_axis.bend as W
import ./east_add_750.bend as A
import ./east_add_2000.bend as B

def east_left_leaf() -> {Nat.is_le(2750n, 3000n) == True{} : Bool}:
  {==}

def east_right_leaf() -> {Nat.is_le(3750n, 4000n) == True{} : Bool}:
  {==}

def east_left() -> {Nat.is_le(Nat.add(2000n, 750n), 3000n) == True{} : Bool}:
  Equal.trans(Bool, Nat.is_le(Nat.add(2000n, 750n), 3000n), Nat.is_le(2750n, 3000n), True{},
    Equal.cong(Nat, Bool, x => Nat.is_le(x, 3000n),
      Nat.add(2000n, 750n), 2750n, A.sum_2000()), east_left_leaf())

def east_right() -> {Nat.is_le(Nat.add(3000n, 750n), Nat.add(2000n, 2000n)) == True{} : Bool}:
  %A.sum_3000() : {Nat.is_le(_, Nat.add(2000n, 2000n)) == True{} : Bool}
  %B.sum_2000() : {Nat.is_le(3750n, _) == True{} : Bool}
  east_right_leaf()

def east_axis() -> {M.axis_supported(3000n, 2000n, 2000n, 750n) == True{} : Bool}:
  W.axis_from_both(3000n, 2000n, 2000n, 750n, east_left(), east_right())

# Actual East floor and foot fields of fixture(W500) and expect_b, respectively.
# This invokes floor_top only, not selector, stationary collision, or traversal.
def w500_east_floor_top() ->
    {M.floor_top(M.Floor{61n, 2000n, 0n, 0n}, C.Point{3000n, 0n, 1000n}, 2000n, 750n) ==
      True{} : Bool}:
  T.floor_top_from_checks(61n, 2000n, 0n, 0n, 3000n, 0n, 1000n, 2000n, 750n,
    T.w500_start_west_plane(), east_axis(), W.w500_start_west_axis_supported())
