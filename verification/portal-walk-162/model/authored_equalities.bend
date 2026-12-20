import Base
import ./domain.bend as D
import ./reference.bend as R
import ./authored_word_refinement.bend as K

# Open auxiliary declarations. Neither observation assumes admission.
law original_authored_admission_matches_word_admission:
  for m: D.Snapshot
  {R.admitted(m) == K.admitted_fast(m) : Bool}

law original_entire_expected_route_matches_word_expected_route:
  for m: D.Snapshot
  {R.expected_route(m) == K.expected_route_fast(m) : Maybe<&2, D.Trace>}
