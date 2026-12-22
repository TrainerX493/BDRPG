import Base
import ./contact.bend as M

type Fixture is Data:
  Fixture{cell: Nat, half_body: Nat, low_y: Nat, high_y: Nat}

type Observation is Data:
  Outside{}
  Headroom{low: M.Answer, high: M.Answer, up: M.Answer, down: M.Answer}

def observe_route(+body: M.Body, +scene: List<&2, M.Solid>,
  +low_x: Nat, +high_x: Nat, +lift_x: Nat, +low_y: Nat, +high_y: Nat) -> Observation:
  Headroom{
    M.first(body, scene, M.Stand{M.Point{low_x, low_y, 2n}}),
    M.first(body, scene, M.Stand{M.Point{high_x, high_y, 2n}}),
    M.first(body, scene, M.Route{M.Point{low_x, low_y, 2n}, [M.X{lift_x}, M.Y{high_y}, M.X{high_x}]}),
    M.first(body, scene, M.Route{M.Point{high_x, high_y, 2n}, [M.X{lift_x}, M.Y{low_y}, M.X{low_x}]})}

# One flat-row pair of cardinally adjacent cells, with low cell origin x=0.
# The exposed inputs admit only the reviewed 4-unit fixture, not arbitrary placement.
def select(admitted: Bool, +cell: Nat, +half_body: Nat, low_y: Nat,
  high_y: Nat, scene: List<&2, M.Solid>) -> Observation:
  match admitted:
    case False{}:
      Outside{}
    case True{}:
      +half_cell = Nat.div(cell, 2n)
      observe_route(M.Body{Nat.sub(half_body, 1n), 1n}, scene,
        half_cell, Nat.add(cell, half_cell), Nat.sub(cell, half_body), low_y, high_y)

def observe(fixture: Fixture, scene: List<&2, M.Solid>) -> Observation:
  Fixture{+cell, +half_body, +low_y, +high_y} = fixture
  select(Nat.is_eq(cell, 4n) && Nat.is_eq(half_body, 1n) &&
    Nat.is_eq(low_y, 1n) && Nat.is_eq(high_y, 4n),
    cell, half_body, low_y, high_y, scene)
