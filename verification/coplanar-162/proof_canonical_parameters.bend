import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_identity.bend as D
import ./proof_support_point.bend as J
import ./proof_canonical_scan.bend as B

def UnitRange(-t: T.Rat) -> Type:
  Pair(R.AtMost(A.nat(0n), t), R.AtMost(t, A.nat(1n)))

def unit_from_parts(+t: T.Rat,
    parts: Pair({A.le(A.nat(0n), t) == True{} : Bool}, {A.le(t, A.nat(1n)) == True{} : Bool})) ->
    UnitRange(t):
  (lo, hi) = parts
  (P.le_sound(A.nat(0n), t, lo), P.le_sound(t, A.nat(1n), hi))

def unit_sound(+t: T.Rat, yes: {S.unit_parameter(t) == True{} : Bool}) ->
    UnitRange(t):
  unit_from_parts(t, D.and_sound(A.le(A.nat(0n), t), A.le(t, A.nat(1n)), yes))

def unit_complete(+t: T.Rat, proof: UnitRange(t)) -> {S.unit_parameter(t) == True{} : Bool}:
  (lo, hi) = proof
  D.and_intro(A.le(A.nat(0n), t), A.le(t, A.nat(1n)),
    P.le_complete(A.nat(0n), t, lo), P.le_complete(t, A.nat(1n), hi))

# The actual paired traversal represents one exact parameter per point.
# A length mismatch is Empty, not a silently ignored point.
def ParameterTail(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, prev: T.Rat, +axis: T.Leg) -> Type:
  match ps ts:
    case Nil{} Nil{}:
      R.Same(prev, A.nat(1n))
    case Con{p, rest} Con{+t, more}:
      Pair(UnitRange(t), Pair(R.AtMost(prev, t),
        Pair(R.SamePoint(p, S.affine(axis, t)), ParameterTail(rest, more, t, axis))))
    case _ _:
      Empty

def param_extend(+p: T.Point, +t: T.Rat, +prev: T.Rat, +axis: T.Leg, -tail: Bool, -Rest: Type,
    parts: B.Parts4(S.unit_parameter(t), A.le(prev, t), A.point_equal(p, S.affine(axis, t)), tail),
    next_proof: {tail == True{} : Bool} -> Rest) ->
    Pair(UnitRange(t), Pair(R.AtMost(prev, t), Pair(R.SamePoint(p, S.affine(axis, t)), Rest))):
  (bounded, (ordered, (pos, rest))) = parts
  (unit_sound(t, bounded), (P.le_sound(prev, t, ordered),
    (J.point_sound(p, S.affine(axis, t), pos), next_proof(rest))))

def tail_sound(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, +prev: T.Rat, +axis: T.Leg,
    yes: {S.parameter_tail(ps, ts, prev, axis) == True{} : Bool}) ->
    ParameterTail(ps, ts, prev, axis):
  match ps ts:
    case Nil{} Nil{}:
      P.eq_sound(prev, A.nat(1n), yes)
    case Con{+p, +rest} Con{+t, +more}:
      +tail = S.parameter_tail(rest, more, t, axis)
      param_extend(p, t, prev, axis, tail, ParameterTail(rest, more, t, axis),
        B.and4_sound(S.unit_parameter(t), A.le(prev, t), A.point_equal(p, S.affine(axis, t)), tail, yes),
        ok => tail_sound(rest, more, t, axis, ok))
    case Nil{} Con{_, _}:
      N.false_not_true(yes)
    case Con{_, _} Nil{}:
      N.false_not_true(yes)

def certify_param(+p: T.Point, +t: T.Rat, +prev: T.Rat, +axis: T.Leg, -tail: Bool, -Rest: Type,
    proof: Pair(UnitRange(t), Pair(R.AtMost(prev, t), Pair(R.SamePoint(p, S.affine(axis, t)), Rest))),
    next_yes: Rest -> {tail == True{} : Bool}) ->
    {S.unit_parameter(t) && A.le(prev, t) && A.point_equal(p, S.affine(axis, t)) && tail == True{} : Bool}:
  (bounded, (ordered, (pos, rest))) = proof
  -u = S.unit_parameter(t)
  -o = A.le(prev, t)
  -a = A.point_equal(p, S.affine(axis, t))
  first = D.and_intro(u, o, unit_complete(t, bounded), P.le_complete(prev, t, ordered))
  head = D.and_intro(u && o, a, first, J.point_complete(p, S.affine(axis, t), pos))
  D.and_intro(u && o && a, tail, head, next_yes(rest))

def tail_complete(ps: List<&2, T.Point>, ts: List<&2, T.Rat>, +prev: T.Rat, +axis: T.Leg,
    proof: ParameterTail(ps, ts, prev, axis)) -> {S.parameter_tail(ps, ts, prev, axis) == True{} : Bool}:
  match ps ts:
    case Nil{} Nil{}:
      P.eq_complete(prev, A.nat(1n), proof)
    case Con{+p, +rest} Con{+t, +more}:
      certify_param(p, t, prev, axis, S.parameter_tail(rest, more, t, axis),
        ParameterTail(rest, more, t, axis), proof,
        next_proof => tail_complete(rest, more, t, axis, next_proof))
    case Nil{} Con{_, _}:
      Empty.absurd({False{} == True{} : Bool}, proof)
    case Con{_, _} Nil{}:
      Empty.absurd({False{} == True{} : Bool}, proof)
