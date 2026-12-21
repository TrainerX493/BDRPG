import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./statements.bend as L

def wall_at(z: Nat, dz_pred: Nat) -> C.Solid:
  C.Solid{83n, C.Point{2000n, 0n, z}, 1999n, 3000n, dz_pred}

def w600_subtract_half_thickness() -> {Nat.sub(2000n, 300n) == 1700n : Nat}:
  {==}

def w600_width_predecessor() -> {Nat.sub(Nat.add(300n, 300n), 1n) == 599n : Nat}:
  {==}

def w600_actual_wall_shape() ->
    {M.projected_wall(M.fixture(M.W600{})) ==
      wall_at(Nat.sub(2000n, 300n), Nat.sub(Nat.add(300n, 300n), 1n)) : C.Solid}:
  {==}

def w600_actual_wall_projection() ->
    {M.projected_wall(M.fixture(M.W600{})) == L.wall600() : C.Solid}:
  Equal.trans(C.Solid,
    M.projected_wall(M.fixture(M.W600{})),
    wall_at(Nat.sub(2000n, 300n), Nat.sub(Nat.add(300n, 300n), 1n)),
    L.wall600(),
    w600_actual_wall_shape(),
    Equal.trans(C.Solid,
      wall_at(Nat.sub(2000n, 300n), Nat.sub(Nat.add(300n, 300n), 1n)),
      wall_at(1700n, Nat.sub(Nat.add(300n, 300n), 1n)),
      L.wall600(),
      Equal.cong(Nat, C.Solid, z => wall_at(z, Nat.sub(Nat.add(300n, 300n), 1n)),
        Nat.sub(2000n, 300n), 1700n, w600_subtract_half_thickness()),
      Equal.cong(Nat, C.Solid, dz_pred => wall_at(1700n, dz_pred),
        Nat.sub(Nat.add(300n, 300n), 1n), 599n, w600_width_predecessor())))
