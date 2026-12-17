import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scan.bend as V
import ./proof_canonical_extent.bend as E
import ./proof_canonical_orientation.bend as Z
import ./proof_canonical_parameters.bend as F
import ./proof_canonical_scalar_order.bend as D
import ./proof_canonical_affine_points.bend as B

type Line is Data:
  Line{k: O.Axis, up: Bool, a: T.Point, b: T.Point, inv: T.Rat}

def axis(l: Line) -> O.Axis:
  Line{k, _, _, _, _} = l
  k

def up(l: Line) -> Bool:
  Line{_, d, _, _, _} = l
  d

def start(l: Line) -> T.Point:
  Line{_, _, a, _, _} = l
  a

def end(l: Line) -> T.Point:
  Line{_, _, _, b, _} = l
  b

def inverse(l: Line) -> T.Rat:
  Line{_, _, _, _, r} = l
  r

def height(l: Line) -> T.Rat:
  X.y_coord(start(l))

def across(+l: Line) -> T.Rat:
  O.across(axis(l), start(l))

def lo(+l: Line) -> T.Rat:
  O.along(axis(l), start(l))

def hi(+l: Line) -> T.Rat:
  O.along(axis(l), end(l))

def param(+l: Line, x: T.Rat) -> T.Rat:
  D.Rate(up(l), lo(l), x, inverse(l))

def extent_axis(l: Line, p: T.Point) -> T.Rat:
  O.along(axis(l), p)

def leg(+l: Line) -> T.Leg:
  T.Leg{start(l), end(l)}

def Direction(l: Line, a: T.Rat, b: T.Rat) -> Type:
  V.Direction(a, b, up(l))

def Scan(ps: List<&2, T.Point>, +l: Line, prev: T.Rat) -> Type:
  V.Chain(ps, axis(l), up(l), height(l), across(l), prev)

def Terminal(ps: List<&2, T.Point>, +l: Line, prev: T.Rat) -> Type:
  R.Same(E.last_along(ps, axis(l), prev), hi(l))

def CertHeight(+l: Line) -> Bool:
  A.eq(X.y_coord(end(l)), height(l))

def CertCross(+l: Line) -> Bool:
  A.eq(O.across(axis(l), end(l)), across(l))

def CertInv(l: Line) -> Bool:
  A.le(A.nat(0n), inverse(l))

def CertEnd(+l: Line) -> Bool:
  A.eq(param(l, hi(l)), A.nat(1n))

def Certificate(-l: Line) -> Type:
  Pair({CertHeight(l) == True{} : Bool}, Pair({CertCross(l) == True{} : Bool},
    Pair({CertInv(l) == True{} : Bool}, {CertEnd(l) == True{} : Bool})))

def Recovered(-ps: List<&2, T.Point>, -l: Line, -prev: T.Rat) -> Type:
  Exists(List<&2, T.Rat>, ts => F.ParameterTail(ps, ts, param(l, prev), leg(l)))

def make_cert(+l: Line, height_pass: R.Same(X.y_coord(end(l)), height(l)),
    across_pass: R.Same(O.across(axis(l), end(l)), across(l)),
    inv_pos: R.AtMost(A.nat(0n), inverse(l)), end_exact: R.Same(param(l, hi(l)), A.nat(1n))) -> Certificate(l):
  (P.eq_complete(X.y_coord(end(l)), height(l), height_pass),
    (P.eq_complete(O.across(axis(l), end(l)), across(l), across_pass),
      (P.le_complete(A.nat(0n), inverse(l), inv_pos), P.eq_complete(param(l, hi(l)), A.nat(1n), end_exact))))

def two_certs(-l: Line,
    hh: Pair({CertHeight(l) == True{} : Bool}, {CertHeight(l) == True{} : Bool}),
    cc: Pair({CertCross(l) == True{} : Bool}, {CertCross(l) == True{} : Bool}),
    ii: Pair({CertInv(l) == True{} : Bool}, {CertInv(l) == True{} : Bool}),
    ee: Pair({CertEnd(l) == True{} : Bool}, {CertEnd(l) == True{} : Bool})) -> Pair(Certificate(l), Certificate(l)):
  (h1, h2) = hh
  (c1, c2) = cc
  (i1, i2) = ii
  (e1, e2) = ee
  ((h1, (c1, (i1, e1))), (h2, (c2, (i2, e2))))

def copy_cert(+l: Line, cert: Certificate(l)) -> Pair(Certificate(l), Certificate(l)):
  (h, (c, (i, e))) = cert
  two_certs(l, X.copies_true(CertHeight(l), h), X.copies_true(CertCross(l), c),
    X.copies_true(CertInv(l), i), X.copies_true(CertEnd(l), e))

def subst_direction(d: Bool, +a: T.Rat, +b: T.Rat, +c: T.Rat, +e: T.Rat,
    left: R.Same(c, a), right: R.Same(b, e), edge: V.Direction(a, b, d)) -> V.Direction(c, e, d):
  match d:
    case True{}:
      D.le_substitute(a, b, c, e, left, right, edge)
    case False{}:
      D.le_substitute(b, a, e, c, H.same_sym(b, e, right), H.same_sym(c, a, left), edge)

def unpack_twice(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat,
    truths: Pair({O.vertices(ps, axis(l), up(l), height(l), across(l), prev) == True{} : Bool},
                 {O.vertices(ps, axis(l), up(l), height(l), across(l), prev) == True{} : Bool})) ->
    Pair(Scan(ps, l, prev), Scan(ps, l, prev)):
  (a, b) = truths
  (V.scan_sound(ps, axis(l), up(l), height(l), across(l), prev, a),
   V.scan_sound(ps, axis(l), up(l), height(l), across(l), prev, b))

def copy_scan(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat, proof: Scan(ps, l, prev)) ->
    Pair(Scan(ps, l, prev), Scan(ps, l, prev)):
  unpack_twice(ps, l, prev, X.copies_true(O.vertices(ps, axis(l), up(l), height(l), across(l), prev),
    V.scan_complete(ps, axis(l), up(l), height(l), across(l), prev, proof)))

def before_last_parts(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat,
    proof: E.Extent(ps, axis(l), up(l), height(l), across(l), prev),
    terminal: Terminal(ps, l, prev)) -> Direction(l, prev, hi(l)):
  (overall, _) = proof
  +last = E.last_along(ps, axis(l), prev)
  subst_direction(up(l), prev, last, prev, hi(l), P.same_refl(prev), terminal, overall)

def before_last(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat, proof: Scan(ps, l, prev),
    terminal: Terminal(ps, l, prev)) -> Direction(l, prev, hi(l)):
  before_last_parts(ps, l, prev, E.from_chain(ps, axis(l), up(l), height(l), across(l), prev, proof), terminal)

def finish(+l: Line, +prev: T.Rat, terminal: R.Same(prev, hi(l)), facts: Certificate(l)) ->
    R.Same(param(l, prev), A.nat(1n)):
  (_, (_, (nonneg, one))) = facts
  H.same_trans(param(l, prev), param(l, hi(l)), A.nat(1n),
    D.rate_same(up(l), lo(l), prev, hi(l), inverse(l), terminal, P.le_sound(A.nat(0n), inverse(l), nonneg)),
    P.eq_sound(param(l, hi(l)), A.nat(1n), one))

def rate_range(+l: Line, +x: T.Rat, lower: Direction(l, lo(l), x), upper: Direction(l, x, hi(l)),
    inv1: {CertInv(l) == True{} : Bool}, inv2: {CertInv(l) == True{} : Bool}, one: {CertEnd(l) == True{} : Bool}) ->
    F.UnitRange(param(l, x)):
  (D.rate_from_zero(up(l), lo(l), x, inverse(l), lower, P.le_sound(A.nat(0n), inverse(l), inv1)),
   D.rate_at_most_one(up(l), lo(l), x, hi(l), inverse(l), upper, P.le_sound(A.nat(0n), inverse(l), inv2),
     P.eq_sound(param(l, hi(l)), A.nat(1n), one)))

def point_proof(+l: Line, +p: T.Point, h: {CertHeight(l) == True{} : Bool}, c: {CertCross(l) == True{} : Bool},
    aff: R.Same(B.AlongBlend(axis(l), start(l), end(l), param(l, extent_axis(l, p))), extent_axis(l, p)),
    fixed: B.FlatAt(p, axis(l), height(l), across(l)), unit: {S.unit_parameter(param(l, extent_axis(l, p))) == True{} : Bool}) ->
    R.SamePoint(p, S.affine(leg(l), param(l, extent_axis(l, p)))):
  +t = param(l, extent_axis(l, p))
  +aim = B.AlongBlend(axis(l), start(l), end(l), t)
  B.place_affine_point(p, axis(l), start(l), end(l), t,
    (P.eq_sound(X.y_coord(end(l)), height(l), h), P.eq_sound(O.across(axis(l), end(l)), across(l), c)),
    unit, B.flat_join(p, axis(l), height(l), across(l), aim, fixed, H.same_sym(aim, extent_axis(l, p), aff)))

def yield_rate(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    range: F.UnitRange(param(l, extent_axis(l, p))),
    monotonic: R.AtMost(param(l, prev), param(l, extent_axis(l, p))),
    point: R.SamePoint(p, S.affine(leg(l), param(l, extent_axis(l, p)))),
    rest: Recovered(tail, l, extent_axis(l, p))) -> Recovered(p <> tail, l, prev):
  (more, future) = rest
  (param(l, extent_axis(l, p)) <> more, (range, (monotonic, (point, future))))

def node_with_range(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    monotonic: R.AtMost(param(l, prev), param(l, extent_axis(l, p))),
    truth: Pair({S.unit_parameter(param(l, extent_axis(l, p))) == True{} : Bool},
                {S.unit_parameter(param(l, extent_axis(l, p))) == True{} : Bool}),
    on: {S.unit_parameter(param(l, extent_axis(l, p))) == True{} : Bool} ->
        R.SamePoint(p, S.affine(leg(l), param(l, extent_axis(l, p)))),
    rest: Recovered(tail, l, extent_axis(l, p))) -> Recovered(p <> tail, l, prev):
  (r, s) = truth
  yield_rate(tail, l, p, prev,
    F.unit_sound(param(l, extent_axis(l, p)), r), monotonic, on(s), rest)

def parameter_node(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    fixed: B.FlatAt(p, axis(l), height(l), across(l)),
    proof1: Direction(l, lo(l), extent_axis(l, p)), proof2: Direction(l, lo(l), extent_axis(l, p)),
    from_prev: Direction(l, prev, extent_axis(l, p)), upper: Direction(l, extent_axis(l, p), hi(l)),
    h: {CertHeight(l) == True{} : Bool}, c: {CertCross(l) == True{} : Bool},
    invs: Pair({CertInv(l) == True{} : Bool}, Pair({CertInv(l) == True{} : Bool}, {CertInv(l) == True{} : Bool})),
    ends: Pair({CertEnd(l) == True{} : Bool}, {CertEnd(l) == True{} : Bool}),
    rest: Recovered(tail, l, extent_axis(l, p))) -> Recovered(p <> tail, l, prev):
  (inv_a, (inv_b, inv_c)) = invs
  (one_a, one_b) = ends
  +x = extent_axis(l, p)
  +t = param(l, x)
  +range_bool = S.unit_parameter(t)
  node_with_range(tail, l, p, prev,
    D.rate_monotone(up(l), lo(l), prev, x, inverse(l), from_prev, P.le_sound(A.nat(0n), inverse(l), inv_c)), 
    X.copies_true(range_bool, F.unit_complete(t, rate_range(l, x, proof1, upper, inv_a, inv_b, one_a))), 
    next => point_proof(l, p, h, c, 
      D.rate_recovers(up(l), lo(l), hi(l), x, inverse(l), proof2, P.eq_sound(param(l, hi(l)), A.nat(1n), one_b)),
      fixed, next), rest)

def nodes_with_cert(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    fixed: B.FlatAt(p, axis(l), height(l), across(l)),
    lower: Pair(Direction(l, lo(l), extent_axis(l, p)), Pair(Direction(l, lo(l), extent_axis(l, p)),
          Direction(l, lo(l), extent_axis(l, p)))),
    from_prev: Direction(l, prev, extent_axis(l, p)), upper: Direction(l, extent_axis(l, p), hi(l)),
    certs: Pair(Certificate(l), Certificate(l)), chain: Scan(tail, l, extent_axis(l, p)),
    terminal: Terminal(tail, l, extent_axis(l, p)),
    next: Direction(l, lo(l), extent_axis(l, p)) -> Scan(tail, l, extent_axis(l, p)) ->
      Terminal(tail, l, extent_axis(l, p)) -> Certificate(l) -> Recovered(tail, l, extent_axis(l, p))) ->
    Recovered(p <> tail, l, prev):
  (lower_a, (lower_b, lower_next)) = lower
  (curr, future) = certs
  (h, (c, (inv, end))) = curr
  parameter_node(tail, l, p, prev, fixed, lower_a, lower_b, from_prev, upper, h, c,
    B.three_checks(CertInv(l), inv), X.copies_true(CertEnd(l), end),
    next(lower_next, chain, terminal, future))

def nodes_with_scans(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    fixed: B.FlatAt(p, axis(l), height(l), across(l)),
    advance: Direction(l, lo(l), prev),
    step: Pair(Direction(l, prev, extent_axis(l, p)), Direction(l, prev, extent_axis(l, p))),
    chains: Pair(Scan(tail, l, extent_axis(l, p)), Scan(tail, l, extent_axis(l, p))),
    terminals: Pair(Terminal(tail, l, extent_axis(l, p)), Terminal(tail, l, extent_axis(l, p))),
    cert: Certificate(l),
    next: Direction(l, lo(l), extent_axis(l, p)) -> Scan(tail, l, extent_axis(l, p)) ->
      Terminal(tail, l, extent_axis(l, p)) -> Certificate(l) -> Recovered(tail, l, extent_axis(l, p))) ->
    Recovered(p <> tail, l, prev):
  (step_a, step_b) = step
  (bound_chain, future_chain) = chains
  (bound_terminal, future_terminal) = terminals
  +x = extent_axis(l, p)
  nodes_with_cert(tail, l, p, prev, fixed,
    E.copies_from_two(lo(l), x, up(l), E.copy_direction(up(l), lo(l), x,
      E.through(up(l), lo(l), prev, x, advance, step_a))),
    step_b, before_last(tail, l, x, bound_chain, bound_terminal),
    copy_cert(l, cert), future_chain, future_terminal, next)

def duplicated_terminal(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat,
    truth: Pair({A.eq(E.last_along(ps, axis(l), prev), hi(l)) == True{} : Bool},
                {A.eq(E.last_along(ps, axis(l), prev), hi(l)) == True{} : Bool})) ->
    Pair(Terminal(ps, l, prev), Terminal(ps, l, prev)):
  (a, b) = truth
  (P.eq_sound(E.last_along(ps, axis(l), prev), hi(l), a), P.eq_sound(E.last_along(ps, axis(l), prev), hi(l), b))

def copy_terminal(+ps: List<&2, T.Point>, +l: Line, +prev: T.Rat, terminal: Terminal(ps, l, prev)) ->
    Pair(Terminal(ps, l, prev), Terminal(ps, l, prev)):
  +t = E.last_along(ps, axis(l), prev)
  duplicated_terminal(ps, l, prev, X.copies_true(A.eq(t, hi(l)), P.eq_complete(t, hi(l), terminal)))

def step_tail(+tail: List<&2, T.Point>, +l: Line, +p: T.Point, +prev: T.Rat,
    proof: Pair(R.Same(X.y_coord(p), height(l)), Pair(R.Same(O.across(axis(l), p), across(l)),
      Pair(Direction(l, prev, extent_axis(l, p)), Scan(tail, l, extent_axis(l, p))))),
    after_start: Direction(l, lo(l), prev), term: Terminal(tail, l, extent_axis(l, p)), cert: Certificate(l),
    next: Direction(l, lo(l), extent_axis(l, p)) -> Scan(tail, l, extent_axis(l, p)) ->
      Terminal(tail, l, extent_axis(l, p)) -> Certificate(l) -> Recovered(tail, l, extent_axis(l, p))) ->
    Recovered(p <> tail, l, prev):
  (h, (c, (step, chain))) = proof
  +x = extent_axis(l, p)
  nodes_with_scans(tail, l, p, prev, (h, c), after_start, E.copy_direction(up(l), prev, x, step),
    copy_scan(tail, l, x, chain), copy_terminal(tail, l, x, term), cert, next)

def parameter_tail(ps: List<&2, T.Point>, +l: Line, +prev: T.Rat,
    after_start: Direction(l, lo(l), prev), proof: Scan(ps, l, prev), term: Terminal(ps, l, prev), 
    cert: Certificate(l)) -> Recovered(ps, l, prev):
  match ps:
    case Nil{}:
      ([], finish(l, prev, term, cert))
    case Con{+p, +rest}:
      T.Point{_, _, _} = p
      step_tail(rest, l, p, prev, proof, after_start, term, cert,
        a => chain => end_same => facts => parameter_tail(rest, l, extent_axis(l, p), a, chain, end_same, facts))
