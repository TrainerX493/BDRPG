import Base
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S
import ./witnesses.bend as W
import ./authored_word_refinement.bend as K

# Literal evidence duties, not proof terms or a replacement for the laws.
law authored_handoff_witness:
  Pair(
    {K.admitted_fast(W.authored()) == True{} : Bool},
    Pair(
      {R.stipulated(W.clear_premises()) == True{} : Bool},
      Pair(
        {R.start_state(W.authored()) == W.start_state() : D.State},
        Pair(
          {R.portal_request(W.authored()) == W.portal_request() : D.Key},
          Pair(
            {R.walk_request(W.authored()) == W.walk_request() : D.Key},
            Pair(
              {K.expected_route_fast(W.authored()) == Some{W.expected_trace()} : Maybe<&2, D.Trace>},
              {S.run(W.authored(), W.start_state(), W.portal_request(), W.walk_request()) ==
                W.expected_trace() : D.Trace}))))))

law absent_high_word_witness:
  Pair(
    R.PortalAbsent(W.authored(), W.absent_alias()),
    Pair(
      {R.expected_missing(W.authored(), W.absent_alias()) == W.expected_missing() : D.Step},
      {S.run_one(W.authored(), W.start_state(), W.missing_request()) == W.expected_missing() : D.Step}))

# Keep authored Opening in the same ordinary model class as no boundary.
# Wall and Door fail the independent domain check, not a runtime claim.
law shared_edge_admission_witness:
  Pair(
    {K.admitted_fast(W.authored_with_edge(D.Opening{})) == True{} : Bool},
    Pair(
      {K.admitted_fast(W.authored_with_edge(D.Wall{})) == False{} : Bool},
      {K.admitted_fast(W.authored_with_edge(D.Door{})) == False{} : Bool}))
