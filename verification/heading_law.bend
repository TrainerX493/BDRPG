import Base
import ./connections.bend as C
import ./heading_spec.bend as S

law heading_request_equivalence:
  for h: Nat
  for t: C.Int
  for limit: Nat
  for exits: List<&2, Nat>
  {C.request_heading(h, t, limit, exits) == S.heading_spec(h, t, limit, exits) : Maybe<&2, C.HeadingRequest>}
