import Base
import ./approved_contact/contact.bend as C
import ./model_tangency.bend as T

# A missing z intersection prevents a hit, whatever the other two axes report.
def contact_without_z(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>) ->
    {C.contact(a, b, None{}, 0n, 0n, 83n) == C.Clear{} : C.Answer}:
  match a b:
    case None{} None{}: {==}
    case None{} Some{_}: {==}
    case Some{_} None{}: {==}
    case Some{_} Some{_}: {==}

# The exact W500 body and wall, with x and y left open on the stationary segment.
def authored_w500_segment_clear(+x: Nat, +y: Nat) ->
    {C.segment(C.Body{749n, 1799n}, C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n},
      C.Point{x, y, 1000n}, C.Point{x, y, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}:
  %T.model_z_touches() :
    {C.contact(C.axis(x, x, 2000n, 2000n, 750n, 750n),
      C.axis(y, y, 0n, 3000n, 0n, 1800n), _, 0n, 0n, 83n) == C.Clear{} : C.Answer}
  contact_without_z(C.axis(x, x, 2000n, 2000n, 750n, 750n),
    C.axis(y, y, 0n, 3000n, 0n, 1800n))
