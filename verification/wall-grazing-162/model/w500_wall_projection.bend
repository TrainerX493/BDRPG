import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_wall_origin.bend as Z

def w500_wall_at_z(z: Nat) -> C.Solid:
  C.Solid{83n, C.Point{2000n, 0n, z}, 1999n, 3000n, 499n}

# Keep exactly the frozen W500 construction, preserving its arithmetic
# z-origin as the intermediate endpoint instead of assuming its value.
def w500_wall_projection_shape() ->
    {M.projected_wall(M.fixture(M.W500{})) ==
      w500_wall_at_z(Nat.sub(2000n, 250n)) : C.Solid}:
  {==}

# The literal right side is the unchanged expansion of L.wall500().
def w500_projected_wall() ->
    {M.projected_wall(M.fixture(M.W500{})) ==
      C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n} : C.Solid}:
  Equal.trans(C.Solid,
    M.projected_wall(M.fixture(M.W500{})),
    w500_wall_at_z(Nat.sub(2000n, 250n)),
    C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n},
    w500_wall_projection_shape(),
    Equal.cong(Nat, C.Solid, z => w500_wall_at_z(z),
      Nat.sub(2000n, 250n), 1750n, Z.w500_subtract_half_thickness()))
