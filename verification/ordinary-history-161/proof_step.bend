import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/bound_cursor_candidate.bend as C
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/reference_boundary.bend as R
import ./proof_numbers.bend as N
import ./proof_views.bend as V
import ./proof_seed.bend as S
import ./proof_edit.bend as E
import ./proof_shape.bend as H
import ./proof_route.bend as U

def planned_active(a: Nat, i: K.Input) -> Nat:
  match i:
    case K.SettledOpen{k}:
      k
    case K.AlreadyActive{_, _}:
      a

def permits(seeds: List<&2, K.SeedMap>, a: Nat, i: K.Input) -> Bool:
  match i:
    case K.SettledOpen{k}:
      K.known(seeds, k)
    case K.AlreadyActive{k, _}:
      Nat.is_eq(k, a)

type AfterStep is Data:
  Advanced{active: Nat, inspected: Nat, serial: Nat, rows: List<&2, V.LogicalMap>,
    tape_reply: T.Feedback, ref_reply: Q.ObservedDecision}

def active(x: AfterStep) -> Nat:
  Advanced{a, _, _, _, _, _} = x
  a

def inspected(x: AfterStep) -> Nat:
  Advanced{_, j, _, _, _, _} = x
  j

def serial(x: AfterStep) -> Nat:
  Advanced{_, _, n, _, _, _} = x
  n

def history(x: AfterStep) -> List<&2, V.LogicalMap>:
  Advanced{_, _, _, rows, _, _} = x
  rows

def tape_reply(x: AfterStep) -> T.Feedback:
  Advanced{_, _, _, _, reply, _} = x
  reply

def ref_reply(x: AfterStep) -> Q.ObservedDecision:
  Advanced{_, _, _, _, _, reply} = x
  reply

def tape_state(x: AfterStep) -> T.Session:
  Advanced{a, _, n, rows, _, _} = x
  V.tape_world(a, n, rows)

def ref_state(x: AfterStep) -> Q.EpisodeState:
  Advanced{a, j, n, rows, _, _} = x
  V.ref_world(a, j, n, rows)

def tape_step(x: AfterStep) -> T.Step:
  Advanced{a, _, n, rows, reply, _} = x
  T.TapeStep{V.tape_world(a, n, rows), reply}

def ref_step(x: AfterStep) -> Maybe<&2, Q.EpisodeAdvance>:
  Advanced{a, j, n, rows, _, reply} = x
  Some{Q.NextEpisode{V.ref_world(a, j, n, rows), reply}}

def AlignedStep(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>,
    -seeds: List<&2, K.SeedMap>, -i: K.Input, -result: AfterStep) -> Type:
  {T.step(V.tape_world(a, n, rows), B.input(i)) == tape_step(result) : T.Step} &
  {Q.reference_step(V.ref_world(a, j, n, rows), R.input(i)) == ref_step(result) : Maybe<&2, Q.EpisodeAdvance>} &
  {Some{B.feedback(tape_reply(result))} == R.feedback(ref_reply(result)) : Maybe<&2, K.Decision>} &
  {active(result) == planned_active(a, i) : Nat} &
  {H.shape(history(result), seeds) == True{} : Bool} &
  {H.caps(history(result)) == True{} : Bool} &
  {K.known(seeds, active(result)) == True{} : Bool}

def Witness(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -seeds: List<&2, K.SeedMap>,
    -i: K.Input) -> Type:
  &result: AfterStep -> AlignedStep(a, j, n, rows, seeds, i, result)

def HasKey(found: Maybe<&2, T.MapTape>, -k: Nat) -> Type:
  match found:
    case None{}:
      Unit
    case Some{m}:
      {T.tape_key(m) == k : Nat}

def prefer_key(+hit: Bool, +m: T.MapTape, +tail: Maybe<&2, T.MapTape>, +k: Nat,
    test: {Nat.is_eq(T.tape_key(m), k) == hit : Bool}, thereafter: HasKey(tail, k)) ->
    HasKey(T.prefer_map(hit, m, tail), k):
  match hit:
    case True{}:
      N.eq_yes(T.tape_key(m), k, test)
    case False{}:
      thereafter

def lookup_key(+maps: List<&2, T.MapTape>, +k: Nat) -> HasKey(T.find_map(maps, k), k):
  match maps:
    case Nil{}:
      Unit{}
    case +m <> +tail:
      prefer_key(Nat.is_eq(T.tape_key(m), k), m, T.find_map(tail, k), k, {==}, lookup_key(tail, k))

def opened_out(+k: Nat, n: Nat, rows: List<&2, V.LogicalMap>) -> AfterStep:
  Advanced{k, k, n, rows, T.Opened{k}, Q.OpenObserved{k}}

def open_found(found: Maybe<&2, T.MapTape>, -k: Nat, -a: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>,
    there: {Maybe.is_some(&2, T.MapTape, found) == True{} : Bool}, keyed: HasKey(found, k)) ->
    {T.finish_open(found, V.tape_world(a, n, rows)) == tape_step(opened_out(k, n, rows)) : T.Step}:
  match found:
    case None{}:
      N.absurd({T.finish_open(found, V.tape_world(a, n, rows)) == tape_step(opened_out(k, n, rows)) : T.Step}, there)
    case Some{T.StoredTape{tag, _, _, _}}:
      Equal.cong(Nat, T.Step, target => tape_step(opened_out(target, n, rows)), tag, k, keyed)

def open_witness(-a: Nat, -j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +seeds: List<&2, K.SeedMap>, +k: Nat,
    shaped: {H.shape(rows, seeds) == True{} : Bool}, budget: {H.caps(rows) == True{} : Bool},
    eligible: {K.known(seeds, k) == True{} : Bool}) -> Witness(a, j, n, rows, seeds, K.SettledOpen{k}):
  +s0 = {H.shape(rows, seeds) : Bool}
  +s1 = {K.known(seeds, k) : Bool}
  -goal = Witness(a, j, n, rows, seeds, K.SettledOpen{k})
  S.unpack({s0 == True{} : Bool}, {s0 == True{} : Bool}, goal, H.copy_true(s0, shaped), for_lookup => shape_after =>
    S.unpack({s1 == True{} : Bool}, {s1 == True{} : Bool}, goal, H.copy_true(s1, eligible), needed => known_after =>
      (
        +maps = {V.tapes(rows) : List<&2, T.MapTape>}
        found = T.find_map(maps, k)
        present = Equal.trans(Bool, Maybe.is_some(&2, T.MapTape, T.find_map(maps, k)), s1, True{},
          H.known_matches(rows, seeds, k, for_lookup), needed)
        (opened_out(k, n, rows), (open_found(found, k, a, n, rows, present, lookup_key(maps, k)),
          ({==}, ({==}, ({==}, (shape_after, (budget, known_after)))))))
      )))

def next_serial(s: T.Status, n: Nat) -> Nat:
  match s:
    case T.HeightRecorded{}:
      1n+n
    case _:
      n

def clock_matches(+s: T.Status, -n: Nat) -> {Q.ordinal_after(E.ref_status(s), n) == next_serial(s, n) : Nat}:
  match s:
    case T.HeightRecorded{}:
      {==}
    case T.UndoRestored{}:
      {==}
    case T.RedoRestored{}:
      {==}
    case T.SameHeight{}:
      {==}
    case T.InvalidHeight{}:
      {==}
    case T.UndoUnavailable{}:
      {==}
    case T.RedoUnavailable{}:
      {==}

def step_decision(a: Nat, used: K.Edit, +s: T.Status) -> K.Decision:
  K.Receipt{K.UsedEdit{a, used}, B.status(s)}

def status_matches(+s: T.Status) -> {B.status(s) == R.status(E.ref_status(s)) : K.Status}:
  match s:
    case T.HeightRecorded{}:
      {==}
    case T.UndoRestored{}:
      {==}
    case T.RedoRestored{}:
      {==}
    case T.SameHeight{}:
      {==}
    case T.InvalidHeight{}:
      {==}
    case T.UndoUnavailable{}:
      {==}
    case T.RedoUnavailable{}:
      {==}

def feedback_at(-a: Nat, -i: K.Edit, +s: T.Status) ->
    {Some{step_decision(a, i, s)} == Some{K.Receipt{K.UsedEdit{a, i}, R.status(E.ref_status(s))}} : Maybe<&2, K.Decision>}:
  Equal.cong(K.Status, Maybe<&2, K.Decision>, r => Some{K.Receipt{K.UsedEdit{a, i}, r}},
    B.status(s), R.status(E.ref_status(s)), status_matches(s))

def feedback_matches(-a: Nat, +i: K.Edit, +s: T.Status) ->
    {Some{B.feedback(T.Completed{a, B.edit(i), s})} ==
      R.feedback(Q.BoundEffectObserved{a, R.edit(i), E.ref_status(s)}) : Maybe<&2, K.Decision>}:
  match i:
    case K.TypedHeight{_}:
      feedback_at(a, i, s)
    case K.TypedUndo{}:
      feedback_at(a, i, s)
    case K.TypedRedo{}:
      feedback_at(a, i, s)

def edited_out(+a: Nat, j: Nat, n: Nat, +used: K.Edit, +r: U.RoutedEdit) -> AfterStep:
  +s = {E.status_of(U.effect(r)) : T.Status}
  Advanced{a, j, next_serial(s, n), U.changed_rows(r),
    T.Completed{a, B.edit(used), s}, Q.BoundEffectObserved{a, R.edit(used), E.ref_status(s)}}

def keep_world(+m: V.LogicalMap, -new_maps: List<&2, V.LogicalMap>, -rows: List<&2, V.LogicalMap>,
    -a: Nat, -n: Nat, moved: {E.key_of(m) == a : Nat},
    replace: {T.replace_map(V.tapes(rows), a, V.physical_map(m)) == V.tapes(new_maps) : List<&2, T.MapTape>},
    commit: Bool) ->
    {T.with_tape(V.tape_world(a, n, rows), V.physical_map(m), commit) ==
      V.tape_world(a, T.clock_after(commit, n), new_maps) : T.Session}:
  -replacement = V.physical_map(m)
  -replaced_key = T.tape_key(replacement)
  -c = T.clock_after(commit, n)
  -raw = T.replace_map(V.tapes(rows), replaced_key, replacement)
  -mid = T.replace_map(V.tapes(rows), a, replacement)
  Equal.cong(List<&2, T.MapTape>, T.Session, maps => T.TapeSession{a, c, maps}, raw, V.tapes(new_maps),
    Equal.trans(List<&2, T.MapTape>, raw, mid, V.tapes(new_maps),
      Equal.cong(Nat, List<&2, T.MapTape>, key => T.replace_map(V.tapes(rows), key, replacement), replaced_key, a,
        Equal.trans(Nat, replaced_key, E.key_of(m), a, H.t_key(m), moved)),
      replace))

def quiet_result(-before: List<&2, V.LogicalMap>, -after: List<&2, V.LogicalMap>, -a: Nat, -n: Nat,
    -used: T.Edit, -s: T.Status, stationary: {after == before : List<&2, V.LogicalMap>}) ->
    {T.TapeStep{V.tape_world(a, n, before), T.Completed{a, used, s}} ==
      T.TapeStep{V.tape_world(a, n, after), T.Completed{a, used, s}} : T.Step}:
  Equal.cong(List<&2, V.LogicalMap>, T.Step, rows => T.TapeStep{V.tape_world(a, n, rows), T.Completed{a, used, s}},
    before, after, Equal.sym(List<&2, V.LogicalMap>, after, before, stationary))

def accept_result(+e: E.Effect, -before: List<&2, V.LogicalMap>, -next: List<&2, V.LogicalMap>,
    -a: Nat, -n: Nat, -used: T.Edit, replacement_key: {E.key_of(E.after(e)) == a : Nat},
    replaced: {T.replace_map(V.tapes(before), a, V.physical_map(E.after(e))) == V.tapes(next) : List<&2, T.MapTape>},
    quiet: U.Quiet(E.status_of(e), before, next)) ->
    {T.accept_effect(E.actual(e), V.tape_world(a, n, before), a, used) ==
      T.TapeStep{V.tape_world(a, next_serial(E.status_of(e), n), next), T.Completed{a, used, E.status_of(e)}} : T.Step}:
  match e:
    case E.ResultAt{m, T.HeightRecorded{}}:
      Equal.cong(T.Session, T.Step, world => T.TapeStep{world, T.Completed{a, used, T.HeightRecorded{}}},
        T.with_tape(V.tape_world(a, n, before), V.physical_map(m), True{}), V.tape_world(a, 1n+n, next),
        keep_world(m, next, before, a, n, replacement_key, replaced, True{}))
    case E.ResultAt{m, T.UndoRestored{}}:
      Equal.cong(T.Session, T.Step, world => T.TapeStep{world, T.Completed{a, used, T.UndoRestored{}}},
        T.with_tape(V.tape_world(a, n, before), V.physical_map(m), False{}), V.tape_world(a, n, next),
        keep_world(m, next, before, a, n, replacement_key, replaced, False{}))
    case E.ResultAt{m, T.RedoRestored{}}:
      Equal.cong(T.Session, T.Step, world => T.TapeStep{world, T.Completed{a, used, T.RedoRestored{}}},
        T.with_tape(V.tape_world(a, n, before), V.physical_map(m), False{}), V.tape_world(a, n, next),
        keep_world(m, next, before, a, n, replacement_key, replaced, False{}))
    case E.ResultAt{_, T.SameHeight{}}:
      quiet_result(before, next, a, n, used, T.SameHeight{}, quiet)
    case E.ResultAt{_, T.InvalidHeight{}}:
      quiet_result(before, next, a, n, used, T.InvalidHeight{}, quiet)
    case E.ResultAt{_, T.UndoUnavailable{}}:
      quiet_result(before, next, a, n, used, T.UndoUnavailable{}, quiet)
    case E.ResultAt{_, T.RedoUnavailable{}}:
      quiet_result(before, next, a, n, used, T.RedoUnavailable{}, quiet)

def tape_completion(-a: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -k: Nat, -i: K.Edit, +r: U.RoutedEdit,
    hit: {Nat.is_eq(a, k) == True{} : Bool},
    found: {T.find_map(V.tapes(rows), a) == Some{V.physical_map(U.selected(r))} : Maybe<&2, T.MapTape>},
    edit_done: {T.edit_map(V.physical_map(U.selected(r)), B.edit(i), n) == E.actual(U.effect(r)) : T.MapEffect},
    target: {E.key_of(U.selected(r)) == a : Nat}, replacement_key: {E.key_of(E.after(U.effect(r))) == a : Nat},
    replaced: {T.replace_map(V.tapes(rows), a, V.physical_map(E.after(U.effect(r)))) == V.tapes(U.changed_rows(r)) : List<&2, T.MapTape>},
    quiet: U.Quiet(E.status_of(U.effect(r)), rows, U.changed_rows(r))) ->
    {T.step(V.tape_world(a, n, rows), T.BoundToActive{k, B.edit(i)}) ==
      tape_step(edited_out(a, a, n, i, r)) : T.Step}:
  -world = V.tape_world(a, n, rows)
  -used = B.edit(i)
  +m = {U.selected(r) : V.LogicalMap}
  -p = V.physical_map(m)
  -key = T.tape_key(p)
  -local = T.edit_map(p, used, n)
  +fx = {U.effect(r) : E.Effect}
  -expected = E.actual(fx)
  -look = T.find_map(V.tapes(rows), a)
  -done = tape_step(edited_out(a, a, n, i, r))
  head = Equal.cong(Bool, T.Step, b => T.bound_target(b, world, used), Nat.is_eq(a, k), True{}, hit)
  resolved = Equal.cong(Maybe<&2, T.MapTape>, T.Step, m0 => T.use_target(m0, world, used), look, Some{p}, found)
  edit = Equal.cong(T.MapEffect, T.Step, e => T.accept_effect(e, world, key, used), local, expected, edit_done)
  key_identity = Equal.trans(Nat, key, E.key_of(m), a, H.t_key(m), target)
  keyed = Equal.cong(Nat, T.Step, map => T.accept_effect(expected, world, map, used), key, a, key_identity)
  Equal.trans(T.Step, T.step(world, T.BoundToActive{k, used}), T.use_target(look, world, used), done, head,
    Equal.trans(T.Step, T.use_target(look, world, used), T.accept_effect(local, world, key, used), done, resolved,
      Equal.trans(T.Step, T.accept_effect(local, world, key, used), T.accept_effect(expected, world, key, used), done, edit,
        Equal.trans(T.Step, T.accept_effect(expected, world, key, used), T.accept_effect(expected, world, a, used), done, keyed,
          accept_result(fx, rows, U.changed_rows(r), a, n, used, replacement_key, replaced, quiet)))))

def operations_match(+i: K.Edit, -n: Nat) -> {E.ref_op(B.edit(i), n) == Q.admit_token(R.edit(i), n) : C.BoundCursorAction}:
  match i:
    case K.TypedHeight{_}:
      {==}
    case K.TypedUndo{}:
      {==}
    case K.TypedRedo{}:
      {==}

def after_roster(+r: U.RoutedEdit, -a: Nat, -j: Nat, -n: Nat, -i: K.Edit) ->
    {Q.after_bound(U.expect_roster(r), a, j, n, R.edit(i)) == ref_step(edited_out(a, j, n, i, r)) :
      Maybe<&2, Q.EpisodeAdvance>}:
  match r:
    case U.Routed{_, E.ResultAt{_, +status}, rows}:
      Equal.cong(Nat, Maybe<&2, Q.EpisodeAdvance>, clock =>
        Some{Q.NextEpisode{V.ref_world(a, j, clock, rows), Q.BoundEffectObserved{a, R.edit(i), E.ref_status(status)}}},
        Q.ordinal_after(E.ref_status(status), n), next_serial(status, n), clock_matches(status, n))

def reference_after(-a: Nat, -j: Nat, -n: Nat, -rows: List<&2, V.LogicalMap>, -k: Nat, -i: K.Edit, +r: U.RoutedEdit,
    hit: {Nat.is_eq(a, k) == True{} : Bool},
    routed: {Q.reference_visit(V.cursors(rows), a, E.ref_op(B.edit(i), n)) == U.expect_roster(r) : Maybe<&2, Q.RosterEffect>},
    op_eq: {E.ref_op(B.edit(i), n) == Q.admit_token(R.edit(i), n) : C.BoundCursorAction}) ->
    {Q.reference_step(V.ref_world(a, j, n, rows), Q.AlreadyBound{k, R.edit(i)}) == ref_step(edited_out(a, j, n, i, r)) :
      Maybe<&2, Q.EpisodeAdvance>}:
  -maps = V.cursors(rows)
  -old_op = E.ref_op(B.edit(i), n)
  -new_op = Q.admit_token(R.edit(i), n)
  -seen = Q.reference_visit(maps, a, new_op)
  -mid = Q.after_bound(seen, a, j, n, R.edit(i))
  +s = {E.status_of(U.effect(r)) : T.Status}
  -target = ref_step(edited_out(a, j, n, i, r))
  located = Equal.trans(Maybe<&2, Q.RosterEffect>, seen, Q.reference_visit(maps, a, old_op), U.expect_roster(r),
    Equal.cong(C.BoundCursorAction, Maybe<&2, Q.RosterEffect>, o => Q.reference_visit(maps, a, o),
      new_op, old_op, Equal.sym(C.BoundCursorAction, old_op, new_op, op_eq)), routed)
  Equal.trans(Maybe<&2, Q.EpisodeAdvance>, Q.advance_bound(Nat.is_eq(a, k), a, j, n, maps, R.edit(i)), mid, target,
    Equal.cong(Bool, Maybe<&2, Q.EpisodeAdvance>, b => Q.advance_bound(b, a, j, n, maps, R.edit(i)),
      Nat.is_eq(a, k), True{}, hit),
    Equal.trans(Maybe<&2, Q.EpisodeAdvance>, mid, Q.after_bound(U.expect_roster(r), a, j, n, R.edit(i)), target,
      Equal.cong(Maybe<&2, Q.RosterEffect>, Maybe<&2, Q.EpisodeAdvance>, got => Q.after_bound(got, a, j, n, R.edit(i)),
        seen, U.expect_roster(r), located),
      after_roster(r, a, j, n, i)))

def bound_witness(+a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, -seeds: List<&2, K.SeedMap>, +k: Nat,
    +i: K.Edit, witness: U.Witness(rows, seeds, a, B.edit(i), n),
    scope: {Nat.is_eq(k, a) == True{} : Bool}, active_known: {K.known(seeds, a) == True{} : Bool}) ->
    Witness(a, j, n, rows, seeds, K.AlreadyActive{k, i}):
  (+r, (found, (replaced, (ref, (edit_done, (selected_key, (shaped, (budget, (quiet, replacement_key))))))))) = witness
  +hit = {Nat.is_eq(a, k) : Bool}
  -goal = Witness(a, j, n, rows, seeds, K.AlreadyActive{k, i})
  ok = Equal.trans(Bool, hit, Nat.is_eq(k, a), True{}, N.eq_order(a, k), scope)
  S.unpack({hit == True{} : Bool}, {hit == True{} : Bool}, goal, H.copy_true(hit, ok), tape_ok => ref_ok =>
    (edited_out(a, j, n, i, r),
      (tape_completion(a, n, rows, k, i, r, tape_ok, found, edit_done, selected_key, replacement_key, replaced, quiet),
        (reference_after(a, j, n, rows, k, i, r, ref_ok, ref, operations_match(i, n)),
          (feedback_matches(a, i, E.status_of(U.effect(r))), ({==}, (shaped, (budget, active_known))))))))

def prove_step(+a: Nat, +j: Nat, +n: Nat, +rows: List<&2, V.LogicalMap>, +seeds: List<&2, K.SeedMap>,
    i: K.Input, shaped: {H.shape(rows, seeds) == True{} : Bool}, budget: {H.caps(rows) == True{} : Bool},
    valid: {K.valid_roster(seeds) == True{} : Bool}, active_known: {K.known(seeds, a) == True{} : Bool},
    scope: {permits(seeds, a, i) == True{} : Bool}) -> Witness(a, j, n, rows, seeds, i):
  match i:
    case K.SettledOpen{k}:
      open_witness(a, j, n, rows, seeds, k, shaped, budget, scope)
    case K.AlreadyActive{k, +op}:
      +seen = {K.known(seeds, a) : Bool}
      -goal = Witness(a, j, n, rows, seeds, i)
      S.unpack({seen == True{} : Bool}, {seen == True{} : Bool}, goal, H.copy_true(seen, active_known),
        lookup => continuity =>
        bound_witness(a, j, n, rows, seeds, k, op,
          U.route(rows, seeds, a, B.edit(op), n, shaped, budget, valid, lookup), scope, continuity))
