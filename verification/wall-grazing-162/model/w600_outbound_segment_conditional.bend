import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./approved_arithmetic.bend as A
import ./statements.bend as L
import ./w600_wall_projection.bend as W
import ./w600_outbound_x.bend as X
import ./w600_outbound_y.bend as Y
import ./w600_outbound_z.bend as Z

def wall_tag(wall: C.Solid) -> Nat:
  C.Solid{tag, _, _, _, _} = wall
  tag

def segment_from_axis_answers(+body: C.Body, +wall: C.Solid,
    +from: C.Point, +to: C.Point, +leg: Nat, +rank: Nat) ->
    {C.segment(body, wall, from, to, leg, rank) ==
      C.contact(X.segment_x(body, wall, from, to),
        Y.segment_y(body, wall, from, to), Z.segment_z(body, wall, from, to),
        leg, rank, wall_tag(wall)) : C.Answer}:
  C.Body{w, h} = body
  C.Solid{tag, low, dx, dy, dz} = wall
  C.Point{a, b, c} = low
  C.Point{x, y, z} = from
  C.Point{u, v, t} = to
  {==}

def contact_actual_distances(tag: Nat) ->
    {C.contact(Some{250n}, Some{0n}, Some{0n}, 0n, 0n, tag) ==
      C.Blocked{0n, 250n, 0n, tag} : C.Answer}:
  %Equal.sym(Nat, Nat.add(250n, 0n), 250n, A.zero(250n)) :
    {C.Blocked{0n, _, 0n, tag} == C.Blocked{0n, 250n, 0n, tag} : C.Answer}
  {==}

def contact_from_axis_equalities(+x: Maybe<&2, Nat>, +y: Maybe<&2, Nat>,
    +z: Maybe<&2, Nat>, +tag: Nat,
    hx: {x == Some{250n} : Maybe<&2, Nat>},
    hy: {y == Some{0n} : Maybe<&2, Nat>},
    hz: {z == Some{0n} : Maybe<&2, Nat>}) ->
    {C.contact(x, y, z, 0n, 0n, tag) == C.Blocked{0n, 250n, 0n, tag} : C.Answer}:
  %Equal.sym(Maybe<&2, Nat>, x, Some{250n}, hx) :
    {C.contact(_, y, z, 0n, 0n, tag) == C.Blocked{0n, 250n, 0n, tag} : C.Answer}
  %Equal.sym(Maybe<&2, Nat>, y, Some{0n}, hy) :
    {C.contact(Some{250n}, _, z, 0n, 0n, tag) == C.Blocked{0n, 250n, 0n, tag} : C.Answer}
  %Equal.sym(Maybe<&2, Nat>, z, Some{0n}, hz) :
    {C.contact(Some{250n}, Some{0n}, _, 0n, 0n, tag) == C.Blocked{0n, 250n, 0n, tag} : C.Answer}
  contact_actual_distances(tag)

def segment_from_axis_equalities(+body: C.Body, +wall: C.Solid, +from: C.Point, +to: C.Point,
    hx: {X.segment_x(body, wall, from, to) == Some{250n} : Maybe<&2, Nat>},
    hy: {Y.segment_y(body, wall, from, to) == Some{0n} : Maybe<&2, Nat>},
    hz: {Z.segment_z(body, wall, from, to) == Some{0n} : Maybe<&2, Nat>}) ->
    {C.segment(body, wall, from, to, 0n, 0n) ==
      C.Blocked{0n, 250n, 0n, wall_tag(wall)} : C.Answer}:
  Equal.trans(C.Answer,
    C.segment(body, wall, from, to, 0n, 0n),
    C.contact(X.segment_x(body, wall, from, to), Y.segment_y(body, wall, from, to),
      Z.segment_z(body, wall, from, to), 0n, 0n, wall_tag(wall)),
    C.Blocked{0n, 250n, 0n, wall_tag(wall)},
    segment_from_axis_answers(body, wall, from, to, 0n, 0n),
    contact_from_axis_equalities(X.segment_x(body, wall, from, to),
      Y.segment_y(body, wall, from, to), Z.segment_z(body, wall, from, to),
      wall_tag(wall), hx, hy, hz))

def projected_w600_wall_tag() -> {wall_tag(M.projected_wall(M.fixture(M.W600{}))) == 83n : Nat}:
  Equal.trans(Nat, wall_tag(M.projected_wall(M.fixture(M.W600{}))), wall_tag(L.wall600()), 83n,
    Equal.cong(C.Solid, Nat, wall => wall_tag(wall),
      M.projected_wall(M.fixture(M.W600{})), L.wall600(), W.w600_actual_wall_projection()),
    {==})

def w600_literal_outbound_segment_from_axes(
    hx: {X.segment_x(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{250n} : Maybe<&2, Nat>},
    hy: {Y.segment_y(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>},
    hz: {Z.segment_z(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}) ->
    {C.segment(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) ==
      C.Blocked{0n, 250n, 0n, 83n} : C.Answer}:
  Equal.trans(C.Answer,
    C.segment(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n),
    C.Blocked{0n, 250n, 0n, wall_tag(M.projected_wall(M.fixture(M.W600{})))},
    C.Blocked{0n, 250n, 0n, 83n},
    segment_from_axis_equalities(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, hx, hy, hz),
    Equal.cong(Nat, C.Answer, tag => C.Blocked{0n, 250n, 0n, tag},
      wall_tag(M.projected_wall(M.fixture(M.W600{}))), 83n, projected_w600_wall_tag()))
