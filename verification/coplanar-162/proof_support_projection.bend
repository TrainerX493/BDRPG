import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_projection_reference.bend as P
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_support_law.bend as F
import ./proof_support_nat.bend as N
import ./proof_support_ring.bend as M
import ./proof_support_order_nat.bend as O
import ./proof_support_int_project.bend as Z
import ./proof_support_ops.bend as G

def low(z: T.Signed, c: Nat) -> T.Rat:
  A.times(A.of_signed(z), A.nat(c))

def high(z: T.Signed, +c: Nat) -> T.Rat:
  A.plus(low(z, c), A.nat(c))

def lower_bound(+z: T.Signed, +c: Nat) ->
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), 0n), low(z, Nat.double(c))):
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), 0n), low(z, _))
  Z.scaled_value(z, Nat.add(c, c))

def upper_bound(+z: T.Signed, +c: Nat) ->
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), Nat.add(c, c)), high(z, Nat.double(c))):
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), Nat.add(c, c)), high(z, _))
  Z.shifted_value(z, Nat.add(c, c), Nat.add(c, c))

def square_projection(+f: T.FloorRow, +c: Nat) -> F.SquareExtentDuty(f, c, S.rectangle(c, f)):
  T.FloorRow{_, +x, +z, _} = f
  (lower_bound(x, c), (upper_bound(x, c), (lower_bound(z, c), upper_bound(z, c))))

def repeated_product(+a: Nat, +b: Nat) -> {Nat.mul(a, Nat.add(b, b)) == Nat.mul(Nat.add(a, a), b) : Nat}:
  Equal.trans(Nat, Nat.mul(a, Nat.add(b, b)), Nat.add(Nat.mul(a, b), Nat.mul(a, b)), Nat.mul(Nat.add(a, a), b),
    M.mul_distrib_right(a, b, b),
    Equal.sym(Nat, Nat.mul(Nat.add(a, a), b), Nat.add(Nat.mul(a, b), Nat.mul(a, b)), M.mul_distrib_left(a, a, b)))

def direct_credit(+p: Nat, +c: Nat) ->
    {Nat.add(Nat.mul(c, Nat.add(Nat.add(p, p), 1n)), 0n) == Nat.add(Nat.mul(Nat.add(c, c), p), c) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.mul(c, Nat.add(Nat.add(p, p), 1n)), 0n), Nat.mul(c, Nat.add(Nat.add(p, p), 1n)),
      N.add_zero(Nat.mul(c, Nat.add(Nat.add(p, p), 1n)))) : {_ == Nat.add(Nat.mul(Nat.add(c, c), p), c) : Nat}
  %Equal.sym(Nat, Nat.mul(c, Nat.add(Nat.add(p, p), 1n)), Nat.add(Nat.mul(c, Nat.add(p, p)), Nat.mul(c, 1n)),
      M.mul_distrib_right(c, Nat.add(p, p), 1n)) : {_ == Nat.add(Nat.mul(Nat.add(c, c), p), c) : Nat}
  %Equal.sym(Nat, Nat.mul(c, 1n), c, Z.mul_one(c)) : {Nat.add(Nat.mul(c, Nat.add(p, p)), _) == Nat.add(Nat.mul(Nat.add(c, c), p), c) : Nat}
  Equal.cong(Nat, Nat, x => Nat.add(x, c), Nat.mul(c, Nat.add(p, p)), Nat.mul(Nat.add(c, c), p), repeated_product(c, p))

def direct_debit(+n: Nat, +c: Nat) ->
    {Nat.mul(c, Nat.add(Nat.add(n, n), 0n)) == Nat.mul(Nat.add(c, c), n) : Nat}:
  %Equal.sym(Nat, Nat.add(Nat.add(n, n), 0n), Nat.add(n, n), N.add_zero(Nat.add(n, n))) :
    {Nat.mul(c, _) == Nat.mul(Nat.add(c, c), n) : Nat}
  repeated_product(c, n)

def stepped(+z: T.Signed) -> T.Signed:
  Z.plus_signed(Z.plus_signed(z, z), T.Signed{1n, 0n})

def stepped_projection(z: T.Signed, +c: Nat) ->
    {P.scaled_offset(stepped(z), c, 0n) == P.scaled_offset(z, Nat.add(c, c), c) : T.Signed}:
  T.Signed{p, n} = z
  Z.signed_cong(Nat.add(Nat.mul(c, Nat.add(Nat.add(p, p), 1n)), 0n), Nat.mul(c, Nat.add(Nat.add(n, n), 0n)),
    Nat.add(Nat.mul(Nat.add(c, c), p), c), Nat.mul(Nat.add(c, c), n), direct_credit(p, c), direct_debit(n, c))

def expand_direct(+z: T.Signed, +c: Nat) ->
    {I.middle(z, c) == A.of_signed(P.scaled_offset(z, Nat.add(c, c), c)) : T.Rat}:
  %Equal.sym(T.Rat, A.plus(A.of_signed(z), A.of_signed(z)), A.of_signed(Z.plus_signed(z, z)), Z.plus_of_ints(z, z)) :
    {A.times(A.plus(_, A.nat(1n)), A.nat(c)) == A.of_signed(P.scaled_offset(z, Nat.add(c, c), c)) : T.Rat}
  %Equal.sym(T.Rat, A.plus(A.of_signed(Z.plus_signed(z, z)), A.nat(1n)), A.of_signed(stepped(z)),
      Z.plus_of_ints(Z.plus_signed(z, z), T.Signed{1n, 0n})) :
    {A.times(_, A.nat(c)) == A.of_signed(P.scaled_offset(z, Nat.add(c, c), c)) : T.Rat}
  %stepped_projection(z, c) :
    {A.times(A.of_signed(stepped(z)), A.nat(c)) == A.of_signed(_) : T.Rat}
  Z.scale_of_int(stepped(z), c)

def direct_axis(+z: T.Signed, +c: Nat) ->
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), c), I.middle(z, c)):
  Z.is_signed(P.scaled_offset(z, Nat.add(c, c), c), I.middle(z, c), expand_direct(z, c))

def interval_point(+f: T.FloorRow, +cp: Nat, +ep: Nat) -> P.Centre(f, 1n+cp, 1n+ep, I.direct_center(cp, ep, f)):
  T.FloorRow{_, x, z, e} = f
  %N.add_comm(1n, cp) :
    P.Centre(f, 1n+cp, 1n+ep, T.Point{I.middle(x, _), low(e, Nat.add(ep, 1n)), I.middle(z, _)})
  %N.add_comm(1n, ep) :
    P.Centre(f, 1n+cp, 1n+ep, T.Point{I.middle(x, 1n+cp), low(e, _), I.middle(z, 1n+cp)})
  (direct_axis(x, 1n+cp), (Z.scaled_value(e, 1n+ep), direct_axis(z, 1n+cp)))

def half() -> T.Rat:
  T.Frac{1n, 0n, 1n}

def halve_numerators(z: T.Signed) -> T.Rat:
  T.Signed{p, n} = z
  T.Frac{p, n, 1n}

def half_credit(+p: Nat, n: Nat) -> {Nat.add(Nat.mul(p, 1n), Nat.mul(n, 0n)) == p : Nat}:
  %Equal.sym(Nat, Nat.mul(n, 0n), 0n, N.mul_zero(n)) : {Nat.add(Nat.mul(p, 1n), _) == p : Nat}
  Equal.trans(Nat, Nat.add(Nat.mul(p, 1n), 0n), Nat.mul(p, 1n), p, N.add_zero(Nat.mul(p, 1n)), Z.mul_one(p))

def half_debit(p: Nat, n: Nat) -> {Nat.add(Nat.mul(p, 0n), Nat.mul(n, 1n)) == n : Nat}:
  %Equal.sym(Nat, Nat.mul(p, 0n), 0n, N.mul_zero(p)) : {Nat.add(_, Nat.mul(n, 1n)) == n : Nat}
  Z.mul_one(n)

def halve_exact(z: T.Signed) -> {A.times(A.of_signed(z), half()) == halve_numerators(z) : T.Rat}:
  T.Signed{+p, +n} = z
  Z.frac_cong(Nat.add(Nat.mul(p, 1n), Nat.mul(n, 0n)), Nat.add(Nat.mul(p, 0n), Nat.mul(n, 1n)),
    p, n, 1n, half_credit(p, n), half_debit(p, n))

def twice(a: T.Signed) -> T.Signed:
  T.Signed{p, n} = a
  T.Signed{Nat.mul(2n, p), Nat.mul(2n, n)}

def halve_twice(a: T.Signed) -> R.SignedValue(a, halve_numerators(twice(a))):
  T.Signed{p, n} = a
  G.balance_self(R.SpecNum{Nat.mul(2n, p), Nat.mul(2n, n)})

def times_two(+n: Nat) -> {Nat.mul(2n, n) == Nat.add(n, n) : Nat}:
  Equal.cong(Nat, Nat, x => Nat.add(n, x), Nat.add(n, 0n), n, N.add_zero(n))

def double_credit(+p: Nat, +c: Nat) ->
    {Nat.add(Nat.add(p, 0n), Nat.add(p, Nat.add(c, c))) == Nat.mul(2n, Nat.add(p, c)) : Nat}:
  %Equal.sym(Nat, Nat.mul(2n, Nat.add(p, c)), Nat.add(Nat.add(p, c), Nat.add(p, c)), times_two(Nat.add(p, c))) :
    {Nat.add(Nat.add(p, 0n), Nat.add(p, Nat.add(c, c))) == _ : Nat}
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) :
    {Nat.add(_, Nat.add(p, Nat.add(c, c))) == Nat.add(Nat.add(p, c), Nat.add(p, c)) : Nat}
  %N.add_assoc(p, p, Nat.add(c, c)) : {_ == Nat.add(Nat.add(p, c), Nat.add(p, c)) : Nat}
  O.move_left(p, p, c, c)

def double_amount(z: T.Signed, +c: Nat) ->
    {Z.plus_signed(P.scaled_offset(z, Nat.add(c, c), 0n), P.scaled_offset(z, Nat.add(c, c), Nat.add(c, c))) ==
     twice(P.scaled_offset(z, Nat.add(c, c), c)) : T.Signed}:
  T.Signed{p, n} = z
  +pp = Nat.mul(Nat.add(c, c), p)
  +nn = Nat.mul(Nat.add(c, c), n)
  Z.signed_cong(Nat.add(Nat.add(pp, 0n), Nat.add(pp, Nat.add(c, c))), Nat.add(nn, nn),
    Nat.mul(2n, Nat.add(pp, c)), Nat.mul(2n, nn),
    double_credit(pp, c), Equal.sym(Nat, Nat.mul(2n, nn), Nat.add(nn, nn), times_two(nn)))

def average(+z: T.Signed, +span: Nat) -> T.Rat:
  A.times(A.plus(low(z, span), high(z, span)), half())

def mean_of_edges(+z: T.Signed, +c: Nat) -> R.SignedValue(P.scaled_offset(z, Nat.add(c, c), c), average(z, Nat.add(c, c))):
  +span = Nat.add(c, c)
  +l = P.scaled_offset(z, span, 0n)
  +r = P.scaled_offset(z, span, span)
  +mid = P.scaled_offset(z, span, c)
  %Equal.sym(T.Rat, low(z, span), A.of_signed(l), Z.scale_of_int(z, span)) :
    R.SignedValue(mid, A.times(A.plus(_, high(z, span)), half()))
  %Equal.sym(T.Rat, high(z, span), A.of_signed(r), Z.shifted_scale(z, span, span)) :
    R.SignedValue(mid, A.times(A.plus(A.of_signed(l), _), half()))
  %Equal.sym(T.Rat, A.plus(A.of_signed(l), A.of_signed(r)), A.of_signed(Z.plus_signed(l, r)), Z.plus_of_ints(l, r)) :
    R.SignedValue(mid, A.times(_, half()))
  %Equal.sym(T.Signed, Z.plus_signed(l, r), twice(mid), double_amount(z, c)) :
    R.SignedValue(mid, A.times(A.of_signed(_), half()))
  %Equal.sym(T.Rat, A.times(A.of_signed(twice(mid)), half()), halve_numerators(twice(mid)), halve_exact(twice(mid))) :
    R.SignedValue(mid, _)
  halve_twice(mid)

def semantic_axis(+z: T.Signed, +c: Nat) ->
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), c), average(z, Nat.double(c))):
  %Equal.sym(Nat, Nat.double(c), Nat.add(c, c), Z.doubled_matches(c)) :
    R.SignedValue(P.scaled_offset(z, Nat.add(c, c), c), average(z, _))
  mean_of_edges(z, c)

def semantic_point(+f: T.FloorRow, +c: Nat, q: Nat) -> P.Centre(f, c, q, S.centre(c, q, f)):
  T.FloorRow{_, x, z, e} = f
  (semantic_axis(x, c), (Z.scaled_value(e, q), semantic_axis(z, c)))

def exact_floor_projection(+f: T.FloorRow, +cp: Nat, +ep: Nat) ->
    F.FloorProjectionDuty(f, 1n+cp, 1n+ep, S.centre(Nat.add(cp, 1n), Nat.add(ep, 1n), f), I.direct_center(cp, ep, f)):
  %N.add_comm(1n, cp) : F.FloorProjectionDuty(f, 1n+cp, 1n+ep, S.centre(_, Nat.add(ep, 1n), f), I.direct_center(cp, ep, f))
  %N.add_comm(1n, ep) : F.FloorProjectionDuty(f, 1n+cp, 1n+ep, S.centre(1n+cp, _, f), I.direct_center(cp, ep, f))
  (semantic_point(f, 1n+cp, 1n+ep), (interval_point(f, cp, ep), square_projection(f, 1n+cp)))

def authored_projection(p: T.RectPair) -> F.ProjectionDuty(p):
  T.RectPair{_, a, b, +cp, +ep, _} = p
  (exact_floor_projection(a, cp, ep), exact_floor_projection(b, cp, ep))

def admitted_projection(+p: T.RectPair, _valid: {S.valid_pair(p) == True{} : Bool}) -> F.ProjectionDuty(p):
  authored_projection(p)
