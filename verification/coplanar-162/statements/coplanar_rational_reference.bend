import Base
import ./coplanar_types.bend as T

# These are specification expressions over unbounded Base Nat, not operations
# of the implementation module. A signed numerator denotes plus minus minus.
type SpecNumerator is Data:
  SpecNum{credit: Nat, debit: Nat}

type SpecCrossSums is Data:
  CrossSums{left: Nat, right: Nat}

def numerator(r: T.Rat) -> SpecNumerator:
  T.Frac{p, n, _} = r
  SpecNum{p, n}

def denominator(r: T.Rat) -> Nat:
  T.Frac{_, _, d} = r
  1n+d

def scale(n: SpecNumerator, +factor: Nat) -> SpecNumerator:
  SpecNum{p, q} = n
  SpecNum{Nat.mul(factor, p), Nat.mul(factor, q)}

def opposite(n: SpecNumerator) -> SpecNumerator:
  SpecNum{p, q} = n
  SpecNum{q, p}

def sum(a: SpecNumerator, b: SpecNumerator) -> SpecNumerator:
  SpecNum{ap, an} = a
  SpecNum{bp, bn} = b
  SpecNum{Nat.add(ap, bp), Nat.add(an, bn)}

def product(a: SpecNumerator, b: SpecNumerator) -> SpecNumerator:
  SpecNum{+ap, +an} = a
  SpecNum{+bp, +bn} = b
  SpecNum{Nat.add(Nat.mul(ap, bp), Nat.mul(an, bn)),
          Nat.add(Nat.mul(ap, bn), Nat.mul(an, bp))}

def cross_sums(a: SpecNumerator, b: SpecNumerator) -> SpecCrossSums:
  SpecNum{ap, an} = a
  SpecNum{bp, bn} = b
  CrossSums{Nat.add(ap, bn), Nat.add(an, bp)}

def balanced(c: SpecCrossSums) -> Type:
  CrossSums{left, right} = c
  {left == right : Nat}

def nonnegative_gap(c: SpecCrossSums) -> Type:
  CrossSums{left, right} = c
  Exists(Nat, gap => {Nat.add(left, gap) == right : Nat})

def cleared_pair(+a: T.Rat, +b: T.Rat) -> SpecCrossSums:
  cross_sums(scale(numerator(a), denominator(b)), scale(numerator(b), denominator(a)))

def Same(a: T.Rat, b: T.Rat) -> Type:
  balanced(cleared_pair(a, b))

def AtMost(a: T.Rat, b: T.Rat) -> Type:
  nonnegative_gap(cleared_pair(a, b))

def SamePoint(a: T.Point, b: T.Point) -> Type:
  T.Point{ax, ay, az} = a
  T.Point{bx, by, bz} = b
  Pair(Same(ax, bx), Pair(Same(ay, by), Same(az, bz)))

def SignedValue(z: T.Signed, +r: T.Rat) -> Type:
  T.Signed{p, n} = z
  balanced(cross_sums(scale(SpecNum{p, n}, denominator(r)), numerator(r)))

def NaturalValue(n: Nat, r: T.Rat) -> Type:
  SignedValue(T.Signed{n, 0n}, r)

def OppositeOf(+a: T.Rat, +out: T.Rat) -> Type:
  balanced(cross_sums(scale(opposite(numerator(a)), denominator(out)),
                      scale(numerator(out), denominator(a))))

# Clear da * db * dout before equating a + b or a - b with out.
def Addition(+a: T.Rat, +b: T.Rat, +out: T.Rat) -> Type:
  +da = denominator(a)
  +db = denominator(b)
  +dc = denominator(out)
  balanced(cross_sums(sum(scale(numerator(a), Nat.mul(db, dc)),
                          scale(numerator(b), Nat.mul(da, dc))),
                      scale(numerator(out), Nat.mul(da, db))))

def Subtraction(+a: T.Rat, +b: T.Rat, +out: T.Rat) -> Type:
  +da = denominator(a)
  +db = denominator(b)
  +dc = denominator(out)
  balanced(cross_sums(sum(scale(numerator(a), Nat.mul(db, dc)),
                          scale(opposite(numerator(b)), Nat.mul(da, dc))),
                      scale(numerator(out), Nat.mul(da, db))))

def Multiplication(+a: T.Rat, +b: T.Rat, +out: T.Rat) -> Type:
  balanced(cross_sums(scale(product(numerator(a), numerator(b)), denominator(out)),
                      scale(numerator(out), Nat.mul(denominator(a), denominator(b)))))

def Minimum(+a: T.Rat, +b: T.Rat, +out: T.Rat) -> Type:
  Pair(AtMost(out, a), Pair(AtMost(out, b), Or(Same(out, a), Same(out, b))))

def Maximum(+a: T.Rat, +b: T.Rat, +out: T.Rat) -> Type:
  Pair(AtMost(a, out), Pair(AtMost(b, out), Or(Same(out, a), Same(out, b))))
