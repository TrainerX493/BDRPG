import Base
import ./coplanar_types.bend as T
import ./coplanar_exact.bend as A
import ./coplanar_rational_reference.bend as R

def ReflectBool(-reported: Bool, -meaning: Type) -> Type:
  Pair(({reported == True{} : Bool} -> meaning),
       (meaning -> {reported == True{} : Bool}))

def Comparison(-a: T.Rat, -b: T.Rat) -> Type:
  Pair(ReflectBool(A.eq(a, b), R.Same(a, b)),
       ReflectBool(A.le(a, b), R.AtMost(a, b)))

def Operation(-a: T.Rat, -b: T.Rat) -> Type:
  Pair(R.Addition(a, b, A.plus(a, b)),
    Pair(R.Subtraction(a, b, A.minus(a, b)),
         R.Multiplication(a, b, A.times(a, b))))

def Extrema(-a: T.Rat, -b: T.Rat) -> Type:
  Pair(R.Minimum(a, b, A.minimum(a, b)), R.Maximum(a, b, A.maximum(a, b)))

def ArithmeticAdequacy() -> Type:
  Pair((@n: Nat -> R.NaturalValue(n, A.nat(n))),
    Pair((@z: T.Signed -> R.SignedValue(z, A.of_signed(z))),
      Pair((@a: T.Rat -> R.OppositeOf(a, A.negative(a))),
        Pair((@a: T.Rat -> @b: T.Rat -> Comparison(a, b)),
          Pair((@a: T.Rat -> @b: T.Rat -> Operation(a, b)),
            Pair((@a: T.Rat -> @b: T.Rat -> Extrema(a, b)),
                 (@a: T.Point -> @b: T.Point -> ReflectBool(A.point_equal(a, b), R.SamePoint(a, b)))))))))
