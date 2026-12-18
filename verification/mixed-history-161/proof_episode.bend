import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./source/declaration.bend as Q
import ./proof_carrier.bend as P
import ./proof_views.bend as V
import ./proof_logic.bend as L
import ./proof_world.bend as G

# Only the supplied single-step agreement, exact observable snapshots, and
# the original shrinking input list are used in the episode proof.
def RowsAt(-inputs: List<&2, K.Request>, -live: S.World, -ordinal: Nat) -> Type:
  {R.expected_rows(inputs, Some{V.world(live)}, ordinal) ==
    Some{S.observed_rows(inputs, live, ordinal)} : Maybe<&2, List<&2, K.Row>>}

def Rows(-inputs: List<&2, K.Request>, -profile: K.Profile, -opened: K.MapKey,
    -a: P.History, -b: P.History, -ordinal: Nat) -> Type:
  RowsAt(inputs, P.full_world(profile, opened, a, b), ordinal)

def row_from_snapshots(request: K.Request, first: Maybe<&2, K.Snapshot>, receipt: K.Receipt,
    last: Maybe<&2, K.Snapshot>) -> Maybe<&2, K.Row>:
  do Maybe<&2, K.Row>:
    before : K.Snapshot <- first
    after : K.Snapshot <- last
    return K.StepRow{request, before, receipt, after}

def reference_row(+request: K.Request, +before: S.World, +after: S.World, +reply: K.Receipt) ->
    {R.recorded(V.world(before), Some{R.ExpectedAdvance{V.world(after), reply}}, request) ==
      Some{S.recorded_row(request, before, S.Advanced{after, reply})} : Maybe<&2, K.Row>}:
  -initial = R.snapshot(V.world(before))
  -ending = R.snapshot(V.world(after))
  -known_before = {Some{S.snapshot(before)} : Maybe<&2, K.Snapshot>}
  -known_after = {Some{S.snapshot(after)} : Maybe<&2, K.Snapshot>}
  -mid = row_from_snapshots(request, known_before, reply, ending)
  -result = {Some{S.recorded_row(request, before, S.Advanced{after, reply})} : Maybe<&2, K.Row>}
  Equal.trans(Maybe<&2, K.Row>, row_from_snapshots(request, initial, reply, ending), mid, result,
    Equal.cong(Maybe<&2, K.Snapshot>, Maybe<&2, K.Row>,
      snap => row_from_snapshots(request, snap, reply, ending),
      initial, known_before, V.snapshot_matches(before)),
    Equal.cong(Maybe<&2, K.Snapshot>, Maybe<&2, K.Row>,
      snap => row_from_snapshots(request, known_before, reply, snap),
      ending, known_after, V.snapshot_matches(after)))

def ref_cons(+request: K.Request, +tail: List<&2, K.Request>, +before: R.World, +ordinal: Nat,
    +next: Maybe<&2, R.Advance>) -> Maybe<&2, List<&2, K.Row>>:
  R.prepend(R.recorded(before, next, request), R.expected_rows(tail, R.continued(next), 1n+ordinal))

def actual_cons(+request: K.Request, +tail: List<&2, K.Request>, +before: S.World, +ordinal: Nat,
    +next: S.Advance) -> List<&2, K.Row>:
  S.recorded_row(request, before, next) <> S.observed_rows(tail, S.next_world(next), 1n+ordinal)

def settle_rows(+request: K.Request, +tail: List<&2, K.Request>, +before: S.World,
    +after: S.World, +ordinal: Nat, +reply: K.Receipt,
    actual: {S.dispatch(before, S.strip_intent(request), ordinal) ==
      S.Advanced{after, reply} : S.Advance},
    expected: {R.expected_step(V.world(before), request, ordinal) ==
      Some{R.ExpectedAdvance{V.world(after), reply}} : Maybe<&2, R.Advance>},
    later: RowsAt(tail, after, 1n+ordinal)) -> RowsAt(request <> tail, before, ordinal):
  -initial = V.world(before)
  -ref_step = R.expected_step(initial, request, ordinal)
  -ref_next = {Some{R.ExpectedAdvance{V.world(after), reply}} : Maybe<&2, R.Advance>}
  -actual_step = S.dispatch(before, S.strip_intent(request), ordinal)
  -actual_next = {S.Advanced{after, reply} : S.Advance}
  -raw_tail = R.expected_rows(tail, Some{V.world(after)}, 1n+ordinal)
  -seen_tail = {Some{S.observed_rows(tail, after, 1n+ordinal)} : Maybe<&2, List<&2, K.Row>>}
  -raw_row = R.recorded(initial, ref_next, request)
  -known_row = {Some{S.recorded_row(request, before, actual_next)} : Maybe<&2, K.Row>}
  -first = ref_cons(request, tail, initial, ordinal, ref_step)
  -mid_a = ref_cons(request, tail, initial, ordinal, ref_next)
  -mid_b = R.prepend(known_row, raw_tail)
  -mid_c = {Some{actual_cons(request, tail, before, ordinal, actual_next)} : Maybe<&2, List<&2, K.Row>>}
  -last = {Some{actual_cons(request, tail, before, ordinal, actual_step)} : Maybe<&2, List<&2, K.Row>>}
  step_a = Equal.cong(Maybe<&2, R.Advance>, Maybe<&2, List<&2, K.Row>>,
    step => ref_cons(request, tail, initial, ordinal, step),
    ref_step, ref_next, expected)
  step_b = Equal.cong(Maybe<&2, K.Row>, Maybe<&2, List<&2, K.Row>>,
    row => R.prepend(row, raw_tail), raw_row, known_row, reference_row(request, before, after, reply))
  step_c = Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, List<&2, K.Row>>,
    rows => R.prepend(known_row, rows), raw_tail, seen_tail, later)
  step_d = Equal.cong(S.Advance, Maybe<&2, List<&2, K.Row>>,
    step => Some{actual_cons(request, tail, before, ordinal, step)},
    actual_next, actual_step, Equal.sym(S.Advance, actual_step, actual_next, actual))
  Equal.trans(Maybe<&2, List<&2, K.Row>>, first, mid_a, last, step_a,
    Equal.trans(Maybe<&2, List<&2, K.Row>>, mid_a, mid_b, last, step_b,
      Equal.trans(Maybe<&2, List<&2, K.Row>>, mid_b, mid_c, last, step_c, step_d)))

def Continue(-profile: K.Profile, -tail: List<&2, K.Request>, -ordinal: Nat) -> Type:
  @opened: K.MapKey -> @a: P.History -> @b: P.History ->
    {D.planned_tape(tail, profile, opened) == True{} : Bool} ->
    Rows(tail, profile, opened, a, b, ordinal)

def with_next(next: G.Next, -profile: K.Profile, -tail: List<&2, K.Request>, -ordinal: Nat,
    eligible: {D.planned_tape(tail, profile, G.opened(next)) == True{} : Bool},
    recur: Continue(profile, tail, ordinal)) -> RowsAt(tail, G.after(profile, next), ordinal):
  match next:
    case G.NextWorld{opened, a, b, _}:
      recur(opened, a, b, eligible)

def continue_rows(+request: K.Request, +tail: List<&2, K.Request>, +profile: K.Profile,
    +opened: K.MapKey, +a: P.History, +b: P.History, +ordinal: Nat,
    step: G.Witness(profile, opened, a, b, request, ordinal),
    admitted_tail: {D.planned_tape(tail, profile, G.planned_open(opened, request)) == True{} : Bool},
    recur: Continue(profile, tail, 1n+ordinal)) ->
    Rows(request <> tail, profile, opened, a, b, ordinal):
  (+next, (actual, (expected, active_eq))) = step
  -plan = G.planned_open(opened, request)
  -active = G.opened(next)
  tail_here = Equal.trans(Bool, D.planned_tape(tail, profile, active),
    D.planned_tape(tail, profile, plan), True{},
    Equal.cong(K.MapKey, Bool, map => D.planned_tape(tail, profile, map), active, plan, active_eq),
    admitted_tail)
  settle_rows(request, tail, P.full_world(profile, opened, a, b), G.after(profile, next),
    ordinal, G.receipt(next), actual, expected,
    with_next(next, profile, tail, 1n+ordinal, tail_here, recur))

def unpack(-A: Type, -B: Type, -Goal: Type, both: A & B, next: A -> B -> Goal) -> Goal:
  (a, b) = both
  next(a, b)

def prove_rows(inputs: List<&2, K.Request>, +profile: K.Profile, +opened: K.MapKey,
    +a: P.History, +b: P.History, +ordinal: Nat,
    admitted: {D.planned_tape(inputs, profile, opened) == True{} : Bool}) ->
    Rows(inputs, profile, opened, a, b, ordinal):
  match inputs:
    case Nil{}:
      {==}
    case +request <> +tail:
      +head = {G.permits(profile, opened, request) : Bool}
      +later = {D.planned_tape(tail, profile, G.planned_open(opened, request)) : Bool}
      -raw = D.planned_tape(request <> tail, profile, opened)
      -both = Bool.and(head, later)
      -goal = Rows(request <> tail, profile, opened, a, b, ordinal)
      pieces = Equal.trans(Bool, both, raw, True{},
        Equal.sym(Bool, raw, both, G.grammar(profile, opened, request, tail)), admitted)
      unpack({head == True{} : Bool}, {later == True{} : Bool}, goal, L.split_and(head, later, pieces),
        for_head => for_tail =>
          continue_rows(request, tail, profile, opened, a, b, ordinal,
            G.one(profile, opened, a, b, request, ordinal, for_head), for_tail,
            to => a1 => b1 => allowed =>
              prove_rows(tail, profile, to, a1, b1, 1n+ordinal, allowed)))

def build_episode(first: Maybe<&2, K.Snapshot>, rows: Maybe<&2, List<&2, K.Row>>) ->
    Maybe<&2, K.Episode>:
  do Maybe<&2, K.Episode>:
    seen : K.Snapshot <- first
    steps : List<&2, K.Row> <- rows
    return K.OrderedEpisode{seen, steps}

def finish_episode(+live: S.World, +inputs: List<&2, K.Request>, done: RowsAt(inputs, live, 1n)) ->
    {build_episode(R.snapshot(V.world(live)), R.expected_rows(inputs, Some{V.world(live)}, 1n)) ==
      Some{K.OrderedEpisode{S.snapshot(live), S.observed_rows(inputs, live, 1n)}} : Maybe<&2, K.Episode>}:
  -ref_first = R.snapshot(V.world(live))
  -actual_first = {Some{S.snapshot(live)} : Maybe<&2, K.Snapshot>}
  -ref_trace = R.expected_rows(inputs, Some{V.world(live)}, 1n)
  -actual_trace = {Some{S.observed_rows(inputs, live, 1n)} : Maybe<&2, List<&2, K.Row>>}
  Equal.trans(Maybe<&2, K.Episode>, build_episode(ref_first, ref_trace),
    build_episode(actual_first, ref_trace), build_episode(actual_first, actual_trace),
    Equal.cong(Maybe<&2, K.Snapshot>, Maybe<&2, K.Episode>,
      first => build_episode(first, ref_trace), ref_first, actual_first, V.snapshot_matches(live)),
    Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, K.Episode>,
      rows => build_episode(actual_first, rows), ref_trace, actual_trace, done))

# The original independent domain is the only admitted premise of the exported proof.
# Its length check remains in the approved statement; the stronger row invariant
# needs only the planned-tape half of admission.
def prove(+profile: K.Profile, +initial: K.MapKey, +inputs: List<&2, K.Request>,
    admitted: {D.admitted(profile, initial, inputs) == True{} : Bool}) ->
    Q.MixedTypedTwoMapHistory(profile, initial, inputs, admitted):
  +live = {P.full_world(profile, initial, P.seed_a(), P.seed_b()) : S.World}
  -actual = {Some{S.actual_episode(profile, initial, inputs)} : Maybe<&2, K.Episode>}
  -expected = R.expected_episode(profile, initial, inputs)
  tape = L.and_right(Nat.is_le(List.length(&2, K.Request, inputs), 24n),
    D.planned_tape(inputs, profile, initial), admitted)
  Equal.sym(Maybe<&2, K.Episode>, expected, actual,
    finish_episode(live, inputs, prove_rows(inputs, profile, initial, P.seed_a(), P.seed_b(), 1n, tape)))
