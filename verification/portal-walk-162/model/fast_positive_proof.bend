import Base
import ./fast_literal_statements.bend as L
import ./fast_statements.bend as F
import ./fast_adapter_proof.bend as U
import ./fast_witness_values.bend as V
import ./absent_high_word_proof.bend as M
import ./domain.bend as D
import ./reference.bend as R
import ./subject.bend as S
import ./witnesses.bend as W
import ./authored_word_refinement.bend as K

# The equality below is between actual subject runs at equal authored inputs.
# It does not build a trace or set any retained-state field.
def same_subject_inputs(+m: D.Snapshot, +start: D.State, +portal: D.Key, +walk: D.Key,
    start_eq: {R.start_state(m) == start : D.State},
    portal_eq: {R.portal_request(m) == portal : D.Key},
    walk_eq: {R.walk_request(m) == walk : D.Key}) ->
    {S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m)) ==
      S.run(m, start, portal, walk) : D.Trace}:
  +old_start = R.start_state(m)
  +old_portal = R.portal_request(m)
  +old_walk = R.walk_request(m)
  +with_start = S.run(m, start, old_portal, old_walk)
  +with_portal = S.run(m, start, portal, old_walk)
  +with_walk = S.run(m, start, portal, walk)
  Equal.trans(D.Trace, S.run(m, old_start, old_portal, old_walk), with_start, with_walk,
    Equal.cong(D.State, D.Trace, x => S.run(m, x, old_portal, old_walk),
      old_start, start, start_eq),
    Equal.trans(D.Trace, with_start, with_portal, with_walk,
      Equal.cong(D.Key, D.Trace, x => S.run(m, start, x, old_walk),
        old_portal, portal, portal_eq),
      Equal.cong(D.Key, D.Trace, x => S.run(m, start, portal, x),
        old_walk, walk, walk_eq)))

# Both endpoints here are Some: this projection cannot discharge a None result.
def same_some_trace(actual: D.Trace, +expected: D.Trace,
    same: {Some{actual} == Some{expected} : Maybe<&2, D.Trace>}) ->
    {actual == expected : D.Trace}:
  Equal.cong(Maybe<&2, D.Trace>, D.Trace, x => Maybe.default(&2, D.Trace, x, expected),
    Some{actual}, Some{expected}, same)

def exact_actual_from_fast(+m: D.Snapshot, facts: D.Given,
    +start: D.State, +portal: D.Key, +walk: D.Key, +expected: D.Trace,
    ready: {K.admitted_fast(m) == True{} : Bool},
    physical: {R.stipulated(facts) == True{} : Bool},
    start_eq: {R.start_state(m) == start : D.State},
    portal_eq: {R.portal_request(m) == portal : D.Key},
    walk_eq: {R.walk_request(m) == walk : D.Key},
    route_eq: {K.expected_route_fast(m) == Some{expected} : Maybe<&2, D.Trace>}) ->
    {S.run(m, start, portal, walk) == expected : D.Trace}:
  +actual_by_reference = S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m))
  +actual_at_inputs = S.run(m, start, portal, walk)
  some_equal = Equal.trans(Maybe<&2, D.Trace>, Some{actual_by_reference},
    K.expected_route_fast(m), Some{expected},
    F.ordinary_portal_walk_handoff(m, facts, ready, physical), route_eq)
  same_inputs = same_subject_inputs(m, start, portal, walk, start_eq, portal_eq, walk_eq)
  Equal.trans(D.Trace, actual_at_inputs, actual_by_reference, expected,
    Equal.sym(D.Trace, actual_by_reference, actual_at_inputs, same_inputs),
    same_some_trace(actual_by_reference, expected, some_equal))

def witness_actual_trace() ->
    {S.run(W.authored(), W.start_state(), W.portal_request(), W.walk_request()) ==
      W.expected_trace() : D.Trace}:
  exact_actual_from_fast(W.authored(), W.clear_premises(), W.start_state(),
    W.portal_request(), W.walk_request(), W.expected_trace(),
    V.literal_no_boundary_admitted_fast(), {==}, {==}, {==}, {==},
    V.literal_no_boundary_expected_fast())

def L.authored_handoff_witness():
  (V.literal_no_boundary_admitted_fast(),
    ({==}, ({==}, ({==}, ({==}, (V.literal_no_boundary_expected_fast(), witness_actual_trace()))))))

def L.shared_edge_admission_witness():
  V.literal_shared_edge_admission_fast()
