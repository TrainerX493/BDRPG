import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_support_law.bend as F
import ./statements/coplanar_rational_adequacy.bend as A
import ./proof_support_universal.bend as U
import ./proof_support_identity.bend as I
import ./proof_support_adequacy.bend as Q
import ./proof_support_projection.bend as P

# A progress receipt for the exact, unchanged non-witness constituents.
# This is deliberately not a replacement for F.Support162S().
def CheckedUniversalConstituents() -> Type:
  Pair((@q: T.Query -> F.SupportDuty(q, S.classify(q))),
    Pair(F.AddressEquality(),
      Pair(A.ArithmeticAdequacy(), (@p: T.RectPair -> F.AdmittedProjection(p)))))

def checked_universal_constituents() -> CheckedUniversalConstituents():
  (q => U.support(q), (I.address_equality(), (Q.arithmetic_adequacy(), p => P.admitted_projection(p))))
