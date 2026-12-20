import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_rational_adequacy.bend as Q
import ./proof_support_nat.bend as N

# These first lemmas inhabit the actual approved embedding/negation duties.
def signed_embedding(z: T.Signed) -> R.SignedValue(z, A.of_signed(z)):
  T.Signed{+p, +n} = z
  %Equal.sym(Nat, Nat.add(p, 0n), p, N.add_zero(p)) : {Nat.add(_, n) == Nat.add(Nat.add(n, 0n), p) : Nat}
  %Equal.sym(Nat, Nat.add(n, 0n), n, N.add_zero(n)) : {Nat.add(p, n) == Nat.add(_, p) : Nat}
  N.add_comm(p, n)

def natural_embedding(n: Nat) -> R.NaturalValue(n, A.nat(n)):
  signed_embedding(T.Signed{n, 0n})

def exact_negation(x: T.Rat) -> R.OppositeOf(x, A.negative(x)):
  T.Frac{p, n, +d} = x
  N.add_comm(Nat.mul(1n+d, n), Nat.mul(1n+d, p))

def same_refl(x: T.Rat) -> R.Same(x, x):
  T.Frac{p, n, +d} = x
  N.add_comm(Nat.mul(1n+d, p), Nat.mul(1n+d, n))

# The reference clears denominators with factor-first multiplication; the
# implementation uses numerator-first multiplication and add(d,1) for d+1.
def scale_ref(+v: Nat, +d: Nat) ->
    {Nat.mul(1n+d, v) == Nat.mul(v, Nat.add(d, 1n)) : Nat}:
  Equal.trans(Nat, Nat.mul(1n+d, v), Nat.mul(v, 1n+d), Nat.mul(v, Nat.add(d, 1n)),
    N.mul_comm(1n+d, v),
    Equal.cong(Nat, Nat, x => Nat.mul(v, x), 1n+d, Nat.add(d, 1n), N.add_comm(1n, d)))

def cmp_four(a: Nat, b: Nat, c: Nat, d: Nat) -> Cmp:
  Nat.cmp(Nat.add(a, b), Nat.add(c, d))

def cmp_cross(c: R.SpecCrossSums) -> Cmp:
  R.CrossSums{l, r} = c
  Nat.cmp(l, r)

def cmp_agrees(a: T.Rat, b: T.Rat) -> {A.cmp(a, b) == cmp_cross(R.cleared_pair(a, b)) : Cmp}:
  T.Frac{+p, +n, +d} = a
  T.Frac{+u, +v, +e} = b
  -ip = Nat.mul(p, Nat.add(e, 1n))
  -in = Nat.mul(n, Nat.add(e, 1n))
  -iu = Nat.mul(u, Nat.add(d, 1n))
  -iv = Nat.mul(v, Nat.add(d, 1n))
  -rp = Nat.mul(1n+e, p)
  -rn = Nat.mul(1n+e, n)
  -ru = Nat.mul(1n+d, u)
  -rv = Nat.mul(1n+d, v)
  %scale_ref(p, e) : {cmp_four(_, iv, in, iu) == cmp_four(rp, rv, rn, ru) : Cmp}
  %scale_ref(v, d) : {cmp_four(rp, _, in, iu) == cmp_four(rp, rv, rn, ru) : Cmp}
  %scale_ref(n, e) : {cmp_four(rp, rv, _, iu) == cmp_four(rp, rv, rn, ru) : Cmp}
  %scale_ref(u, d) : {cmp_four(rp, rv, rn, _) == cmp_four(rp, rv, rn, ru) : Cmp}
  {==}

def cross_eq_sound(c: R.SpecCrossSums, yes: {Cmp.is_eq(cmp_cross(c)) == True{} : Bool}) -> R.balanced(c):
  R.CrossSums{l, r} = c
  N.eq_sound(l, r, yes)

def cross_eq_complete(c: R.SpecCrossSums, proof: R.balanced(c)) -> {Cmp.is_eq(cmp_cross(c)) == True{} : Bool}:
  R.CrossSums{l, r} = c
  N.eq_complete(l, r, proof)

def cross_le_sound(c: R.SpecCrossSums, yes: {Cmp.is_le(cmp_cross(c)) == True{} : Bool}) -> R.nonnegative_gap(c):
  R.CrossSums{l, r} = c
  N.le_sound(l, r, yes)

def cross_le_complete(c: R.SpecCrossSums, proof: R.nonnegative_gap(c)) -> {Cmp.is_le(cmp_cross(c)) == True{} : Bool}:
  R.CrossSums{l, r} = c
  N.le_complete(l, r, proof)

def reflect_forward(-actual: Bool, -other: Bool, bridge: {actual == other : Bool},
    yes: {actual == True{} : Bool}) -> {other == True{} : Bool}:
  Equal.trans(Bool, other, actual, True{}, Equal.sym(Bool, actual, other, bridge), yes)

def eq_bridge(+a: T.Rat, +b: T.Rat) -> {A.eq(a, b) == Cmp.is_eq(cmp_cross(R.cleared_pair(a, b))) : Bool}:
  Equal.cong(Cmp, Bool, c => Cmp.is_eq(c), A.cmp(a, b), cmp_cross(R.cleared_pair(a, b)), cmp_agrees(a, b))

def le_bridge(+a: T.Rat, +b: T.Rat) -> {A.le(a, b) == Cmp.is_le(cmp_cross(R.cleared_pair(a, b))) : Bool}:
  Equal.cong(Cmp, Bool, c => Cmp.is_le(c), A.cmp(a, b), cmp_cross(R.cleared_pair(a, b)), cmp_agrees(a, b))

def eq_sound(+a: T.Rat, +b: T.Rat, yes: {A.eq(a, b) == True{} : Bool}) -> R.Same(a, b):
  cross_eq_sound(R.cleared_pair(a, b),
    reflect_forward(A.eq(a, b), Cmp.is_eq(cmp_cross(R.cleared_pair(a, b))), eq_bridge(a, b), yes))

def eq_complete(+a: T.Rat, +b: T.Rat, same: R.Same(a, b)) -> {A.eq(a, b) == True{} : Bool}:
  Equal.trans(Bool, A.eq(a, b), Cmp.is_eq(cmp_cross(R.cleared_pair(a, b))), True{},
    eq_bridge(a, b), cross_eq_complete(R.cleared_pair(a, b), same))

def le_sound(+a: T.Rat, +b: T.Rat, yes: {A.le(a, b) == True{} : Bool}) -> R.AtMost(a, b):
  cross_le_sound(R.cleared_pair(a, b),
    reflect_forward(A.le(a, b), Cmp.is_le(cmp_cross(R.cleared_pair(a, b))), le_bridge(a, b), yes))

def le_complete(+a: T.Rat, +b: T.Rat, order: R.AtMost(a, b)) -> {A.le(a, b) == True{} : Bool}:
  Equal.trans(Bool, A.le(a, b), Cmp.is_le(cmp_cross(R.cleared_pair(a, b))), True{},
    le_bridge(a, b), cross_le_complete(R.cleared_pair(a, b), order))

def comparison(+a: T.Rat, +b: T.Rat) -> Q.Comparison(a, b):
  ((yes => eq_sound(a, b, yes), same => eq_complete(a, b, same)),
   (yes => le_sound(a, b, yes), order => le_complete(a, b, order)))
