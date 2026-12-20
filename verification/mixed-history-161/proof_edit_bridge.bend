import Base
import ./source/port.bend as K
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_carrier.bend as P

type Edit is Data:
  Wall{millimeters: U32}
  Assign{tile: U32}
  Turn{tile: U32, facing: K.Facing}

def op(edit: Edit) -> K.Operation:
  match edit:
    case Wall{mm}:
      K.Height{mm}
    case Assign{tile}:
      K.SetStart{tile}
    case Turn{tile, facing}:
      K.SetFacing{tile, facing}

def wall(data: P.Values) -> U32:
  P.Mutable{h, _, _} = data
  h

def start(data: P.Values) -> U32:
  P.Mutable{_, id, _} = data
  id

def face(data: P.Values) -> K.Facing:
  P.Mutable{_, _, facing} = data
  facing

def raised(data: P.Values, mm: U32) -> P.Values:
  P.Mutable{_, id, direction} = data
  P.Mutable{mm, id, direction}

def assigned(data: P.Values, +tile: U32) -> P.Values:
  P.Mutable{h, id, direction} = data
  P.Mutable{h, tile, R.direction_after_assignment(U32.is_eq(id, tile), direction)}

def turned(data: P.Values, facing: K.Facing) -> P.Values:
  P.Mutable{h, id, _} = data
  P.Mutable{h, id, facing}

def subject_draft(tag: K.Payload, data: P.Values, e: Edit) -> S.Draft:
  match e:
    case Wall{mm}:
      S.propose_height(P.authored(tag, data), mm)
    case Assign{tile}:
      S.propose_start(P.authored(tag, data), tile)
    case Turn{tile, facing}:
      S.propose_facing(P.authored(tag, data), tile, facing)

def reference_plan(tag: K.Payload, +data: P.Values, e: Edit) -> R.Plan:
  match e:
    case Wall{+mm}:
      R.height_projection(U32.is_eq(mm, 100001), P.authored(tag, raised(data, mm)))
    case Assign{tile}:
      R.Rewrite{P.authored(tag, assigned(data, tile))}
    case Turn{+tile, facing}:
      R.heading_projection(U32.is_eq(start(data), tile), tile, P.authored(tag, turned(data, facing)))

def actual_shape(+tag: K.Payload, +history: P.History, +key: K.MapKey,
    +ordinal: Nat, +e: Edit) ->
    {S.typed_local(P.subject(tag, history), op(e), key, ordinal) ==
      S.record(subject_draft(tag, P.current_values(history), e), P.subject(tag, history), key, ordinal)
      : S.Local}:
  match history e:
    case P.SamePayload{_, P.BareFrame{_, _, _}, _} Wall{_}:
      {==}
    case P.SamePayload{_, P.BareFrame{_, _, _}, _} Assign{_}:
      {==}
    case P.SamePayload{_, P.BareFrame{_, _, _}, _} Turn{_, _}:
      {==}

def expected_shape(+tag: K.Payload, +history: P.History, +e: Edit) ->
    {P.plan(tag, history, op(e)) == reference_plan(tag, P.current_values(history), e) : R.Plan}:
  match history e:
    case P.SamePayload{_, P.BareFrame{_, _, P.Mutable{_, _, _}}, _} Wall{_}:
      {==}
    case P.SamePayload{_, P.BareFrame{_, _, P.Mutable{_, _, _}}, _} Assign{_}:
      {==}
    case P.SamePayload{_, P.BareFrame{_, _, P.Mutable{_, _, _}}, _} Turn{_, _}:
      {==}

def finalize(+tag: K.Payload, +history: P.History, +key: K.MapKey, +ordinal: Nat,
    +e: Edit, +effect: P.Effect, +draft: S.Draft, +plan: R.Plan,
    scalar_a: {subject_draft(tag, P.current_values(history), e) == draft : S.Draft},
    scalar_r: {reference_plan(tag, P.current_values(history), e) == plan : R.Plan},
    settle_a: {S.record(draft, P.subject(tag, history), key, ordinal) == P.actual(tag, effect) : S.Local},
    settle_r: {P.realize(tag, history, plan, key, ordinal) == P.predicted(tag, effect) : R.Local}) ->
    P.Witness(tag, history, key, ordinal, op(e)):
  -a0 = S.typed_local(P.subject(tag, history), op(e), key, ordinal)
  -proposed = subject_draft(tag, P.current_values(history), e)
  -a1 = S.record(proposed, P.subject(tag, history), key, ordinal)
  -a2 = S.record(draft, P.subject(tag, history), key, ordinal)
  -a3 = P.actual(tag, effect)
  -p0 = P.plan(tag, history, op(e))
  -p1 = reference_plan(tag, P.current_values(history), e)
  -r0 = P.realize(tag, history, p0, key, ordinal)
  -r1 = P.realize(tag, history, plan, key, ordinal)
  -r2 = P.predicted(tag, effect)
  a_eq = Equal.trans(S.Local, a0, a1, a3, actual_shape(tag, history, key, ordinal, e),
    Equal.trans(S.Local, a1, a2, a3,
      Equal.cong(S.Draft, S.Local, d => S.record(d, P.subject(tag, history), key, ordinal),
        proposed, draft, scalar_a), settle_a))
  p_eq = Equal.trans(R.Plan, p0, p1, plan, expected_shape(tag, history, e), scalar_r)
  r_eq = Equal.trans(R.Local, r0, r1, r2,
    Equal.cong(R.Plan, R.Local, p => P.realize(tag, history, p, key, ordinal), p0, plan, p_eq),
    settle_r)
  P.convey(tag, history, key, ordinal, op(e), effect, a_eq, r_eq)

def quiet(+tag: K.Payload, +history: P.History, +key: K.MapKey, +ordinal: Nat, +e: Edit,
    +reason: K.Outcome,
    s: {subject_draft(tag, P.current_values(history), e) == S.Keep{reason} : S.Draft},
    r: {reference_plan(tag, P.current_values(history), e) == R.Preserve{reason} : R.Plan}) ->
    P.Witness(tag, history, key, ordinal, op(e)):
  finalize(tag, history, key, ordinal, e, P.LocalWitness{history, reason}, S.Keep{reason},
    R.Preserve{reason}, s, r, {==}, {==})

def choice(same: Bool, tag: K.Payload, next: P.Values) -> S.Draft:
  match same:
    case True{}:
      S.Keep{K.Unchanged{}}
    case False{}:
      S.Branch{P.authored(tag, next)}

def keep_equal(+tag: K.Payload, +history: P.History, +key: K.MapKey, +ordinal: Nat,
    +next: P.Values, cmp: {R.authored_equal(P.current(tag, history), P.authored(tag, next)) == True{} : Bool}) ->
    {P.realize(tag, history, R.Rewrite{P.authored(tag, next)}, key, ordinal) ==
      P.predicted(tag, P.LocalWitness{history, K.Unchanged{}}) : R.Local}:
  -eq = R.authored_equal(P.current(tag, history), P.authored(tag, next))
  %Equal.sym(Bool, eq, True{}, cmp) :
    {R.authored_branch(_, P.timeline(tag, history), P.authored(tag, next), key, ordinal) ==
      P.predicted(tag, P.LocalWitness{history, K.Unchanged{}}) : R.Local}
  {==}

def replace_unequal(+tag: K.Payload, +history: P.History, +key: K.MapKey, +ordinal: Nat,
    +next: P.Values, cmp: {R.authored_equal(P.current(tag, history), P.authored(tag, next)) == False{} : Bool}) ->
    {P.realize(tag, history, R.Rewrite{P.authored(tag, next)}, key, ordinal) ==
      P.predicted(tag, P.LocalWitness{P.fork(history, key, ordinal, next), K.Changed{}}) : R.Local}:
  -eq = R.authored_equal(P.current(tag, history), P.authored(tag, next))
  %Equal.sym(Bool, eq, False{}, cmp) :
    {R.authored_branch(_, P.timeline(tag, history), P.authored(tag, next), key, ordinal) ==
      P.predicted(tag, P.LocalWitness{P.fork(history, key, ordinal, next), K.Changed{}}) : R.Local}
  P.reference_fork(tag, history, key, ordinal, next)

def rewrite(+same: Bool, +tag: K.Payload, +history: P.History,
    +key: K.MapKey, +ordinal: Nat, +e: Edit, +next: P.Values,
    s: {subject_draft(tag, P.current_values(history), e) == choice(same, tag, next) : S.Draft},
    r: {reference_plan(tag, P.current_values(history), e) == R.Rewrite{P.authored(tag, next)} : R.Plan},
    cmp: {R.authored_equal(P.current(tag, history), P.authored(tag, next)) == same : Bool}) ->
    P.Witness(tag, history, key, ordinal, op(e)):
  match same:
    case True{}:
      finalize(tag, history, key, ordinal, e, P.LocalWitness{history, K.Unchanged{}},
        S.Keep{K.Unchanged{}}, R.Rewrite{P.authored(tag, next)}, s, r, {==},
        keep_equal(tag, history, key, ordinal, next, cmp))
    case False{}:
      finalize(tag, history, key, ordinal, e,
        P.LocalWitness{P.fork(history, key, ordinal, next), K.Changed{}},
        S.Branch{P.authored(tag, next)}, R.Rewrite{P.authored(tag, next)}, s, r,
        P.subject_fork(tag, history, key, ordinal, next),
        replace_unequal(tag, history, key, ordinal, next, cmp))
