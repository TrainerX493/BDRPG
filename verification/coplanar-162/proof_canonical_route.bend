import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./proof_support_nat.bend as N
import ./proof_support_identity.bend as D
import ./proof_canonical_classify.bend as C

def bool_iff(a: Bool, b: Bool,
    to_b: {a == True{} : Bool} -> {b == True{} : Bool},
    to_a: {b == True{} : Bool} -> {a == True{} : Bool}) ->
    {a == b : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, N.false_not_true(to_b({==})))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, N.false_not_true(to_a({==})))

def frame_eq_sym(+a: T.Frame, +b: T.Frame) -> {A.frame_equal(a, b) == A.frame_equal(b, a) : Bool}:
  bool_iff(A.frame_equal(a, b), A.frame_equal(b, a),
      yes => D.frame_eq_complete(b, a, Equal.sym(T.Frame, a, b, D.frame_eq_sound(a, b, yes))),
      yes => D.frame_eq_complete(a, b, Equal.sym(T.Frame, b, a, D.frame_eq_sound(b, a, yes))))

def tile_eq_sym(+a: T.TileId, +b: T.TileId) -> {A.tile_equal(a, b) == A.tile_equal(b, a) : Bool}:
  bool_iff(A.tile_equal(a, b), A.tile_equal(b, a),
      yes => D.tile_eq_complete(b, a, Equal.sym(T.TileId, a, b, D.tile_eq_sound(a, b, yes))),
      yes => D.tile_eq_complete(a, b, Equal.sym(T.TileId, b, a, D.tile_eq_sound(b, a, yes))))

def route_checks(+p: T.RectPair, r: T.Route,
    start_same: @x:T.Point ->
      {A.point_equal(x, S.first_centre(p)) == A.point_equal(x, I.start(p)) : Bool},
    end_same: @x:T.Point ->
      {A.point_equal(x, S.last_centre(p)) == A.point_equal(x, I.destination(p)) : Bool}) ->
    {S.route_ok(p, r) == I.route_matches(p, r) : Bool}:
  match p r:
    case T.RectPair{+k, T.FloorRow{+a, _, _, _}, T.FloorRow{+b, _, _, _}, _, _, _}
        T.Route{+rk, +ra, +rb, +xs}:
      %frame_eq_sym(k, rk) : {S.route_ok(p, r) ==
        _ && A.tile_equal(ra, a) && A.tile_equal(rb, b) && I.has_terminals(xs, I.start(p), I.destination(p)) : Bool}
      %tile_eq_sym(a, ra) : {S.route_ok(p, r) ==
        A.frame_equal(k, rk) && _ && A.tile_equal(rb, b) && I.has_terminals(xs, I.start(p), I.destination(p)) : Bool}
      %tile_eq_sym(b, rb) : {S.route_ok(p, r) ==
        A.frame_equal(k, rk) && A.tile_equal(a, ra) && _ && I.has_terminals(xs, I.start(p), I.destination(p)) : Bool}
      %C.endpoint_checks(p, xs, start_same, end_same) : {S.route_ok(p, r) ==
        A.frame_equal(k, rk) && A.tile_equal(a, ra) && A.tile_equal(b, rb) && _ : Bool}
      {==}
