import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_projection_reference.bend as P
import ./proof_support_nat.bend as N
import ./proof_support_primitives.bend as Q
import ./proof_support_projection.bend as J
import ./proof_support_int_project.bend as Z
import ./proof_support_order.bend as H
import ./proof_canonical_centres.bend as X
import ./proof_canonical_orientation.bend as V
import ./proof_canonical_pair_basis.bend as E
import ./proof_canonical_lattice_delta.bend as M

def middle_exact(+a: T.Signed, +b: T.Signed, +c: Nat) ->
    {A.cmp(I.middle(a, 1n+c), I.middle(b, 1n+c)) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}:
  +f = Nat.add(c, 1n+c)
  %Equal.sym(T.Rat, I.middle(a, 1n+c), A.of_signed(P.scaled_offset(a, 1n+f, 1n+c)), J.expand_direct(a, 1n+c)) :
    {A.cmp(_, I.middle(b, 1n+c)) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  %Equal.sym(T.Rat, I.middle(b, 1n+c), A.of_signed(P.scaled_offset(b, 1n+f, 1n+c)), J.expand_direct(b, 1n+c)) :
    {A.cmp(A.of_signed(P.scaled_offset(a, 1n+f, 1n+c)), _) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  M.scaled_cmp(a, b, f, 1n+c)

def middle_cmp(+a: T.Signed, +b: T.Signed, +cp: Nat) ->
    {A.cmp(I.middle(a, Nat.add(cp, 1n)), I.middle(b, Nat.add(cp, 1n))) ==
        A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}:
  %N.add_comm(1n, cp) : {A.cmp(I.middle(a, _), I.middle(b, _)) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  middle_exact(a, b, cp)

def elevation_exact(+a: T.Signed, +b: T.Signed, +q: Nat) ->
    {A.cmp(A.times(A.of_signed(a), A.nat(1n+q)), A.times(A.of_signed(b), A.nat(1n+q))) ==
       A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}:
  %Equal.sym(T.Rat, A.times(A.of_signed(a), A.nat(1n+q)), A.of_signed(P.scaled_offset(a, 1n+q, 0n)), Z.scale_of_int(a, 1n+q)) :
    {A.cmp(_, A.times(A.of_signed(b), A.nat(1n+q))) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  %Equal.sym(T.Rat, A.times(A.of_signed(b), A.nat(1n+q)), A.of_signed(P.scaled_offset(b, 1n+q, 0n)), Z.scale_of_int(b, 1n+q)) :
    {A.cmp(A.of_signed(P.scaled_offset(a, 1n+q, 0n)), _) == A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  M.scaled_cmp(a, b, q, 0n)

def elevation_cmp(+a: T.Signed, +b: T.Signed, +ep: Nat) ->
    {A.cmp(A.times(A.of_signed(a), A.nat(Nat.add(ep, 1n))), A.times(A.of_signed(b), A.nat(Nat.add(ep, 1n)))) ==
       A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}:
  %N.add_comm(1n, ep) :
    {A.cmp(A.times(A.of_signed(a), A.nat(_)), A.times(A.of_signed(b), A.nat(_))) ==
       A.cmp(A.of_signed(a), A.of_signed(b)) : Cmp}
  elevation_exact(a, b, ep)

def eq_result(c: Cmp, true_cmp: {Cmp.is_eq(c) == True{} : Bool}) -> {c == EQ{} : Cmp}:
  match c:
    case EQ{}:
      {==}
    case LT{}:
      Empty.absurd({LT{} == EQ{} : Cmp}, N.false_not_true(true_cmp))
    case GT{}:
      Empty.absurd({GT{} == EQ{} : Cmp}, N.false_not_true(true_cmp))

def same_result(+a: T.Rat, +b: T.Rat, equal: {A.cmp(a, b) == EQ{} : Cmp}) -> R.Same(a, b):
  Q.eq_sound(a, b, Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(a, b), EQ{}, equal))

def eq_num(+a: T.Rat, +b: T.Rat, true_cmp: {A.eq(a, b) == True{} : Bool}) ->
    {A.cmp(a, b) == EQ{} : Cmp}:
  eq_result(A.cmp(a, b), true_cmp)

def centre_plane(+h: T.Signed, +y: T.Signed, +q: Nat, same: {A.eq(A.of_signed(h), A.of_signed(y)) == True{} : Bool}) ->
    R.Same(A.times(A.of_signed(y), A.nat(Nat.add(q, 1n))), A.times(A.of_signed(h), A.nat(Nat.add(q, 1n)))):
  +a = A.times(A.of_signed(h), A.nat(Nat.add(q, 1n)))
  +b = A.times(A.of_signed(y), A.nat(Nat.add(q, 1n)))
  H.same_sym(a, b, same_result(a, b, Equal.trans(Cmp, A.cmp(a, b), A.cmp(A.of_signed(h), A.of_signed(y)), EQ{},
    elevation_cmp(h, y, q), eq_num(A.of_signed(h), A.of_signed(y), same))))

def StepShape(-ax: T.Rat, -az: T.Rat, -bx: T.Rat, -bz: T.Rat) -> Type:
  Or(Pair({A.cmp(ax, bx) == LT{} : Cmp}, {A.cmp(az, bz) == EQ{} : Cmp}),
    Or(Pair({A.cmp(ax, bx) == GT{} : Cmp}, {A.cmp(az, bz) == EQ{} : Cmp}),
      Or(Pair({A.cmp(ax, bx) == EQ{} : Cmp}, {A.cmp(az, bz) == LT{} : Cmp}),
         Pair({A.cmp(ax, bx) == EQ{} : Cmp}, {A.cmp(az, bz) == GT{} : Cmp}))))

def implied_cmp(+a: T.Signed, +b: T.Signed, +c: Nat, result: Cmp,
    lattice: {A.cmp(A.of_signed(a), A.of_signed(b)) == result : Cmp}) ->
    {A.cmp(I.middle(a, Nat.add(c, 1n)), I.middle(b, Nat.add(c, 1n))) == result : Cmp}:
  Equal.trans(Cmp, A.cmp(I.middle(a, Nat.add(c, 1n)), I.middle(b, Nat.add(c, 1n))),
    A.cmp(A.of_signed(a), A.of_signed(b)), result, middle_cmp(a, b, c), lattice)

def projected_pair(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed, +cp: Nat,
    which: Or(Pair({A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool},
                                  {A.eq(E.delta(c, d), A.nat(1n)) == True{} : Bool}),
                             Pair({A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool},
                                  {A.eq(E.delta(c, d), A.negative(A.nat(1n))) == True{} : Bool}))) ->
    StepShape(I.middle(a, Nat.add(cp, 1n)), I.middle(c, Nat.add(cp, 1n)),
              I.middle(b, Nat.add(cp, 1n)), I.middle(d, Nat.add(cp, 1n))):
  match which:
    case Inl{(x, z)}:
      Inr{Inr{Inl{(implied_cmp(a, b, cp, EQ{}, M.from_zero(a, b, x)), implied_cmp(c, d, cp, LT{}, M.from_east(c, d, z)))}}}
    case Inr{(x, z)}:
      Inr{Inr{Inr{(implied_cmp(a, b, cp, EQ{}, M.from_zero(a, b, x)), implied_cmp(c, d, cp, GT{}, M.from_west(c, d, z)))}}}

def projected_other(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed, +cp: Nat,
    which: Or(Pair({A.eq(E.delta(a, b), A.negative(A.nat(1n))) == True{} : Bool},
                                    {A.eq(E.delta(c, d), A.nat(0n)) == True{} : Bool}),
                               Or(Pair({A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool},
                                      {A.eq(E.delta(c, d), A.nat(1n)) == True{} : Bool}),
                                 Pair({A.eq(E.delta(a, b), A.nat(0n)) == True{} : Bool},
                                      {A.eq(E.delta(c, d), A.negative(A.nat(1n))) == True{} : Bool})))) ->
    StepShape(I.middle(a, Nat.add(cp, 1n)), I.middle(c, Nat.add(cp, 1n)),
              I.middle(b, Nat.add(cp, 1n)), I.middle(d, Nat.add(cp, 1n))):
  match which:
    case Inl{(x, z)}:
      Inr{Inl{(implied_cmp(a, b, cp, GT{}, M.from_west(a, b, x)), implied_cmp(c, d, cp, EQ{}, M.from_zero(c, d, z)))}} 
    case Inr{next}:
      projected_pair(a, b, c, d, cp, next)

def projected_cross(+a: T.Signed, +b: T.Signed, +c: T.Signed, +d: T.Signed, +cp: Nat, which: E.Cross(a, b, c, d)) ->
    StepShape(I.middle(a, Nat.add(cp, 1n)), I.middle(c, Nat.add(cp, 1n)),
              I.middle(b, Nat.add(cp, 1n)), I.middle(d, Nat.add(cp, 1n))):
  match which:
    case Inl{(x, z)}:
      Inl{(implied_cmp(a, b, cp, LT{}, M.from_east(a, b, x)), implied_cmp(c, d, cp, EQ{}, M.from_zero(c, d, z)))}
    case Inr{other}:
      projected_other(a, b, c, d, cp, other)

def CentreShape(-a: T.Point, -b: T.Point) -> Type:
  Pair(V.HeightSame(a, b), StepShape(X.x_coord(a), X.z_coord(a), X.x_coord(b), X.z_coord(b)))

def from_geometry(+p: T.RectPair, facts: E.Coordinates(p)) -> CentreShape(I.start(p), I.destination(p)):
  T.RectPair{_, T.FloorRow{_, x, z, h}, T.FloorRow{_, u, v, y}, +c, q, _} = p
  (_, (same_height, direction)) = facts
  (centre_plane(h, y, q, same_height), projected_cross(x, u, z, v, c, direction))

def centres_from_valid(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) -> CentreShape(I.start(p), I.destination(p)):
  from_geometry(p, E.coords_from_valid(p, valid))
