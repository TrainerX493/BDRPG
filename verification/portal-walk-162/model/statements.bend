import Base
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S

# Models only. Every comparison is structural over typed effects.
# The authored map conditions and physical premises are not outputs.
def HandoffDuty(-m: D.Snapshot, -facts: D.Given) -> Type:
  {R.admitted(m) == True{} : Bool} ->
  {R.stipulated(facts) == True{} : Bool} ->
  {Some{S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))} ==
    R.expected_route(m) : Maybe<&2, D.Trace>}

def MissingDuty(-m: D.Snapshot, -facts: D.Given, -id: D.TransitionId) -> Type:
  {R.admitted(m) == True{} : Bool} ->
  {R.stipulated(facts) == True{} : Bool} ->
  R.PortalAbsent(m, id) ->
  {S.run_one(m, R.start_state(m), D.Transition{id}) == R.expected_missing(m, id) : D.Step}

law ordinary_portal_walk_handoff:
  for m: D.Snapshot
  for facts: D.Given
  HandoffDuty(m, facts)

law absent_full_width_portal:
  for m: D.Snapshot
  for facts: D.Given
  for id: D.TransitionId
  MissingDuty(m, facts, id)

