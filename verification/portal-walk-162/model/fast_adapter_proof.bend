import Base
import ./fast_statements.bend as L
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S
import ./authored_word_refinement.bend as K
import ./statements.bend as O
import ./universal_proof.bend as U
import ./authored_equalities.bend as E
import ./authored_bridge_proof.bend as C

# U and C load the exact checked implementations on the same namespaces;
# all new transports are proved with the original snapshot still symbolic.
def fast_admission_to_original(+m: D.Snapshot,
    ready: {K.admitted_fast(m) == True{} : Bool}) ->
    {R.admitted(m) == True{} : Bool}:
  Equal.trans(Bool, R.admitted(m), K.admitted_fast(m), True{},
    E.original_authored_admission_matches_word_admission(m), ready)

def fast_handoff_apply(+m: D.Snapshot, facts: D.Given,
    ready: {K.admitted_fast(m) == True{} : Bool},
    physical: {R.stipulated(facts) == True{} : Bool}) ->
    {Some{S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))} ==
      K.expected_route_fast(m) : Maybe<&2, D.Trace>}:
  actual = {Some{S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))} : Maybe<&2, D.Trace>}
  Equal.trans(Maybe<&2, D.Trace>, actual, R.expected_route(m), K.expected_route_fast(m),
    O.ordinary_portal_walk_handoff(m, facts, fast_admission_to_original(m, ready), physical),
    E.original_entire_expected_route_matches_word_expected_route(m))

def fast_missing_apply(+m: D.Snapshot, facts: D.Given, id: D.TransitionId,
    ready: {K.admitted_fast(m) == True{} : Bool},
    physical: {R.stipulated(facts) == True{} : Bool},
    absent: R.PortalAbsent(m, id)) ->
    {S.run_one(m, R.start_state(m), D.Transition{id}) == R.expected_missing(m, id) : D.Step}:
  O.absent_full_width_portal(m, facts, id, fast_admission_to_original(m, ready), physical, absent)

def L.ordinary_portal_walk_handoff(m, facts):
  ready => physical => fast_handoff_apply(m, facts, ready, physical)

def L.absent_full_width_portal(m, facts, id):
  ready => physical => absent => fast_missing_apply(m, facts, id, ready, physical, absent)
