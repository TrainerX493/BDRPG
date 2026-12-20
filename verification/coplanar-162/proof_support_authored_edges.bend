import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_projection_reference.bend as F
import ./statements/coplanar_rational_reference.bend as R
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_primitives.bend as Q
import ./proof_support_order.bend as O
import ./proof_support_projection.bend as J
import ./proof_support_int_project.bend as Z
import ./proof_support_width_shift.bend as W
import ./proof_canonical_integer.bend as K
import ./proof_canonical_pair_basis.bend as E
import ./proof_canonical_lattice_delta.bend as D
import ./proof_canonical_geometry.bend as G

# These are the actual per-axis rectangle endpoints in S.rectangle.
def authored_low(z: T.Signed, c: Nat) -> T.Rat:
  A.times(A.of_signed(z), A.nat(Nat.double(c)))

def authored_high(+z: T.Signed, +c: Nat) -> T.Rat:
  A.plus(authored_low(z, c), A.nat(Nat.double(c)))

def scaled(+z: T.Signed, +c: Nat, +offset: Nat) -> T.Rat:
  A.of_signed(F.scaled_offset(z, Nat.add(c, c), offset))

def low_exact(+z: T.Signed, +c: Nat) -> {authored_low(z, c) == scaled(z, c, 0n) : T.Rat}:
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    {A.times(A.of_signed(z), A.nat(_)) == scaled(z, c, 0n) : T.Rat}
  Z.scale_of_int(z, Nat.add(c, c))

def high_exact(+z: T.Signed, +c: Nat) -> {authored_high(z, c) == scaled(z, c, Nat.add(c, c)) : T.Rat}:
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    {A.plus(A.times(A.of_signed(z), A.nat(_)), A.nat(_)) == scaled(z, c, Nat.add(c, c)) : T.Rat}
  Z.shifted_scale(z, Nat.add(c, c), Nat.add(c, c))

def low_plus_cell(+z: T.Signed, +c: Nat) -> {A.plus(authored_low(z, c), A.nat(c)) == I.middle(z, c) : T.Rat}:
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    {A.plus(A.times(A.of_signed(z), A.nat(_)), A.nat(c)) == I.middle(z, c) : T.Rat}
  %Equal.sym(T.Rat, I.middle(z, c), scaled(z, c, c), J.expand_direct(z, c)) :
    {A.plus(A.times(A.of_signed(z), A.nat(Nat.add(c, c))), A.nat(c)) == _ : T.Rat}
  Z.shifted_scale(z, Nat.add(c, c), c)

def unit_mul_left(+c: Nat) -> {Nat.mul(1n, c) == c : Nat}:
  N.add_zero(c)

def offset_more(a: T.Signed, +d: Nat, +k: Nat, +c: Nat) ->
    {W.up(A.of_signed(F.scaled_offset(a, d, k)), c) == A.of_signed(F.scaled_offset(a, d, Nat.add(k, c))) : T.Rat}:
  T.Signed{+p, +n} = a
  %Equal.sym(Nat, Nat.mul(1n, c), c, unit_mul_left(c)) :
    {T.Frac{Nat.add(Nat.add(Nat.mul(d, p), k), _), Nat.mul(d, n), 0n} ==
     T.Frac{Nat.add(Nat.mul(d, p), Nat.add(k, c)), Nat.mul(d, n), 0n} : T.Rat}
  Equal.cong(Nat, T.Rat, l => {T.Frac{l, Nat.mul(d, n), 0n} : T.Rat},
    Nat.add(Nat.add(Nat.mul(d, p), k), c), Nat.add(Nat.mul(d, p), Nat.add(k, c)), N.add_assoc(Nat.mul(d, p), k, c))

def high_from_middle(+z: T.Signed, +c: Nat) ->
    {A.plus(I.middle(z, c), A.nat(c)) == authored_high(z, c) : T.Rat}:
  %Equal.sym(T.Rat, I.middle(z, c), scaled(z, c, c), J.expand_direct(z, c)) :
    {A.plus(_, A.nat(c)) == authored_high(z, c) : T.Rat}
  %Equal.sym(T.Rat, authored_high(z, c), scaled(z, c, Nat.add(c, c)), high_exact(z, c)) :
    {A.plus(scaled(z, c, c), A.nat(c)) == _ : T.Rat}
  %Equal.sym(T.Rat, A.plus(scaled(z, c, c), A.nat(c)), W.up(scaled(z, c, c), c), W.up_exact(scaled(z, c, c), c)) :
    {_ == scaled(z, c, Nat.add(c, c)) : T.Rat}
  offset_more(z, Nat.add(c, c), c, c)

def same_reflexive(+x: T.Rat) -> R.Same(x, x):
  O.le_antisym(x, x, O.le_refl(x), O.le_refl(x))

def from_structural(+a: T.Rat, -b: T.Rat, e: {a == b : T.Rat}) -> R.Same(a, b):
  %e : R.Same(a, _)
  same_reflexive(a)

def lower_from_middle(+z: T.Signed, +c: Nat) -> R.Same(A.minus(I.middle(z, c), A.nat(c)), authored_low(z, c)):
  %Equal.sym(R.SpecCrossSums, R.cleared_pair(A.minus(I.middle(z, c), A.nat(c)), authored_low(z, c)),
    R.cleared_pair(I.middle(z, c), A.plus(authored_low(z, c), A.nat(c))),
    W.cross_sub_to_add(I.middle(z, c), authored_low(z, c), c)) : R.balanced(_)
  from_structural(I.middle(z, c), A.plus(authored_low(z, c), A.nat(c)),
    Equal.sym(T.Rat, A.plus(authored_low(z, c), A.nat(c)), I.middle(z, c), low_plus_cell(z, c)))

def scaled_step_amount(+d: Nat, +left: Nat, +right: Nat, eq: {Nat.add(right, 0n) == Nat.add(left, 1n) : Nat}) ->
    {Nat.add(d, Nat.mul(d, left)) == Nat.mul(d, right) : Nat}:
  %Equal.sym(Nat, Nat.mul(d, right), Nat.mul(d, Nat.add(right, 0n)),
     Equal.cong(Nat, Nat, n => Nat.mul(d, n), right, Nat.add(right, 0n), Equal.sym(Nat, Nat.add(right, 0n), right, N.add_zero(right)))) :
    {Nat.add(d, Nat.mul(d, left)) == _ : Nat}
  %Equal.sym(Nat, Nat.add(right, 0n), Nat.add(left, 1n), eq) :
    {Nat.add(d, Nat.mul(d, left)) == Nat.mul(d, _) : Nat}
  %Equal.sym(Nat, Nat.mul(d, Nat.add(left, 1n)), Nat.add(Nat.mul(d, left), Nat.mul(d, 1n)), M.mul_distrib_right(d, left, 1n)) :
    {Nat.add(d, Nat.mul(d, left)) == _ : Nat}
  %Equal.sym(Nat, Nat.mul(d, 1n), d, Z.mul_one(d)) : {Nat.add(d, Nat.mul(d, left)) == Nat.add(Nat.mul(d, left), _) : Nat}
  N.add_comm(d, Nat.mul(d, left))

def cross_exact(+p: Nat, +n: Nat, +u: Nat, +v: Nat, eq: {Nat.add(p, v) == Nat.add(n, u) : Nat}) ->
    R.Same(K.integral(p, n), K.integral(u, v)):
  Q.eq_sound(K.integral(p, n), K.integral(u, v),
    Equal.trans(Bool, A.eq(K.integral(p, n), K.integral(u, v)), Nat.is_eq(Nat.add(p, v), Nat.add(n, u)), True{},
      K.equal(p, n, u, v), N.eq_complete(Nat.add(p, v), Nat.add(n, u), eq)))

def adjoining_offsets(a: T.Signed, b: T.Signed, +d: Nat, eq: {Nat.add(D.Right(a, b), 0n) == Nat.add(D.Left(a, b), 1n) : Nat}) ->
    R.Same(A.of_signed(F.scaled_offset(a, d, d)), A.of_signed(F.scaled_offset(b, d, 0n))):
  T.Signed{+p, +n} = a
  T.Signed{+u, +v} = b
  cross_exact(Nat.add(Nat.mul(d, p), d), Nat.mul(d, n), Nat.add(Nat.mul(d, u), 0n), Nat.mul(d, v),
    %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(d, p), d), Nat.mul(d, v)), Nat.add(d, Nat.mul(d, Nat.add(p, v))), D.left_scaled(p, v, d, d)) :
       {_ == Nat.add(Nat.mul(d, n), Nat.add(Nat.mul(d, u), 0n)) : Nat}
    %Equal.sym(Nat, Nat.add(Nat.mul(d, n), Nat.add(Nat.mul(d, u), 0n)), Nat.mul(d, Nat.add(n, u)), D.right_scaled(n, u, d, 0n)) :
      {Nat.add(d, Nat.mul(d, Nat.add(p, v))) == _ : Nat}
    %N.add_comm(v, p) : {Nat.add(d, Nat.mul(d, _)) == Nat.mul(d, Nat.add(n, u)) : Nat}
    %N.add_comm(u, n) : {Nat.add(d, Nat.mul(d, Nat.add(v, p))) == Nat.mul(d, _) : Nat}
    scaled_step_amount(d, Nat.add(v, p), Nat.add(u, n), eq))

def positive_seam(+a: T.Signed, +b: T.Signed, +c: Nat, eq: {Nat.add(D.Right(a, b), 0n) == Nat.add(D.Left(a, b), 1n) : Nat}) ->
    R.Same(authored_high(a, c), authored_low(b, c)):
  %Equal.sym(T.Rat, authored_high(a, c), scaled(a, c, Nat.add(c, c)), high_exact(a, c)) : R.Same(_, authored_low(b, c))
  %Equal.sym(T.Rat, authored_low(b, c), scaled(b, c, 0n), low_exact(b, c)) : R.Same(scaled(a, c, Nat.add(c, c)), _)
  adjoining_offsets(a, b, Nat.add(c, c), eq)

def reverse_step(a: T.Signed, b: T.Signed, e: {Nat.add(D.Right(a, b), 1n) == Nat.add(D.Left(a, b), 0n) : Nat}) ->
    {Nat.add(D.Right(b, a), 0n) == Nat.add(D.Left(b, a), 1n) : Nat}:
  T.Signed{+p, +n} = a
  T.Signed{+u, +v} = b
  %N.add_comm(v, p) : {Nat.add(_, 0n) == Nat.add(Nat.add(n, u), 1n) : Nat}
  %N.add_comm(u, n) : {Nat.add(Nat.add(v, p), 0n) == Nat.add(_, 1n) : Nat}
  Equal.sym(Nat, Nat.add(Nat.add(u, n), 1n), Nat.add(Nat.add(v, p), 0n), e)

def follows_seam(+a: T.Signed, +b: T.Signed, +c: Nat, step: {A.eq(E.delta(a, b), A.nat(1n)) == True{} : Bool}) ->
    R.Same(authored_high(a, c), authored_low(b, c)):
  positive_seam(a, b, c, D.lattice_delta(a, b, 1n, 0n, step))

def precedes_seam(+a: T.Signed, +b: T.Signed, +c: Nat, step: {A.eq(E.delta(a, b), A.negative(A.nat(1n))) == True{} : Bool}) ->
    R.Same(authored_high(b, c), authored_low(a, c)):
  positive_seam(b, a, c, reverse_step(a, b, D.lattice_delta(a, b, 0n, 1n, step)))

def parallel_numeric(+a: T.Signed, +b: T.Signed, +cp: Nat, +k: Nat,
    eq: {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}) ->
    R.Same(scaled(a, 1n+cp, k), scaled(b, 1n+cp, k)):
  +f = Nat.add(cp, 1n+cp)
  +x = scaled(a, 1n+cp, k)
  +y = scaled(b, 1n+cp, k)
  G.same_result(x, y, Equal.trans(Cmp, A.cmp(x, y), A.cmp(A.of_signed(a), A.of_signed(b)), EQ{},
    D.scaled_cmp(a, b, f, k), eq))

def twice_eq_cmp(-x: Cmp, e: {x == EQ{} : Cmp}) -> Pair({x == EQ{} : Cmp}, {x == EQ{} : Cmp}):
  %e : Pair({x == _ : Cmp}, {x == _ : Cmp})
  ({==}, {==})

def parallel_offsets(+a: T.Signed, +b: T.Signed, +cp: Nat,
    es: Pair({A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}, {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp})) ->
    Pair(R.Same(scaled(a, 1n+cp, 0n), scaled(b, 1n+cp, 0n)),
         R.Same(scaled(a, 1n+cp, Nat.add(1n+cp, 1n+cp)), scaled(b, 1n+cp, Nat.add(1n+cp, 1n+cp)))):
  (e0, e1) = es
  (parallel_numeric(a, b, cp, 0n, e0), parallel_numeric(a, b, cp, Nat.add(1n+cp, 1n+cp), e1))

def parallel_faces(+a: T.Signed, +b: T.Signed, +cp: Nat,
    eq: {A.cmp(A.of_signed(a), A.of_signed(b)) == EQ{} : Cmp}) ->
    Pair(R.Same(authored_low(a, Nat.add(cp, 1n)), authored_low(b, Nat.add(cp, 1n))),
         R.Same(authored_high(a, Nat.add(cp, 1n)), authored_high(b, Nat.add(cp, 1n)))):
  %N.add_comm(1n, cp) :
    Pair(R.Same(authored_low(a, _), authored_low(b, _)), R.Same(authored_high(a, _), authored_high(b, _)))
  +c: Nat = 1n+cp
  %Equal.sym(T.Rat, authored_low(a, c), scaled(a, c, 0n), low_exact(a, c)) :
    Pair(R.Same(_, authored_low(b, c)), R.Same(authored_high(a, c), authored_high(b, c)))
  %Equal.sym(T.Rat, authored_low(b, c), scaled(b, c, 0n), low_exact(b, c)) :
    Pair(R.Same(scaled(a, c, 0n), _), R.Same(authored_high(a, c), authored_high(b, c)))
  %Equal.sym(T.Rat, authored_high(a, c), scaled(a, c, Nat.add(c, c)), high_exact(a, c)) :
    Pair(R.Same(scaled(a, c, 0n), scaled(b, c, 0n)), R.Same(_, authored_high(b, c)))
  %Equal.sym(T.Rat, authored_high(b, c), scaled(b, c, Nat.add(c, c)), high_exact(b, c)) :
    Pair(R.Same(scaled(a, c, 0n), scaled(b, c, 0n)), R.Same(scaled(a, c, Nat.add(c, c)), _))
  parallel_offsets(a, b, cp, twice_eq_cmp(A.cmp(A.of_signed(a), A.of_signed(b)), eq))

