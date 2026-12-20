import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ./common.bend as O
import ./admission.bend as D
import ./declaration.bend as Exact
import ./proof-cursor-map.bend as G
import ./proof-roster-reachable.bend as U
import ./proof-trace-rows.bend as R
import ./proof-trace-induction.bend as T
import ./proof-shared-episode.bend as P

# This intermediate root quantifies over already paired prefix states. The
# final root below separately proves its premises from the exact fresh seed.
law admitted_ordered_prefix_has_both_actual_observations:
  for inputs:List<&2,K.Input>
  for active:Nat
  for clock:Nat
  for rows:List<&2,G.PairedMap>
  for seeds:List<&2,K.SeedMap>
  for sets:List<&2,O.AllowedMap>
  for roster_ok:T.SeedValid(seeds)
  for sets_ok:T.SetsValid(seeds,sets)
  for fixed:T.StableCatalogue(rows,seeds,sets)
  for active_known:T.SeedKnown(seeds,active)
  for actions:T.AllowedActions(inputs,seeds,active)
  for values:T.AllowedValues(inputs,sets)
  for reachable:U.AllFacts(rows,clock)
  R.TracePair(active,clock,rows,inputs)

def admitted_ordered_prefix_has_both_actual_observations(inputs,active,clock,rows,seeds,sets,roster_ok,sets_ok,fixed,
    active_known,actions,values,reachable):
  T.admitted_prefix(inputs,active,clock,rows,seeds,sets,roster_ok,sets_ok,fixed,(active_known,actions),values,reachable)

# The result type is the literal owner-approved frozen D2 declaration.
# Its sole premise is admission from the inputs, not an output relation.
law shared_typed_height_history_exact_D2:
  for initial:K.Seed
  for sets:List<&2,O.AllowedMap>
  for inputs:List<&2,K.Input>
  for independent_admission:{D.admitted(initial,sets,inputs)==True{}:Bool}
  Exact.SharedTypedHeightHistory(initial,sets,inputs,independent_admission)

def shared_typed_height_history_exact_D2(initial,sets,inputs,independent_admission):
  P.prove(initial,sets,inputs,independent_admission)
