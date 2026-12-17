import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/reference_boundary.bend as R
import ./proof_seed.bend as S
import ./proof_views.bend as V
import ./proof_shape.bend as H
import ./proof_step.bend as W
import ./proof_rows.bend as P

def tape_inputs(inputs: List<&2, K.Input>) -> List<&2, T.Input>:
  K.map_data(K.Input, T.Input, B.input, inputs)

def ref_inputs(inputs: List<&2, K.Input>) -> List<&2, Q.EpisodeInput>:
  K.map_data(K.Input, Q.EpisodeInput, R.input, inputs)

def actual_rows(a: Nat, n: Nat, rows: List<&2, V.LogicalMap>, inputs: List<&2, K.Input>) ->
    Maybe<&2, List<&2, K.Row>>:
  P.normalize_tape(A.read_steps(tape_inputs(inputs), V.tape_world(a, n, rows)))

def expected_rows(a: Nat, j: Nat, n: Nat, rows: List<&2, V.LogicalMap>, inputs: List<&2, K.Input>) ->
    Maybe<&2, List<&2, K.Row>>:
  P.normalize_ref(Q.reference_prefixes(ref_inputs(inputs), Some{V.ref_world(a, j, n, rows)}))

def Witness(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -inputs: List<&2, K.Input>) -> Type:
  &trace: List<&2, K.Row> ->
    {actual_rows(a, n, rows, inputs) == Some{trace} : Maybe<&2, List<&2, K.Row>>} &
    {expected_rows(a, j, n, rows, inputs) == Some{trace} : Maybe<&2, List<&2, K.Row>>}

def tape_prepend(i: T.Input, state: T.Session, rest: List<&2, T.Input>, +step: T.Step) ->
    Maybe<&2, List<&2, K.Row>>:
  P.normalize_tape(A.prepend(A.read_row(i, state, step), A.read_steps(rest, A.next_state(step))))

def ref_prepend(i: Q.EpisodeInput, state: Q.EpisodeState, rest: List<&2, Q.EpisodeInput>,
    +step: Maybe<&2, Q.EpisodeAdvance>) -> Maybe<&2, List<&2, K.Row>>:
  P.normalize_ref(Q.push_observation(Q.ordered_record(step, state, i), Q.reference_prefixes(rest, Q.after_state(step))))

def tape_follow(-a: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -i: K.Input, -tail: List<&2, K.Input>,
    +next: W.AfterStep, exact: {T.step(V.tape_world(a, n, rows), B.input(i)) == W.tape_step(next) : T.Step}) ->
    {actual_rows(a, n, rows, i <> tail) ==
      P.normalize_tape(A.prepend(A.read_row(B.input(i), V.tape_world(a, n, rows), W.tape_step(next)),
        A.read_steps(tape_inputs(tail), V.tape_world(W.active(next), W.serial(next), W.history(next))))) : Maybe<&2, List<&2, K.Row>>}:
  match next:
    case W.Advanced{_, _, _, _, _, _}:
      Equal.cong(T.Step, Maybe<&2, List<&2, K.Row>>,
        step => tape_prepend(B.input(i), V.tape_world(a, n, rows), tape_inputs(tail), step),
        T.step(V.tape_world(a, n, rows), B.input(i)), W.tape_step(next), exact)

def ref_follow(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -i: K.Input, -tail: List<&2, K.Input>,
    +next: W.AfterStep, exact: {Q.reference_step(V.ref_world(a, j, n, rows), R.input(i)) == W.ref_step(next) : Maybe<&2, Q.EpisodeAdvance>}) ->
    {expected_rows(a, j, n, rows, i <> tail) ==
      P.normalize_ref(Q.push_observation(Q.ordered_record(W.ref_step(next), V.ref_world(a, j, n, rows), R.input(i)),
        Q.reference_prefixes(ref_inputs(tail), Some{V.ref_world(W.active(next), W.inspected(next), W.serial(next), W.history(next))}))) : Maybe<&2, List<&2, K.Row>>}:
  match next:
    case W.Advanced{_, _, _, _, _, _}:
      Equal.cong(Maybe<&2, Q.EpisodeAdvance>, Maybe<&2, List<&2, K.Row>>,
        step => ref_prepend(R.input(i), V.ref_world(a, j, n, rows), ref_inputs(tail), step),
        Q.reference_step(V.ref_world(a, j, n, rows), R.input(i)), W.ref_step(next), exact)

def actual_cons(+a: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +i: K.Input, +tail: List<&2, K.Input>,
    +next: W.AfterStep, -done: List<&2, K.Row>,
    exact: {T.step(V.tape_world(a, n, rows), B.input(i)) == W.tape_step(next) : T.Step},
    afterwards: {actual_rows(W.active(next), W.serial(next), W.history(next), tail) == Some{done} : Maybe<&2, List<&2, K.Row>>}) ->
    {actual_rows(a, n, rows, i <> tail) == Some{B.row(P.tape_row(a, rows, i, next)) <> done} : Maybe<&2, List<&2, K.Row>>}:
  +observed = {P.tape_row(a, rows, i, next) : A.Row}
  -record = A.read_row(B.input(i), V.tape_world(a, n, rows), W.tape_step(next))
  +later = {A.read_steps(tape_inputs(tail), V.tape_world(W.active(next), W.serial(next), W.history(next))) : Maybe<&2, List<&2, A.Row>>}
  -current = {Some{B.row(observed)} : Maybe<&2, K.Row>}
  -a0 = P.normalize_tape(A.prepend(record, later))
  -a1 = P.normalize_tape(A.prepend(Some{observed}, later))
  -a2 = P.join(current, P.normalize_tape(later))
  -goal = {Some{B.row(observed) <> done} : Maybe<&2, List<&2, K.Row>>}
  Equal.trans(Maybe<&2, List<&2, K.Row>>, actual_rows(a, n, rows, i <> tail), a0, goal,
    tape_follow(a, n, rows, i, tail, next, exact),
    Equal.trans(Maybe<&2, List<&2, K.Row>>, a0, a1, goal,
      Equal.cong(Maybe<&2, A.Row>, Maybe<&2, List<&2, K.Row>>, raw => P.normalize_tape(A.prepend(raw, later)),
        record, Some{observed}, P.tape_row_exact(a, n, rows, i, next)),
      Equal.trans(Maybe<&2, List<&2, K.Row>>, a1, a2, goal, P.normalize_tape_cons(observed, later),
        Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, List<&2, K.Row>>, rs => P.join(current, rs),
          P.normalize_tape(later), Some{done}, afterwards))))

def reference_cons(+a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +i: K.Input, +tail: List<&2, K.Input>,
    +next: W.AfterStep, -done: List<&2, K.Row>,
    exact: {Q.reference_step(V.ref_world(a, j, n, rows), R.input(i)) == W.ref_step(next) : Maybe<&2, Q.EpisodeAdvance>},
    reply: {Some{B.feedback(W.tape_reply(next))} == R.feedback(W.ref_reply(next)) : Maybe<&2, K.Decision>},
    afterwards: {expected_rows(W.active(next), W.inspected(next), W.serial(next), W.history(next), tail) ==
      Some{done} : Maybe<&2, List<&2, K.Row>>}) ->
    {expected_rows(a, j, n, rows, i <> tail) == Some{B.row(P.tape_row(a, rows, i, next)) <> done} : Maybe<&2, List<&2, K.Row>>}:
  +observed = {P.ref_row(a, j, n, rows, i, next) : Q.OrderedObservation}
  -record = Q.ordered_record(W.ref_step(next), V.ref_world(a, j, n, rows), R.input(i))
  +later = {Q.reference_prefixes(ref_inputs(tail), Some{V.ref_world(W.active(next), W.inspected(next), W.serial(next), W.history(next))}) : Maybe<&2, List<&2, Q.OrderedObservation>>}
  -current = {Some{B.row(P.tape_row(a, rows, i, next))} : Maybe<&2, K.Row>}
  -a0 = P.normalize_ref(Q.push_observation(record, later))
  -a1 = P.normalize_ref(Q.push_observation(Some{observed}, later))
  -a2 = P.join(R.row(observed), P.normalize_ref(later))
  -a3 = P.join(current, P.normalize_ref(later))
  -goal = {Some{B.row(P.tape_row(a, rows, i, next)) <> done} : Maybe<&2, List<&2, K.Row>>}
  Equal.trans(Maybe<&2, List<&2, K.Row>>, expected_rows(a, j, n, rows, i <> tail), a0, goal,
    ref_follow(a, j, n, rows, i, tail, next, exact),
    Equal.trans(Maybe<&2, List<&2, K.Row>>, a0, a1, goal,
      Equal.cong(Maybe<&2, Q.OrderedObservation>, Maybe<&2, List<&2, K.Row>>, raw => P.normalize_ref(Q.push_observation(raw, later)),
        record, Some{observed}, P.ref_row_exact(a, j, n, rows, i, next)),
      Equal.trans(Maybe<&2, List<&2, K.Row>>, a1, a2, goal, P.normalize_ref_cons(observed, later),
        Equal.trans(Maybe<&2, List<&2, K.Row>>, a2, a3, goal,
          Equal.cong(Maybe<&2, K.Row>, Maybe<&2, List<&2, K.Row>>, head => P.join(head, P.normalize_ref(later)),
            R.row(observed), current, P.projected_row(a, j, n, rows, i, next, reply)),
          Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, List<&2, K.Row>>, rs => P.join(current, rs),
            P.normalize_ref(later), Some{done}, afterwards)))))

def add_step(+a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +i: K.Input, +tail: List<&2, K.Input>,
    +next: W.AfterStep, actual: {T.step(V.tape_world(a, n, rows), B.input(i)) == W.tape_step(next) : T.Step},
    expected: {Q.reference_step(V.ref_world(a, j, n, rows), R.input(i)) == W.ref_step(next) : Maybe<&2, Q.EpisodeAdvance>},
    feedback: {Some{B.feedback(W.tape_reply(next))} == R.feedback(W.ref_reply(next)) : Maybe<&2, K.Decision>},
    later: Witness(W.active(next), W.inspected(next), W.serial(next), W.history(next), tail)) ->
    Witness(a, j, n, rows, i <> tail):
  (+done, (left, right)) = later
  (B.row(P.tape_row(a, rows, i, next)) <> done,
    (actual_cons(a, n, rows, i, tail, next, done, actual, left),
      reference_cons(a, j, n, rows, i, tail, next, done, expected, feedback, right)))

def grammar_step(+i: K.Input, -rest: List<&2, K.Input>, -seeds: List<&2, K.SeedMap>, -a: Nat) ->
    {K.admits_actions(i <> rest, seeds, a) ==
      Bool.and(W.permits(seeds, a, i), K.admits_actions(rest, seeds, W.planned_active(a, i))) : Bool}:
  match i:
    case K.SettledOpen{_}:
      {==}
    case K.AlreadyActive{_, _}:
      {==}

def Continue(-seeds: List<&2, K.SeedMap>, -tail: List<&2, K.Input>) -> Type:
  @s: W.AfterStep ->
  {H.shape(W.history(s), seeds) == True{} : Bool} ->
  {H.caps(W.history(s)) == True{} : Bool} ->
  {K.valid_roster(seeds) == True{} : Bool} ->
  {K.known(seeds, W.active(s)) == True{} : Bool} ->
  {K.admits_actions(tail, seeds, W.active(s)) == True{} : Bool} ->
  Witness(W.active(s), W.inspected(s), W.serial(s), W.history(s), tail)

def continue_step(+a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +i: K.Input, +tail: List<&2, K.Input>,
    -seeds: List<&2, K.SeedMap>, witness: W.Witness(a, j, n, rows, seeds, i),
    grammar_tail: {K.admits_actions(tail, seeds, W.planned_active(a, i)) == True{} : Bool},
    valid: {K.valid_roster(seeds) == True{} : Bool}, recur: Continue(seeds, tail)) ->
    Witness(a, j, n, rows, i <> tail):
  (+next, (tape, (ref, (decision, (active_eq, (shaped, (budget, in_scope))))))) = witness
  -act = W.active(next)
  -plan = W.planned_active(a, i)
  next_grammar = Equal.trans(Bool, K.admits_actions(tail, seeds, act), K.admits_actions(tail, seeds, plan), True{},
    Equal.cong(Nat, Bool, k => K.admits_actions(tail, seeds, k), act, plan, active_eq), grammar_tail)
  add_step(a, j, n, rows, i, tail, next, tape, ref, decision,
    recur(next, shaped, budget, valid, in_scope, next_grammar))

# Unpack one successor linearly before making the recursive history call.
def ContinueFields(-seeds: List<&2, K.SeedMap>, -tail: List<&2, K.Input>) -> Type:
  @a: Nat -> @j: Nat -> @n: Nat -> @rows: List<&2, V.LogicalMap> ->
  {H.shape(rows, seeds) == True{} : Bool} ->
  {H.caps(rows) == True{} : Bool} ->
  {K.valid_roster(seeds) == True{} : Bool} ->
  {K.known(seeds, a) == True{} : Bool} ->
  {K.admits_actions(tail, seeds, a) == True{} : Bool} -> Witness(a, j, n, rows, tail)

def with_fields(s: W.AfterStep, -seeds: List<&2, K.SeedMap>, -tail: List<&2, K.Input>,
    shape: {H.shape(W.history(s), seeds) == True{} : Bool},
    budget: {H.caps(W.history(s)) == True{} : Bool},
    valid: {K.valid_roster(seeds) == True{} : Bool},
    known: {K.known(seeds, W.active(s)) == True{} : Bool},
    admitted: {K.admits_actions(tail, seeds, W.active(s)) == True{} : Bool},
    recur: ContinueFields(seeds, tail)) ->
    Witness(W.active(s), W.inspected(s), W.serial(s), W.history(s), tail):
  match s:
    case W.Advanced{a, j, n, rows, _, _}:
      recur(a, j, n, rows, shape, budget, valid, known, admitted)

def histories(inputs: List<&2, K.Input>, +a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>,
    +seeds: List<&2, K.SeedMap>, shaped: {H.shape(rows, seeds) == True{} : Bool},
    budget: {H.caps(rows) == True{} : Bool}, valid: {K.valid_roster(seeds) == True{} : Bool},
    in_scope: {K.known(seeds, a) == True{} : Bool}, admitted: {K.admits_actions(inputs, seeds, a) == True{} : Bool}) ->
    Witness(a, j, n, rows, inputs):
  match inputs:
    case Nil{}:
      (Nil{}, ({==}, {==}))
    case +i <> +tail:
      +head = {W.permits(seeds, a, i) : Bool}
      +later = {K.admits_actions(tail, seeds, W.planned_active(a, i)) : Bool}
      +seed_good = {K.valid_roster(seeds) : Bool}
      -goal = Witness(a, j, n, rows, inputs)
      both_admitted = Equal.trans(Bool, Bool.and(head, later), K.admits_actions(inputs, seeds, a), True{},
        Equal.sym(Bool, K.admits_actions(inputs, seeds, a), Bool.and(head, later), grammar_step(i, tail, seeds, a)), admitted)
      S.unpack({head == True{} : Bool}, {later == True{} : Bool}, goal, H.split_true(head, later, both_admitted),
        this => rest =>
        S.unpack({seed_good == True{} : Bool}, {seed_good == True{} : Bool}, goal, H.copy_true(seed_good, valid),
          valid_here => valid_next =>
          continue_step(a, j, n, rows, i, tail, seeds,
            W.prove_step(a, j, n, rows, seeds, i, shaped, budget, valid_here, in_scope, this), rest, valid_next,
            next => shaped_next => budget_next => still_valid => active_next => admitted_next =>
              with_fields(next, seeds, tail, shaped_next, budget_next, still_valid, active_next, admitted_next,
                to => viewed => serial => after => sh => cap => accepted => present => actions =>
                  histories(tail, to, viewed, serial, after, seeds, sh, cap, accepted, present, actions)))))
