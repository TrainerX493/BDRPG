import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_point.bend as J
import ./proof_canonical_centres.bend as X
import ./proof_canonical_parameters.bend as P
import ./proof_canonical_affine_points.bend as B

def LegStart(l: T.Leg) -> T.Point:
  T.Leg{a, _} = l
  a

def LegEnd(l: T.Leg) -> T.Point:
  T.Leg{_, b} = l
  b

def Agreement(-a: T.Leg, -b: T.Leg) -> Type:
  Pair({A.point_equal(LegStart(a), LegStart(b)) == True{} : Bool},
       {A.point_equal(LegEnd(a), LegEnd(b)) == True{} : Bool})

def both_agreements(-a: T.Leg, -b: T.Leg,
    first: Pair({A.point_equal(LegStart(a), LegStart(b)) == True{} : Bool},
                {A.point_equal(LegStart(a), LegStart(b)) == True{} : Bool}),
    last: Pair({A.point_equal(LegEnd(a), LegEnd(b)) == True{} : Bool},
               {A.point_equal(LegEnd(a), LegEnd(b)) == True{} : Bool})) -> Pair(Agreement(a, b), Agreement(a, b)):
  (l, r) = first
  (u, v) = last
  ((l, u), (r, v))

def copy_agreement(+a: T.Leg, +b: T.Leg, diff: Agreement(a, b)) -> Pair(Agreement(a, b), Agreement(a, b)):
  (first, last) = diff
  both_agreements(a, b, X.copies_true(A.point_equal(LegStart(a), LegStart(b)), first),
    X.copies_true(A.point_equal(LegEnd(a), LegEnd(b)), last))

def affine_by_legs(a: T.Leg, b: T.Leg, +t: T.Rat, same: Agreement(a, b), unit: {S.unit_parameter(t) == True{} : Bool}) ->
    R.SamePoint(S.affine(a, t), S.affine(b, t)):
  T.Leg{+p, +q} = a
  T.Leg{+x, +y} = b
  (first, last) = same
  B.affine_replace(p, q, x, y, t, J.point_sound(p, x, first), J.point_sound(q, y, last), unit)

def join_converted(+ps: List<&2, T.Point>, +ts: List<&2, T.Rat>, +a: T.Leg, +b: T.Leg,
    +p: T.Point, +t: T.Rat, +prev: T.Rat, order: R.AtMost(prev, t),
    bounded: Pair({S.unit_parameter(t) == True{} : Bool}, {S.unit_parameter(t) == True{} : Bool}),
    at: R.SamePoint(p, S.affine(a, t)), same: Agreement(a, b), remainder: P.ParameterTail(ps, ts, t, b)) ->
    P.ParameterTail(p <> ps, t <> ts, prev, b):
  (bound1, bound2) = bounded
  (P.unit_sound(t, bound1), (order, (X.point_chain(p, S.affine(a, t), S.affine(b, t), at,
    affine_by_legs(a, b, t, same, bound2)), remainder)))

def convert_node(+ps: List<&2, T.Point>, +ts: List<&2, T.Rat>, +a: T.Leg, +b: T.Leg,
    +p: T.Point, +t: T.Rat, +prev: T.Rat, proof: P.ParameterTail(p <> ps, t <> ts, prev, a),
    same: Pair(Agreement(a, b), Agreement(a, b)), recurse: P.ParameterTail(ps, ts, t, a) ->
      Agreement(a, b) -> P.ParameterTail(ps, ts, t, b)) -> P.ParameterTail(p <> ps, t <> ts, prev, b):
  (range, (order, (on, rest))) = proof
  (here, later) = same
  join_converted(ps, ts, a, b, p, t, prev, order, X.copies_true(S.unit_parameter(t), P.unit_complete(t, range)),
    on, here, recurse(rest, later))

def change_legs(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, +a: T.Leg, +b: T.Leg, +prev: T.Rat,
    proof: P.ParameterTail(ps, ts, prev, a), agree: Agreement(a, b)) -> P.ParameterTail(ps, ts, prev, b):
  match ps ts:
    case Nil{} Nil{}:
      proof
    case Con{+p, +rest} Con{+t, +more}:
      convert_node(rest, more, a, b, p, t, prev, proof, copy_agreement(a, b, agree),
        next => same => change_legs(rest, more, a, b, t, next, same))
    case Nil{} Con{_, _}:
      proof
    case Con{_, _} Nil{}:
      proof
