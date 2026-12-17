import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_canonical_law.bend as C
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_sum_order.bend as M
import ./proof_support_identity.bend as D
import ./proof_support_adequacy.bend as Aeq
import ./proof_support_blend_ends.bend as K
import ./proof_canonical_route.bend as Rr
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_scalar_order.bend as Scalar
import ./proof_canonical_scan_from_parameters.bend as Sfp
import ./proof_canonical_centres.bend as X
import ./proof_canonical_affine_points.bend as Aft
import ./proof_canonical_named.bend as N
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_parameters.bend as F
import ./proof_canonical_classifier_exact.bend as E
import ./proof_canonical_ordered_to_scan.bend as Back
import ./proof_canonical_implies_support.bend as Q

def Maximum(a: T.Rat, b: T.Rat) -> R.Maximum(a, b, A.maximum(a, b)):
  Pair.snd(R.Minimum(a, b, A.minimum(a, b)), R.Maximum(a, b, A.maximum(a, b)), Aeq.extrema(a, b))

def above_chosen(+a: T.Rat, +b: T.Rat, +m: T.Rat, +top: T.Rat, choice: Or(R.Same(m, a), R.Same(m, b)),
    a_fit: R.AtMost(a, top), b_fit: R.AtMost(b, top)) -> R.AtMost(m, top):
  match choice:
    case Inl{same}:
      H.le_trans(m, a, top, Z.same_at_most(m, a, same), a_fit)
    case Inr{same}:
      H.le_trans(m, b, top, Z.same_at_most(m, b, same), b_fit)

def compare_maxima(+a: T.Rat, +b: T.Rat, +m: T.Rat, +n: T.Rat,
    first: R.Maximum(a, b, m), last: R.Maximum(b, a, n)) -> R.Same(m, n):
  (am, (bm, mc)) = first
  (bn, (an, nc)) = last
  H.le_antisym(m, n, above_chosen(a, b, m, n, mc, an, bn), above_chosen(b, a, n, m, nc, bm, am))

def separation_swap(+a: T.Rat, +b: T.Rat) -> R.Same(S.separation(a, b), S.separation(b, a)):
  +x = A.minus(a, b)
  +y = A.minus(b, a)
  compare_maxima(x, y, A.maximum(x, y), A.maximum(y, x), Maximum(x, y), Maximum(y, x))

def compare_same_to(+a: T.Rat, +b: T.Rat, +x: T.Rat, same: R.Same(a, b), at: {A.eq(a, x) == True{} : Bool}) ->
    {A.eq(b, x) == True{} : Bool}:
  P.eq_complete(b, x, H.same_trans(b, a, x, H.same_sym(a, b, same), P.eq_sound(a, x, at)))

def compare_by_parts(+a: T.Rat, +b: T.Rat, +x: T.Rat, copies: Pair(R.Same(a, b), R.Same(a, b))) ->
    {A.eq(a, x) == A.eq(b, x) : Bool}:
  (one, two) = copies
  Rr.bool_iff(A.eq(a, x), A.eq(b, x), yes => compare_same_to(a, b, x, one, yes),
    yes => compare_same_to(b, a, x, H.same_sym(a, b, two), yes))

def compare_same(+a: T.Rat, +b: T.Rat, x: T.Rat, same: R.Same(a, b)) -> {A.eq(a, x) == A.eq(b, x) : Bool}:
  compare_by_parts(a, b, x, Sfp.copy_same(a, b, same))

def rat_sym(+a: T.Rat, +b: T.Rat) -> {A.eq(a, b) == A.eq(b, a) : Bool}:
  Rr.bool_iff(A.eq(a, b), A.eq(b, a), yes => Z.eq_swap(a, b, yes), yes => Z.eq_swap(b, a, yes))

def manhattan_swap(+a: T.Rat, +b: T.Rat, +c: T.Rat, +d: T.Rat) ->
    {A.eq(A.plus(S.separation(a, b), S.separation(c, d)), A.nat(1n)) ==
       A.eq(A.plus(S.separation(b, a), S.separation(d, c)), A.nat(1n)) : Bool}:
  +first = S.separation(a, b)
  +later = S.separation(c, d)
  +back = S.separation(b, a)
  +after = S.separation(d, c)
  compare_same(A.plus(first, later), A.plus(back, after), A.nat(1n),
    M.added_equal(first, back, later, after, separation_swap(a, b), separation_swap(c, d)))

def ReverseAdj(p: T.RectPair) ->
    {S.adjacent_pair(S.reverse_pair(p)) == S.adjacent_pair(p) : Bool}:
  T.RectPair{k, T.FloorRow{+a, +x, +z, +h}, T.FloorRow{+b, +u, +v, +y}, c, e, w} = p
  +forward = A.eq(A.plus(S.separation(A.of_signed(x), A.of_signed(u)), S.separation(A.of_signed(z), A.of_signed(v))), A.nat(1n))
  +back = A.eq(A.plus(S.separation(A.of_signed(u), A.of_signed(x)), S.separation(A.of_signed(v), A.of_signed(z))), A.nat(1n))
  %Rr.tile_eq_sym(b, a) :
    {Bool.not(A.tile_equal(b, a)) && A.eq(A.of_signed(y), A.of_signed(h)) && back ==
     Bool.not(_) && A.eq(A.of_signed(h), A.of_signed(y)) && forward : Bool}
  %rat_sym(A.of_signed(y), A.of_signed(h)) :
    {Bool.not(A.tile_equal(b, a)) && A.eq(A.of_signed(y), A.of_signed(h)) && back ==
     Bool.not(A.tile_equal(b, a)) && _ && forward : Bool}
  %manhattan_swap(A.of_signed(u), A.of_signed(x), A.of_signed(v), A.of_signed(z)) :
    {Bool.not(A.tile_equal(b, a)) && A.eq(A.of_signed(y), A.of_signed(h)) && back ==
     Bool.not(A.tile_equal(b, a)) && A.eq(A.of_signed(y), A.of_signed(h)) && _ : Bool}
  {==}

def ReverseValid(p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) ->
    {S.valid_pair(S.reverse_pair(p)) == True{} : Bool}:
  T.RectPair{+k, +a, +b, +c, +e, +w} = p
  +pair: T.RectPair = T.RectPair{k, a, b, c, e, w}
  %Equal.sym(Bool, S.adjacent_pair(S.reverse_pair(pair)), S.adjacent_pair(pair), ReverseAdj(pair)) :
    {S.body_fits(pair) && _ == True{} : Bool}
  valid

def straight_route(+p: T.RectPair) -> T.Route:
  S.address(p, [S.first_centre(p), S.last_centre(p)])

def actual_straight(p: T.RectPair) ->
    {B.vertices(straight_route(p)) == [S.first_centre(p), S.last_centre(p)] : List<&2, T.Point>}:
  T.RectPair{_, T.FloorRow{_, _, _, _}, T.FloorRow{_, _, _, _}, _, _, _} = p
  {==}

def straight_points(+p: T.RectPair) -> B.OrderedPoints(p, B.vertices(straight_route(p))):
  %Equal.sym(List<&2, T.Point>, B.vertices(straight_route(p)), [S.first_centre(p), S.last_centre(p)], actual_straight(p)) :
    B.OrderedPoints(p, _)
  +t_zero = A.nat(0n)
  +t_one = A.nat(1n)
  +p0 = S.first_centre(p)
  +p1 = S.last_centre(p)
  +leg = B.GameLeg(p)
  ([t_zero, t_one], D.and_intro(A.eq(t_zero, A.nat(0n)) && A.point_equal(p0, p0),
      S.parameter_tail([p1], [t_one], t_zero, leg),
    D.and_intro(A.eq(t_zero, A.nat(0n)), A.point_equal(p0, p0), {==}, N.point_refl(p0)),
    F.tail_complete([p1], [t_one], t_zero, leg,
      (F.unit_sound(t_one, {==}), (P.le_sound(t_zero, t_one, {==}), (K.affine_one(leg), P.same_refl(t_one)))))))

def straight_parameters(+p: T.RectPair) -> C.OrderedAffine(p, straight_route(p)):
  B.from_ordered_points(p, straight_route(p), straight_points(p))

def actual_gate(+p: T.RectPair, +r: T.Route, ready: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}) ->
    {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate}:
  +q: T.Query = T.Offer{p, r}
  Equal.trans(T.Gate, I.gate(q), S.classify(q), T.PairReady{p, r},
    Equal.sym(T.Gate, S.classify(q), I.gate(q), E.gate_agreement(q)), ready)

def add_gate(+p: T.RectPair, +r: T.Route, ready: {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    allowed: {O.check_gate(T.PairReady{p, r}) == True{} : Bool}) -> {O.check(T.Offer{p, r}) == True{} : Bool}:
  %Equal.sym(T.Gate, I.gate(T.Offer{p, r}), T.PairReady{p, r}, ready) : {O.check_gate(_) == True{} : Bool}
  allowed

def pair_positive(+p: T.RectPair, +r: T.Route, semantic: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    checks: Pair({O.check(T.Offer{p, r}) == True{} : Bool}, {O.check(T.Offer{p, r}) == True{} : Bool})) ->
    C.PositiveDuty(p, r):
  (yes, accepted) = checks
  (semantic, (yes, Q.accepted_if_canonical(T.Offer{p, r}, accepted)))

def with_straight(+p: T.RectPair, flags: Pair({S.valid_pair(p) == True{} : Bool},
    Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool}))) -> C.StraightDuty(p):
  (one, (two, three)) = flags
  +r = straight_route(p)
  pair_positive(p, r, N.straight_semantic(p, one),
    X.copies_true(O.check(T.Offer{p, r}), add_gate(p, r, actual_gate(p, r, N.straight_semantic(p, two)),
      Back.ordered_to_scan(p, r, three, straight_parameters(p)))))

def straight(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) -> C.StraightDuty(p):
  with_straight(p, Aft.three_checks(S.valid_pair(p), valid))

def directions_ready(+p: T.RectPair, flags: Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool})) ->
    Pair(C.StraightDuty(p), C.StraightDuty(S.reverse_pair(p))):
  (one, two) = flags
  (straight(p, one), straight(S.reverse_pair(p), ReverseValid(p, two)))

def both_directions(+p: T.RectPair) -> C.BothDirections(p):
  valid => directions_ready(p, X.copies_true(S.valid_pair(p), valid))
