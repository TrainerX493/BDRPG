import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_witnesses.bend as W
import ./proof_support_nat.bend as N
import ./proof_support_order.bend as H
import ./proof_support_primitives.bend as P
import ./proof_support_sum_order.bend as J
import ./proof_support_center_agreement.bend as G
import ./proof_canonical_scan.bend as V
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scalar_order.bend as D
import ./proof_canonical_affine_operations.bend as Aft
import ./proof_canonical_geometry.bend as Geometry
import ./proof_canonical_straight.bend as Sg
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_implies_support.bend as F
import ./proof_canonical_witness_support.bend as Ws

def reject_bool(flag: Bool, impossible: {flag == True{} : Bool} -> Empty) -> {flag == False{} : Bool}:
  match flag:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, impossible({==}))

def add_swap(a: T.Rat, b: T.Rat) -> {A.plus(a, b) == A.plus(b, a) : T.Rat}:
  T.Frac{p, n, +d} = a
  T.Frac{q, m, +e} = b
  +da = Nat.add(d, 1n)
  +db = Nat.add(e, 1n)
  +p1 = Nat.mul(p, db)
  +p2 = Nat.mul(q, da)
  +n1 = Nat.mul(n, db)
  +n2 = Nat.mul(m, da)
  %N.add_comm(p1, p2) :
    {T.Frac{Nat.add(p1, p2), Nat.add(n1, n2), Nat.sub(Nat.mul(da, db), 1n)} ==
      T.Frac{_, Nat.add(n2, n1), Nat.sub(Nat.mul(db, da), 1n)} : T.Rat}
  %N.add_comm(n1, n2) :
    {T.Frac{Nat.add(p1, p2), Nat.add(n1, n2), Nat.sub(Nat.mul(da, db), 1n)} ==
      T.Frac{Nat.add(p1, p2), _, Nat.sub(Nat.mul(db, da), 1n)} : T.Rat}
  %N.mul_comm(da, db) :
    {T.Frac{Nat.add(p1, p2), Nat.add(n1, n2), Nat.sub(Nat.mul(da, db), 1n)} ==
      T.Frac{Nat.add(p1, p2), Nat.add(n1, n2), Nat.sub(_, 1n)} : T.Rat}
  {==}

def offset_cancels(+z: T.Rat, +step: T.Rat) -> R.Same(A.minus(A.plus(z, step), z), step):
  %Equal.sym(T.Rat, A.plus(z, step), A.plus(step, z), add_swap(z, step)) : R.Same(A.minus(_, z), step)
  Aft.minus_add_cancel(step, z)

def no_positive_shift(+z: T.Rat, same: R.Same(A.plus(z, A.nat(600n)), z)) -> Empty:
  +shift = A.nat(600n)
  +amount = A.minus(A.plus(z, shift), z)
  +none = A.nat(0n)
  N.false_not_true(Equal.trans(Bool, False{}, A.eq(shift, none), True{}, {==},
    P.eq_complete(shift, none, H.same_trans(shift, amount, none,
      H.same_sym(amount, shift, offset_cancels(z, shift)), H.same_trans(amount, A.minus(z, z), none,
        J.added_equal(A.plus(z, shift), z, A.negative(z), A.negative(z), same, P.same_refl(A.negative(z))),
        Aft.subtract_self(z))))))

def projection_z(a: T.Point, b: T.Point, same: R.SamePoint(a, b)) -> R.Same(X.z_coord(a), X.z_coord(b)):
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  (_, (_, zz)) = same
  zz

def detour_start_cross(+a: T.Point, +b: T.Point, +other: T.Rat, +h: T.Rat, +in_x: T.Rat,
    first: R.Same(X.z_coord(a), other),
    evidence: V.Chain([a, W.lift_z(a), W.lift_z(b), b], O.AlongX{}, True{}, h, other, in_x)) -> Empty:
  T.Point{_, _, +z} = a
  (_, (_, (_, (_, (raised, _))))) = evidence
  no_positive_shift(z, H.same_trans(A.plus(z, A.nat(600n)), other, z, raised, H.same_sym(z, other, first)))

def reversed_le_false(+a: T.Rat, +b: T.Rat, forwards: {A.cmp(a, b) == LT{} : Cmp}) -> {A.le(b, a) == False{} : Bool}:
  %Z.rat_reverse(a, b) : {Cmp.is_le(_) == False{} : Bool}
  %Equal.sym(Cmp, A.cmp(a, b), LT{}, forwards) : {Cmp.is_le(Z.reverse_cmp(_)) == False{} : Bool}
  {==}

def no_backward_step(+a: T.Point, +b: T.Point, +start: T.Rat, +finish: T.Rat,
    a_matches: R.Same(X.x_coord(a), start), b_matches: R.Same(X.x_coord(b), finish),
    forwards: {A.cmp(start, finish) == LT{} : Cmp}, back: R.AtMost(X.x_coord(b), X.x_coord(a))) -> Empty:
  N.false_not_true(Equal.trans(Bool, False{}, A.le(finish, start), True{},
    Equal.sym(Bool, A.le(finish, start), False{}, reversed_le_false(start, finish, forwards)),
    P.le_complete(finish, start,
      D.le_substitute(X.x_coord(b), X.x_coord(a), finish, start, H.same_sym(X.x_coord(b), finish, b_matches), a_matches, back))))

def backtrack_not_monotone(+a: T.Point, +b: T.Point, +h: T.Rat, +other: T.Rat, +start: T.Rat, +finish: T.Rat,
    a_matches: R.Same(X.x_coord(a), start), b_matches: R.Same(X.x_coord(b), finish),
    forwards: {A.cmp(start, finish) == LT{} : Cmp},
    evidence: V.Chain([a, b, a, b], O.AlongX{}, True{}, h, other, start)) -> Empty:
  T.Point{_, _, _} = a
  T.Point{_, _, _} = b
  (_, (_, (_, (_, (_, (_, (_, (_, (wrong, _))))))))) = evidence
  no_backward_step(a, b, start, finish, a_matches, b_matches, forwards, wrong)

def two_lt(c: Cmp, yes: {c == LT{} : Cmp}) -> Pair({c == LT{} : Cmp}, {c == LT{} : Cmp}):
  %Equal.sym(Cmp, c, LT{}, yes) : Pair({_ == LT{} : Cmp}, {_ == LT{} : Cmp})
  ({==}, {==})

def take_x(a: T.Point, b: T.Point, forward: {A.cmp(X.x_coord(a), X.x_coord(b)) == LT{} : Cmp}) ->
    {O.axis(a, b) == O.AlongX{} : O.Axis}:
  T.Point{+x, _, _} = a
  T.Point{+u, _, _} = b
  %Equal.sym(Cmp, A.cmp(x, u), LT{}, forward) : {Bool.pick(O.Axis, Cmp.is_eq(_), O.AlongZ{}, O.AlongX{}) == O.AlongX{} : O.Axis}
  {==}

def order_x_positive(a: T.Point, b: T.Point, +ps: List<&2, T.Point>,
    forwards: Pair({A.cmp(X.x_coord(a), X.x_coord(b)) == LT{} : Cmp}, {A.cmp(X.x_coord(a), X.x_coord(b)) == LT{} : Cmp})) ->
    {O.order_on_centres(a, b, ps) ==
      O.vertices(ps, O.AlongX{}, True{}, X.y_coord(a), X.z_coord(a), X.x_coord(a)) : Bool}:
  T.Point{+x, +y, +z} = a
  T.Point{+u, v, w} = b
  (xaxis, goes) = forwards
  %Equal.sym(O.Axis, O.axis(a, b), O.AlongX{}, take_x(a, b, xaxis)) :
    {O.vertices(ps, _, A.le(O.along(_, a), O.along(_, b)), y, O.across(_, a), O.along(_, a)) == O.vertices(ps, O.AlongX{}, True{}, y, z, x) : Bool}
  %Equal.sym(Cmp, A.cmp(x, u), LT{}, goes) :
    {O.vertices(ps, O.AlongX{}, Cmp.is_le(_), y, z, x) == O.vertices(ps, O.AlongX{}, True{}, y, z, x) : Bool}
  {==}

def read_relevant_steps(+a: T.Point, +b: T.Point, +ps: List<&2, T.Point>,
    moves: {A.cmp(X.x_coord(a), X.x_coord(b)) == LT{} : Cmp},
    passes: {O.order_on_centres(a, b, ps) == True{} : Bool}) ->
    V.Chain(ps, O.AlongX{}, True{}, X.y_coord(a), X.z_coord(a), X.x_coord(a)):
  +state = O.vertices(ps, O.AlongX{}, True{}, X.y_coord(a), X.z_coord(a), X.x_coord(a))
  V.scan_sound(ps, O.AlongX{}, True{}, X.y_coord(a), X.z_coord(a), X.x_coord(a),
    Equal.trans(Bool, state, O.order_on_centres(a, b, ps), True{},
      Equal.sym(Bool, O.order_on_centres(a, b, ps), state, order_x_positive(a, b, ps, two_lt(A.cmp(X.x_coord(a), X.x_coord(b)), moves))),
      passes))

def detour_order_no(+p: T.RectPair, forward: {A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp}) ->
    {O.check_gate(T.PairReady{p, Ws.generic_detour(p)}) == False{} : Bool}:
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  +first = I.start(p)
  +last = I.destination(p)
  +xs: List<&2, T.Point> = [a, W.lift_z(a), W.lift_z(b), b]
  reject_bool(O.order_on_centres(first, last, xs), yes =>
    detour_start_cross(a, b, X.z_coord(first), X.y_coord(first), X.x_coord(first),
      projection_z(a, first, G.first_centre_agrees(p)), read_relevant_steps(first, last, xs, forward, yes)))

def backtrack_check_two(+p: T.RectPair,
    orders: Pair({A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp},
                 {A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp})) ->
    {O.check_gate(T.PairReady{p, Ws.generic_backtrack(p)}) == False{} : Bool}:
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  (positive, check) = orders
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  +first = I.start(p)
  +last = I.destination(p)
  +xs: List<&2, T.Point> = [a, b, a, b]
  reject_bool(O.order_on_centres(first, last, xs), yes =>
    backtrack_not_monotone(a, b, X.y_coord(first), X.z_coord(first), X.x_coord(first), X.x_coord(last),
      F.projected_axis(O.AlongX{}, a, first, G.first_centre_agrees(p)),
      F.projected_axis(O.AlongX{}, b, last, G.last_centre_agrees(p)),
      positive, read_relevant_steps(first, last, xs, check, yes)))

def backtrack_order_no(+p: T.RectPair, forward: {A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp}) ->
    {O.check_gate(T.PairReady{p, Ws.generic_backtrack(p)}) == False{} : Bool}:
  backtrack_check_two(p, two_lt(A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))), forward))

def example_increasing() -> {A.cmp(X.x_coord(I.start(W.pair())), X.x_coord(I.destination(W.pair()))) == LT{} : Cmp}:
  +a: T.Signed = T.Signed{0n, 7n}
  +b: T.Signed = T.Signed{0n, 6n}
  Equal.trans(Cmp, A.cmp(I.middle(a, Nat.add(2400n, 1n)), I.middle(b, Nat.add(2400n, 1n))),
    A.cmp(A.of_signed(a), A.of_signed(b)), LT{}, Geometry.middle_cmp(a, b, 2400n), {==})
