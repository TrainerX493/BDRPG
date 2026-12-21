import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./approved_arithmetic.bend as A
import ./model_tangency.bend as T
import ./add_1000_750.bend as K
import ./w600_body_projection.bend as B
import ./w600_wall_projection.bend as W
import ./statements.bend as L

# The actual Z-axis arguments in C.segment. Only the endpoints' Z fields,
# body width, wall low Z and full depth enter this predicate.
def segment_z(body: C.Body, wall: C.Solid, from: C.Point, to: C.Point) -> Maybe<&2, Nat>:
  C.Body{w, _} = body
  C.Solid{_, low, _, _, dz} = wall
  C.Point{_, _, c} = low
  C.Point{_, _, z} = from
  C.Point{_, _, t} = to
  +r = {1n+w : Nat}
  C.axis(z, t, c, 1n+dz, r, r)

def w600_expanded_high() -> {Nat.add(1700n, Nat.add(600n, 750n)) == 3050n : Nat}:
  {==}

def w600_low_strict() ->
    {Nat.is_lt(1700n, Nat.add(Nat.max(1000n, 1000n), 750n)) == True{} : Bool}:
  %Equal.sym(Nat, Nat.add(Nat.max(1000n, 1000n), 750n), 1750n, T.expanded_z_contact()) :
    {Nat.is_lt(1700n, _) == True{} : Bool}
  {==}

def w600_high_strict() ->
    {Nat.is_lt(Nat.min(1000n, 1000n), Nat.add(1700n, Nat.add(600n, 750n))) ==
      True{} : Bool}:
  %Equal.sym(Nat, Nat.min(1000n, 1000n), 1000n, A.min_self(1000n)) :
    {Nat.is_lt(_, Nat.add(1700n, Nat.add(600n, 750n))) == True{} : Bool}
  %Equal.sym(Nat, Nat.add(1700n, Nat.add(600n, 750n)), 3050n, w600_expanded_high()) :
    {Nat.is_lt(1000n, _) == True{} : Bool}
  {==}

def w600_start_gap_low() -> {Nat.sub(1700n, Nat.add(1000n, 750n)) == 0n : Nat}:
  %Equal.sym(Nat, Nat.add(1000n, 750n), 1750n, K.add_1000_750()) :
    {Nat.sub(1700n, _) == 0n : Nat}
  {==}

def w600_start_gap_high() ->
    {Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n))) == 0n : Nat}:
  %Equal.sym(Nat, Nat.add(1700n, Nat.add(600n, 750n)), 3050n, w600_expanded_high()) :
    {Nat.sub(1000n, _) == 0n : Nat}
  {==}

def w600_outbound_z_gap_zero() ->
    {Nat.max(Nat.sub(1700n, Nat.add(1000n, 750n)),
      Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n)))) == 0n : Nat}:
  %Equal.sym(Nat, Nat.sub(1700n, Nat.add(1000n, 750n)), 0n, w600_start_gap_low()) :
    {Nat.max(_, Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n)))) == 0n : Nat}
  %Equal.sym(Nat, Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n))),
    0n, w600_start_gap_high()) : {Nat.max(0n, _) == 0n : Nat}
  {==}

def w600_literal_outbound_z_overlap() ->
    {C.axis(1000n, 1000n, 1700n, 600n, 750n, 750n) == Some{0n} : Maybe<&2, Nat>}:
  %Equal.sym(Bool, Nat.is_lt(1700n, Nat.add(Nat.max(1000n, 1000n), 750n)),
    True{}, w600_low_strict()) :
    {Bool.pick(Maybe<&2, Nat>, _ && Nat.is_lt(Nat.min(1000n, 1000n), Nat.add(1700n, Nat.add(600n, 750n))),
      Some{Nat.max(Nat.sub(1700n, Nat.add(1000n, 750n)),
        Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n))))}, None{}) == Some{0n} : Maybe<&2, Nat>}
  %Equal.sym(Bool, Nat.is_lt(Nat.min(1000n, 1000n), Nat.add(1700n, Nat.add(600n, 750n))),
    True{}, w600_high_strict()) :
    {Bool.pick(Maybe<&2, Nat>, True{} && _,
      Some{Nat.max(Nat.sub(1700n, Nat.add(1000n, 750n)),
        Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n))))}, None{}) == Some{0n} : Maybe<&2, Nat>}
  %Equal.sym(Nat, Nat.max(Nat.sub(1700n, Nat.add(1000n, 750n)),
      Nat.sub(1000n, Nat.add(1700n, Nat.add(600n, 750n)))), 0n, w600_outbound_z_gap_zero()) :
    {Some{_} == Some{0n} : Maybe<&2, Nat>}
  {==}

def w600_projected_outbound_z_overlap() ->
    {segment_z(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W600{})), L.exact_body(), B.w600_actual_body_projection()) :
    {segment_z(_, M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W600{})), L.wall600(), W.w600_actual_wall_projection()) :
    {segment_z(L.exact_body(), _, C.Point{1000n, 0n, 1000n},
      C.Point{3000n, 0n, 1000n}) == Some{0n} : Maybe<&2, Nat>}
  w600_literal_outbound_z_overlap()
