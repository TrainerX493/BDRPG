import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_body_projection.bend as B
import ./w600_wall_projection.bend as W
import ./statements.bend as L

# Exactly the Y expression in signed C.segment: body height, not radius.
def segment_y(body: C.Body, wall: C.Solid, from: C.Point, to: C.Point) -> Maybe<&2, Nat>:
  C.Body{_, h} = body
  C.Solid{_, low, _, dy, _} = wall
  C.Point{_, b, _} = low
  C.Point{_, y, _} = from
  C.Point{_, v, _} = to
  C.axis(y, v, b, dy, 0n, 1n+h)

def zero_plane_axis_from_strict(+wall_height: Nat, +body_height: Nat,
    lower: {Nat.is_lt(0n, Nat.add(Nat.max(0n, 0n), body_height)) == True{} : Bool},
    upper: {Nat.is_lt(Nat.min(0n, 0n), Nat.add(0n, Nat.add(wall_height, 0n))) == True{} : Bool}) ->
    {C.axis(0n, 0n, 0n, wall_height, 0n, body_height) == Some{0n} : Maybe<&2, Nat>}:
  %Equal.sym(Bool, Nat.is_lt(0n, Nat.add(Nat.max(0n, 0n), body_height)),
    True{}, lower) :
    {Bool.pick(Maybe<&2, Nat>, _ && Nat.is_lt(Nat.min(0n, 0n), Nat.add(0n, Nat.add(wall_height, 0n))),
      Some{Nat.max(Nat.sub(0n, Nat.add(0n, body_height)),
        Nat.sub(0n, Nat.add(0n, Nat.add(wall_height, 0n))))}, None{}) == Some{0n} : Maybe<&2, Nat>}
  %Equal.sym(Bool, Nat.is_lt(Nat.min(0n, 0n), Nat.add(0n, Nat.add(wall_height, 0n))),
    True{}, upper) :
    {Bool.pick(Maybe<&2, Nat>, True{} && _,
      Some{Nat.max(Nat.sub(0n, Nat.add(0n, body_height)),
        Nat.sub(0n, Nat.add(0n, Nat.add(wall_height, 0n))))}, None{}) == Some{0n} : Maybe<&2, Nat>}
  {==}

def w600_y_lower_strict() ->
    {Nat.is_lt(0n, Nat.add(Nat.max(0n, 0n), 1800n)) == True{} : Bool}:
  {==}

def w600_y_upper_strict() ->
    {Nat.is_lt(Nat.min(0n, 0n), Nat.add(0n, Nat.add(3000n, 0n))) == True{} : Bool}:
  {==}

def w600_literal_outbound_y_overlap() ->
    {C.axis(0n, 0n, 0n, 3000n, 0n, 1800n) == Some{0n} : Maybe<&2, Nat>}:
  zero_plane_axis_from_strict(3000n, 1800n, w600_y_lower_strict(), w600_y_upper_strict())

def w600_projected_outbound_y_overlap() ->
    {segment_y(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W600{})), L.exact_body(), B.w600_actual_body_projection()) :
    {segment_y(_, M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W600{})), L.wall600(), W.w600_actual_wall_projection()) :
    {segment_y(L.exact_body(), _, C.Point{1000n, 0n, 1000n},
      C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}
  w600_literal_outbound_y_overlap()
