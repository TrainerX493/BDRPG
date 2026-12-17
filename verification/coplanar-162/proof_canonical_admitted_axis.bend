import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as P
import ./proof_support_order.bend as H
import ./proof_support_sum_order.bend as M
import ./proof_canonical_centres.bend as X
import ./proof_canonical_geometry.bend as C
import ./proof_canonical_orientation.bend as V
import ./proof_canonical_scan.bend as S
import ./proof_canonical_scalar_order.bend as D
import ./proof_canonical_scalar_inverse.bend as Q
import ./proof_canonical_affine_operations.bend as U

def WeakFacts(a: T.Point, b: T.Point, k: O.Axis) -> Type:
  Pair(R.Same(O.across(k, b), O.across(k, a)), {A.eq(O.along(k, a), O.along(k, b)) == False{} : Bool})

def AxisFacts(a: T.Point, b: T.Point) -> Type:
  Pair(V.HeightSame(a, b), WeakFacts(a, b, O.axis(a, b)))

def copies_false(bit: Bool, no: {bit == False{} : Bool}) ->
    Pair({bit == False{} : Bool}, {bit == False{} : Bool}):
  match bit:
    case False{}:
      ({==}, {==})
    case True{}:
      Empty.absurd(Pair({True{} == False{} : Bool}, {True{} == False{} : Bool}),
        N.false_not_true(Equal.sym(Bool, True{}, False{}, no)))

def x_verified(+x: T.Rat, h: T.Rat, +z: T.Rat, +u: T.Rat, w: T.Rat, +v: T.Rat,
    support: Pair({A.eq(x, u) == False{} : Bool}, {A.eq(x, u) == False{} : Bool}),
    across: {A.cmp(z, v) == EQ{} : Cmp}) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  (choice, still) = support
  %Equal.sym(Bool, A.eq(x, u), False{}, choice) :
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, Bool.pick(O.Axis, _, O.AlongZ{}, O.AlongX{}))
  (H.same_sym(z, v, C.same_result(z, v, across)), still)

def x_case(+x: T.Rat, h: T.Rat, +z: T.Rat, +u: T.Rat, w: T.Rat, +v: T.Rat,
    separate: {A.eq(x, u) == False{} : Bool}, across: {A.cmp(z, v) == EQ{} : Cmp}) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  x_verified(x, h, z, u, w, v, copies_false(A.eq(x, u), separate), across)

def z_verified(+x: T.Rat, h: T.Rat, +z: T.Rat, +u: T.Rat, w: T.Rat, +v: T.Rat,
    support: Pair({A.eq(x, u) == True{} : Bool}, {A.eq(x, u) == True{} : Bool}),
    separate: {A.eq(z, v) == False{} : Bool}) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  (choice, along) = support
  %Equal.sym(Bool, A.eq(x, u), True{}, choice) :
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, Bool.pick(O.Axis, _, O.AlongZ{}, O.AlongX{}))
  (H.same_sym(x, u, P.eq_sound(x, u, along)), separate)

def z_case(+x: T.Rat, h: T.Rat, +z: T.Rat, +u: T.Rat, w: T.Rat, +v: T.Rat,
    same: {A.cmp(x, u) == EQ{} : Cmp}, separate: {A.eq(z, v) == False{} : Bool}) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  z_verified(x, h, z, u, w, v, X.copies_true(A.eq(x, u),
    Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(x, u), EQ{}, same)), separate)

def z_case_lt_gt(+x: T.Rat, +h: T.Rat, +z: T.Rat, +u: T.Rat, +w: T.Rat, +v: T.Rat,
    choose: Or(Pair({A.cmp(x, u) == EQ{} : Cmp}, {A.cmp(z, v) == LT{} : Cmp}),
               Pair({A.cmp(x, u) == EQ{} : Cmp}, {A.cmp(z, v) == GT{} : Cmp}))) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  match choose:
    case Inl{(same, delta)}:
      z_case(x, h, z, u, w, v, same, Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(z, v), LT{}, delta))
    case Inr{(same, delta)}:
      z_case(x, h, z, u, w, v, same, Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(z, v), GT{}, delta))

def other_cases(+x: T.Rat, +h: T.Rat, +z: T.Rat, +u: T.Rat, +w: T.Rat, +v: T.Rat,
    choose: Or(Pair({A.cmp(x, u) == GT{} : Cmp}, {A.cmp(z, v) == EQ{} : Cmp}),
      Or(Pair({A.cmp(x, u) == EQ{} : Cmp}, {A.cmp(z, v) == LT{} : Cmp}),
         Pair({A.cmp(x, u) == EQ{} : Cmp}, {A.cmp(z, v) == GT{} : Cmp})))) ->
    WeakFacts(T.Point{x, h, z}, T.Point{u, w, v}, O.axis(T.Point{x, h, z}, T.Point{u, w, v})):
  match choose:
    case Inl{(delta, same)}:
      x_case(x, h, z, u, w, v, Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(x, u), GT{}, delta), same)
    case Inr{z_axis}:
      z_case_lt_gt(x, h, z, u, w, v, z_axis)

def from_step(a: T.Point, b: T.Point, choose: C.StepShape(X.x_coord(a), X.z_coord(a), X.x_coord(b), X.z_coord(b))) ->
    WeakFacts(a, b, O.axis(a, b)):
  T.Point{+x, +h, +z} = a
  T.Point{+u, +w, +v} = b
  match choose:
    case Inl{(delta, same)}:
      x_case(x, h, z, u, w, v, Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(x, u), LT{}, delta), same)
    case Inr{except}:
      other_cases(x, h, z, u, w, v, except)

def axis_from_shape(+a: T.Point, +b: T.Point, facts: C.CentreShape(a, b)) -> AxisFacts(a, b):
  (height, horizontal) = facts
  (height, from_step(a, b, horizontal))

def same_start_end(up: Bool, +a: T.Rat, +b: T.Rat, zero: R.Same(D.Offset(up, a, b), A.nat(0n))) -> R.Same(a, b):
  match up:
    case True{}:
      H.same_trans(a, A.plus(a, A.nat(0n)), b, H.same_sym(A.plus(a, A.nat(0n)), a, U.add_zero_exact(a)),
        H.same_trans(A.plus(a, A.nat(0n)), A.plus(a, A.minus(b, a)), b,
          M.added_equal(a, a, A.nat(0n), A.minus(b, a), P.same_refl(a), H.same_sym(A.minus(b, a), A.nat(0n), zero)),
          U.add_sub_restore(a, b)))
    case False{}:
      H.same_trans(a, A.minus(a, A.nat(0n)), b, H.same_sym(A.minus(a, A.nat(0n)), a, U.add_zero_exact(a)),
        H.same_trans(A.minus(a, A.nat(0n)), A.minus(a, A.minus(a, b)), b,
          D.minus_same(a, A.nat(0n), A.minus(a, b), H.same_sym(A.minus(a, b), A.nat(0n), zero)),
          U.sub_sub_restore(a, b)))

def delta_nonzero_case(bit: Bool, +up: Bool, +a: T.Rat, +b: T.Rat,
    actual: {A.eq(D.Offset(up, a, b), A.nat(0n)) == bit : Bool},
    distinct: {A.eq(a, b) == False{} : Bool}) -> {A.eq(D.Offset(up, a, b), A.nat(0n)) == False{} : Bool}:
  match bit:
    case False{}:
      actual
    case True{}:
      Empty.absurd({A.eq(D.Offset(up, a, b), A.nat(0n)) == False{} : Bool},
        N.false_not_true(Equal.trans(Bool, False{}, A.eq(a, b), True{},
          Equal.sym(Bool, A.eq(a, b), False{}, distinct), P.eq_complete(a, b,
            same_start_end(up, a, b, P.eq_sound(D.Offset(up, a, b), A.nat(0n), actual))))))

def delta_nonzero(+up: Bool, +a: T.Rat, +b: T.Rat, distinct: {A.eq(a, b) == False{} : Bool}) ->
    {A.eq(D.Offset(up, a, b), A.nat(0n)) == False{} : Bool}:
  delta_nonzero_case(A.eq(D.Offset(up, a, b), A.nat(0n)), up, a, b, {==}, distinct)

def inverse_for_axis(+up: Bool, +a: T.Rat, +b: T.Rat, direction: S.Direction(a, b, up),
    distinct: {A.eq(a, b) == False{} : Bool}) -> Q.Inverse(D.Offset(up, a, b)):
  Q.actual_inverse(D.Offset(up, a, b), D.offset_nonneg(up, a, b, direction), delta_nonzero(up, a, b, distinct))
