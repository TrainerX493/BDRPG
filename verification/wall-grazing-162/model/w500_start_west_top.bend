import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_start_west_axis.bend as W

def and_from_checks(+a: Bool, +b: Bool,
    left: {a == True{} : Bool}, right: {b == True{} : Bool}) ->
    {Bool.and(a, b) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(a, b), Bool.and(True{}, b), True{},
    Equal.cong(Bool, Bool, bit => Bool.and(bit, b), a, True{}, left),
    right)

def floor_top_from_checks(+id: Nat, +x: Nat, +y: Nat, +z: Nat,
    +u: Nat, +v: Nat, +w: Nat, +cell: Nat, +radius: Nat,
    plane: {Nat.is_eq(y, v) == True{} : Bool},
    axis_x: {M.axis_supported(u, x, cell, radius) == True{} : Bool},
    axis_z: {M.axis_supported(w, z, cell, radius) == True{} : Bool}) ->
    {M.floor_top(M.Floor{id, x, y, z}, C.Point{u, v, w}, cell, radius) ==
      True{} : Bool}:
  Equal.trans(Bool,
    M.floor_top(M.Floor{id, x, y, z}, C.Point{u, v, w}, cell, radius),
    Bool.and(Bool.and(Nat.is_eq(y, v), M.axis_supported(u, x, cell, radius)),
      M.axis_supported(w, z, cell, radius)),
    True{}, {==},
    and_from_checks(Bool.and(Nat.is_eq(y, v), M.axis_supported(u, x, cell, radius)),
      M.axis_supported(w, z, cell, radius),
      and_from_checks(Nat.is_eq(y, v), M.axis_supported(u, x, cell, radius), plane, axis_x),
      axis_z))

def w500_start_west_plane() -> {Nat.is_eq(0n, 0n) == True{} : Bool}:
  {==}

def w500_start_west_floor_top() ->
    {M.floor_top(M.Floor{23n, 0n, 0n, 0n}, C.Point{1000n, 0n, 1000n}, 2000n, 750n) ==
      True{} : Bool}:
  floor_top_from_checks(23n, 0n, 0n, 0n, 1000n, 0n, 1000n, 2000n, 750n,
    w500_start_west_plane(),
    W.w500_start_west_axis_supported(),
    W.w500_start_west_axis_supported())
