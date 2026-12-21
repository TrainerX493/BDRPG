import Base
import ./subject.bend as M
import ./add_1000_750.bend as A

def west_axis_left() -> {Nat.is_le(750n, 1000n) == True{} : Bool}:
  {==}

def west_axis_right() -> {Nat.is_le(1750n, 2000n) == True{} : Bool}:
  {==}

def axis_from_both(+centre: Nat, +low: Nat, +cell: Nat, +radius: Nat,
    left: {Nat.is_le(Nat.add(low, radius), centre) == True{} : Bool},
    right: {Nat.is_le(Nat.add(centre, radius), Nat.add(low, cell)) == True{} : Bool}) ->
    {M.axis_supported(centre, low, cell, radius) == True{} : Bool}:
  Equal.trans(Bool, M.axis_supported(centre, low, cell, radius),
    Bool.and(True{}, Nat.is_le(Nat.add(centre, radius), Nat.add(low, cell))), True{},
    Equal.cong(Bool, Bool,
      b => Bool.and(b, Nat.is_le(Nat.add(centre, radius), Nat.add(low, cell))),
      Nat.is_le(Nat.add(low, radius), centre), True{}, left),
    right)

# Both horizontal coordinates of the frozen west start use this same axis.
# The right bound reuses the independently checked exact addition.
def w500_start_west_axis_supported() ->
    {M.axis_supported(1000n, 0n, 2000n, 750n) == True{} : Bool}:
  axis_from_both(1000n, 0n, 2000n, 750n, west_axis_left(),
    Equal.trans(Bool, Nat.is_le(Nat.add(1000n, 750n), Nat.add(0n, 2000n)),
      Nat.is_le(1750n, 2000n), True{},
      Equal.cong(Nat, Bool, upper => Nat.is_le(upper, 2000n),
        Nat.add(1000n, 750n), 1750n, A.add_1000_750()),
      west_axis_right()))
