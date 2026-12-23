import Base
import ./contact.bend as M
import ./model.bend as S

def authored_step() -> S.Fixture:
  S.Fixture{4n, 1n, 1n, 4n}

def roof(bottom: Nat) -> List<&2, M.Solid>:
  [M.Solid{7n, M.Point{3n, bottom, 1n}, 0n, 1n, 1n}]

def touch_geometry() -> Type:
  {S.observe(authored_step(), roof(6n)) ==
    S.Headroom{M.Clear{}, M.Clear{}, M.Clear{}, M.Clear{}} : S.Observation}

def overlap_geometry() -> Type:
  {S.observe(authored_step(), roof(5n)) ==
    S.Headroom{M.Clear{}, M.Clear{}, M.Blocked{1n, 2n, 0n, 7n},
      M.Blocked{0n, 1n, 0n, 7n}} : S.Observation}
