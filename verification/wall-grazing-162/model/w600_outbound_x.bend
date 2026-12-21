import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./approved_arithmetic.bend as A
import ./add_1000_750.bend as K
import ./w600_body_projection.bend as B
import ./w600_wall_projection.bend as W
import ./statements.bend as L

# Exactly the X expression in signed C.segment, with outbound literal endpoints.
def segment_x(body: C.Body, wall: C.Solid, from: C.Point, to: C.Point) -> Maybe<&2, Nat>:
  C.Body{w, _} = body
  C.Solid{_, low, dx, _, _} = wall
  C.Point{a, _, _} = low
  C.Point{x, _, _} = from
  C.Point{u, _, _} = to
  +r = {1n+w : Nat}
  C.axis(x, u, a, 1n+dx, r, r)

def w600_x_endpoint_span() -> {Nat.add(1000n, 2000n) == 3000n : Nat}:
  {==}

def w600_x_endpoint_max() -> {Nat.max(1000n, 3000n) == 3000n : Nat}:
  Equal.trans(Nat, Nat.max(1000n, 3000n),
    Nat.max(1000n, Nat.add(1000n, 2000n)), 3000n,
    Equal.cong(Nat, Nat, x => Nat.max(1000n, x), 3000n, Nat.add(1000n, 2000n),
      Equal.sym(Nat, Nat.add(1000n, 2000n), 3000n, w600_x_endpoint_span())),
    Equal.trans(Nat, Nat.max(1000n, Nat.add(1000n, 2000n)),
      Nat.add(1000n, 2000n), 3000n, A.max_left(1000n, 2000n), w600_x_endpoint_span()))

def w600_x_endpoint_min() -> {Nat.min(1000n, 3000n) == 1000n : Nat}:
  %Equal.sym(Nat, Nat.add(1000n, 2000n), 3000n, w600_x_endpoint_span()) :
    {Nat.min(1000n, _) == 1000n : Nat}
  A.min_left(1000n, 2000n)

def w600_x_trailing_bound() -> {Nat.add(2000n, Nat.add(2000n, 750n)) == 4750n : Nat}:
  {==}

def w600_x_leading_upper() -> {Nat.add(Nat.max(1000n, 3000n), 750n) == 3750n : Nat}:
  %Equal.sym(Nat, Nat.max(1000n, 3000n), 3000n, w600_x_endpoint_max()) :
    {Nat.add(_, 750n) == 3750n : Nat}
  {==}

def w600_x_low_strict() -> {Nat.is_lt(2000n, Nat.add(Nat.max(1000n, 3000n), 750n)) == True{} : Bool}:
  %Equal.sym(Nat, Nat.add(Nat.max(1000n, 3000n), 750n), 3750n, w600_x_leading_upper()) :
    {Nat.is_lt(2000n, _) == True{} : Bool}
  {==}

def w600_x_high_strict() -> {Nat.is_lt(Nat.min(1000n, 3000n), Nat.add(2000n, Nat.add(2000n, 750n))) == True{} : Bool}:
  %Equal.sym(Nat, Nat.min(1000n, 3000n), 1000n, w600_x_endpoint_min()) :
    {Nat.is_lt(_, Nat.add(2000n, Nat.add(2000n, 750n))) == True{} : Bool}
  %Equal.sym(Nat, Nat.add(2000n, Nat.add(2000n, 750n)), 4750n, w600_x_trailing_bound()) :
    {Nat.is_lt(1000n, _) == True{} : Bool}
  {==}

def w600_x_front_gap() -> {Nat.sub(2000n, Nat.add(1000n, 750n)) == 250n : Nat}:
  %Equal.sym(Nat, Nat.add(1000n, 750n), 1750n, K.add_1000_750()) :
    {Nat.sub(2000n, _) == 250n : Nat}
  {==}

def w600_x_opposite_gap() -> {Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n))) == 0n : Nat}:
  %Equal.sym(Nat, Nat.add(2000n, Nat.add(2000n, 750n)), 4750n, w600_x_trailing_bound()) :
    {Nat.sub(1000n, _) == 0n : Nat}
  {==}

def w600_x_entry_gap() -> {Nat.max(Nat.sub(2000n, Nat.add(1000n, 750n)), Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n)))) == 250n : Nat}:
  %Equal.sym(Nat, Nat.sub(2000n, Nat.add(1000n, 750n)), 250n, w600_x_front_gap()) :
    {Nat.max(_, Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n)))) == 250n : Nat}
  %Equal.sym(Nat, Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n))), 0n, w600_x_opposite_gap()) :
    {Nat.max(250n, _) == 250n : Nat}
  A.max_zero(250n)

def w600_literal_outbound_x_first_entry() -> {C.axis(1000n, 3000n, 2000n, 2000n, 750n, 750n) == Some{250n} : Maybe<&2, Nat>}:
  %Equal.sym(Bool, Nat.is_lt(2000n, Nat.add(Nat.max(1000n, 3000n), 750n)), True{}, w600_x_low_strict()) :
    {Bool.pick(Maybe<&2, Nat>, _ && Nat.is_lt(Nat.min(1000n, 3000n), Nat.add(2000n, Nat.add(2000n, 750n))), Some{Nat.max(Nat.sub(2000n, Nat.add(1000n, 750n)), Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n))))}, None{}) == Some{250n} : Maybe<&2, Nat>}
  %Equal.sym(Bool, Nat.is_lt(Nat.min(1000n, 3000n), Nat.add(2000n, Nat.add(2000n, 750n))), True{}, w600_x_high_strict()) :
    {Bool.pick(Maybe<&2, Nat>, True{} && _, Some{Nat.max(Nat.sub(2000n, Nat.add(1000n, 750n)), Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n))))}, None{}) == Some{250n} : Maybe<&2, Nat>}
  %Equal.sym(Nat, Nat.max(Nat.sub(2000n, Nat.add(1000n, 750n)), Nat.sub(1000n, Nat.add(2000n, Nat.add(2000n, 750n)))), 250n, w600_x_entry_gap()) :
    {Some{_} == Some{250n} : Maybe<&2, Nat>}
  {==}

def w600_projected_outbound_x_first_entry() -> {segment_x(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})), C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{250n} : Maybe<&2, Nat>}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W600{})), L.exact_body(), B.w600_actual_body_projection()) :
    {segment_x(_, M.projected_wall(M.fixture(M.W600{})), C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{250n} : Maybe<&2, Nat>}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W600{})), L.wall600(), W.w600_actual_wall_projection()) :
    {segment_x(L.exact_body(), _, C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{250n} : Maybe<&2, Nat>}
  w600_literal_outbound_x_first_entry()
