import Base
import ./statements/coplanar_canonical_law.bend as C
import ./proof_canonical_universal.bend as Q
import ./proof_canonical_straight.bend as S
import ./proof_canonical_witnesses_exact.bend as W

# This inhabits the unchanged statement the owner approved; formal validity
# additionally requires the pinned independent BendTT verdict.
def canonical_162c() -> C.Canonical162C():
  (q => Q.universal_query(q), (p => S.both_directions(p), (W.witness_duty(), W.address_duty())))
