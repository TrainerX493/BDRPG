import Base
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S
import ./authored_word_refinement.bend as K

# Prospective fast-facing model only. The stipulated physical premises,
# subject behavior, and original full-width absence predicate stay intact.
def FastHandoffDuty(-m: D.Snapshot, -facts: D.Given) -> Type:
  {K.admitted_fast(m) == True{} : Bool} ->
  {R.stipulated(facts) == True{} : Bool} ->
  {Some{S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))} ==
    K.expected_route_fast(m) : Maybe<&2, D.Trace>}

def FastMissingDuty(-m: D.Snapshot, -facts: D.Given, -id: D.TransitionId) -> Type:
  {K.admitted_fast(m) == True{} : Bool} ->
  {R.stipulated(facts) == True{} : Bool} ->
  R.PortalAbsent(m, id) ->
  {S.run_one(m, R.start_state(m), D.Transition{id}) == R.expected_missing(m, id) : D.Step}

law ordinary_portal_walk_handoff:
  for m: D.Snapshot
  for facts: D.Given
  FastHandoffDuty(m, facts)

law absent_full_width_portal:
  for m: D.Snapshot
  for facts: D.Given
  for id: D.TransitionId
  FastMissingDuty(m, facts, id)
