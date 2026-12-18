import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R
import ./common.bend as O

# Observer-only storage, separate from the signed #183 state and its readback.
type Ghost is Data:
  IssuedAt{key: Nat, revisions: List<&2, Nat>}

def raw_revision(frame: K.Frame) -> Nat:
  K.HeightFrame{_, K.DisplayedRevision{raw}, _} = frame
  raw

def seed_bookkeeping(maps: List<&2, K.MapView>) -> List<&2, Ghost>:
  match maps:
    case Nil{}:
      Nil{}
    case K.MapSnapshot{k, _, _, now, _, _, _} <> tail:
      IssuedAt{k, [raw_revision(now)]} <> seed_bookkeeping(tail)

def initial_bookkeeping(snapshot: K.Snapshot) -> List<&2, Ghost>:
  K.ActiveSnapshot{_, maps} = snapshot
  seed_bookkeeping(maps)

def prefer_raw(hit: Bool, raw: List<&2, Nat>, rest: Maybe<&2, List<&2, Nat>>) ->
    Maybe<&2, List<&2, Nat>>:
  match hit:
    case True{}:
      Some{raw}
    case False{}:
      rest

def issued_for(rows: List<&2, Ghost>, +key: Nat) -> Maybe<&2, List<&2, Nat>>:
  match rows:
    case Nil{}:
      None{}
    case IssuedAt{owner, raw} <> tail:
      prefer_raw(Nat.is_eq(key, owner), raw, issued_for(tail, key))

def prefer_frame(hit: Bool, frame: K.Frame, rest: Maybe<&2, K.Frame>) -> Maybe<&2, K.Frame>:
  match hit:
    case True{}:
      Some{frame}
    case False{}:
      rest

def current_for(maps: List<&2, K.MapView>, +key: Nat) -> Maybe<&2, K.Frame>:
  match maps:
    case Nil{}:
      None{}
    case K.MapSnapshot{k, _, _, current, _, _, _} <> tail:
      prefer_frame(Nat.is_eq(key, k), current, current_for(tail, key))

def finish_fresh(reused: Bool, key: Nat, fresh: Nat, prior: List<&2, Nat>,
    tail: List<&2, Ghost>) -> Maybe<&2, List<&2, Ghost>>:
  match reused:
    case True{}:
      None{}
    case False{}:
      Some{IssuedAt{key, fresh <> prior} <> tail}

def record_or_keep(hit: Bool, key: Nat, +fresh: Nat, +prior: List<&2, Nat>,
    tail: List<&2, Ghost>, later: Maybe<&2, List<&2, Ghost>>) -> Maybe<&2, List<&2, Ghost>>:
  match hit later:
    case True{} _:
      finish_fresh(O.member(prior, fresh), key, fresh, prior, tail)
    case False{} Some{rest}:
      Some{IssuedAt{key, prior} <> rest}
    case False{} None{}:
      None{}

def record(rows: List<&2, Ghost>, +owner: Nat, +fresh: Nat) -> Maybe<&2, List<&2, Ghost>>:
  match rows:
    case Nil{}:
      None{}
    case IssuedAt{+key, prior} <> +tail:
      record_or_keep(Nat.is_eq(owner, key), key, fresh, prior, tail, record(tail, owner, fresh))

def on_changed(+actual_owner: Nat, maps: List<&2, K.MapView>, prior: List<&2, Ghost>) ->
    Maybe<&2, List<&2, Ghost>>:
  do Maybe<&2, List<&2, Ghost>>:
    observed : K.Frame <- current_for(maps, actual_owner)
    fresh_bookkeeping : List<&2, Ghost> <- record(prior, actual_owner, raw_revision(observed))
    return fresh_bookkeeping

def update(decision: K.Decision, after: K.Snapshot, prior: List<&2, Ghost>) ->
    Maybe<&2, List<&2, Ghost>>:
  match decision after:
    case K.Receipt{K.UsedEdit{key, K.TypedHeight{_}}, K.Changed{}} K.ActiveSnapshot{_, maps}:
      on_changed(key, maps, prior)
    case K.Receipt{_, K.Changed{}} _:
      None{}
    case _ _:
      Some{prior}

def after_ghost(row: K.Row, prior: List<&2, Ghost>) -> Maybe<&2, List<&2, Ghost>>:
  K.OrderedRow{_, _, decision, after} = row
  update(decision, after, prior)

def frame(key: Nat, value: K.Frame, issued: List<&2, Nat>) -> Maybe<&2, O.Point>:
  K.HeightFrame{_, K.DisplayedRevision{raw}, h} = value
  O.point(U32.to_nat(h), key, raw, issued)

def edge(+key: Nat, older: K.Frame, newer: K.Frame, +issued: List<&2, Nat>) ->
    Maybe<&2, O.Edge>:
  do Maybe<&2, O.Edge>:
    left : O.Point <- frame(key, older, issued)
    right : O.Point <- frame(key, newer, issued)
    return O.FromTo{left, right}

def past_edges(frames: List<&2, K.Frame>, current: K.Frame, +key: Nat, +issued: List<&2, Nat>) ->
    Maybe<&2, List<&2, O.Edge>>:
  match frames:
    case Nil{}:
      Some{Nil{}}
    case +head <> tail:
      do Maybe<&2, List<&2, O.Edge>>:
        step : O.Edge <- edge(key, head, current, issued)
        rest : List<&2, O.Edge> <- past_edges(tail, head, key, issued)
        return step <> rest

def future_edges(frames: List<&2, K.Frame>, current: K.Frame, +key: Nat, +issued: List<&2, Nat>) ->
    Maybe<&2, List<&2, O.Edge>>:
  match frames:
    case Nil{}:
      Some{Nil{}}
    case +head <> tail:
      do Maybe<&2, List<&2, O.Edge>>:
        step : O.Edge <- edge(key, current, head, issued)
        rest : List<&2, O.Edge> <- future_edges(tail, head, key, issued)
        return step <> rest

def observed_map(map: K.MapView, +issued: List<&2, Nat>) -> Maybe<&2, O.MapView>:
  K.MapSnapshot{+key, _, past, +now, future, can_undo, can_redo} = map
  do Maybe<&2, O.MapView>:
    point : O.Point <- frame(key, now, issued)
    back : List<&2, O.Edge> <- past_edges(past, now, key, issued)
    forward : List<&2, O.Edge> <- future_edges(future, now, key, issued)
    return O.ObservedMap{key, point, back, forward, can_undo, can_redo, O.tags(issued, key)}

def map_key(map: K.MapView) -> Nat:
  K.MapSnapshot{k, _, _, _, _, _, _} = map
  k

def observed_maps(maps: List<&2, K.MapView>, +rows: List<&2, Ghost>) ->
    Maybe<&2, List<&2, O.MapView>>:
  match maps:
    case Nil{}:
      Some{Nil{}}
    case +map <> tail:
      do Maybe<&2, List<&2, O.MapView>>:
        raw : List<&2, Nat> <- issued_for(rows, map_key(map))
        head : O.MapView <- observed_map(map, raw)
        rest : List<&2, O.MapView> <- observed_maps(tail, rows)
        return head <> rest

def view(snapshot: K.Snapshot, rows: List<&2, Ghost>) -> Maybe<&2, O.View>:
  K.ActiveSnapshot{active, maps} = snapshot
  do Maybe<&2, O.View>:
    readback : List<&2, O.MapView> <- observed_maps(maps, rows)
    return O.Viewed{active, readback}

def actual(decision: K.Decision) -> Maybe<&2, O.ObservedTypedCommandResult>:
  match decision:
    case K.Receipt{K.UsedOpen{key}, status}:
      Some{O.AtMap{key, status}}
    case K.Receipt{K.UsedEdit{key, _}, status}:
      Some{O.AtMap{key, status}}
    case K.Receipt{K.NoInvocation{}, _}:
      None{}

def project_row(row: K.Row, prior: List<&2, Ghost>, after: Maybe<&2, List<&2, Ghost>>) ->
    Maybe<&2, O.Row>:
  match row after:
    case K.OrderedRow{request, read_before, result, read_after} Some{ledger}:
      do Maybe<&2, O.Row>:
        before_view : O.View <- view(read_before, prior)
        actual_result : O.ObservedTypedCommandResult <- actual(result)
        after_view : O.View <- view(read_after, ledger)
        return O.ObservedRow{request, before_view, actual_result, after_view}
    case _ None{}:
      None{}

def join_row(row: Maybe<&2, O.Row>, rest: Maybe<&2, List<&2, O.Row>>) ->
    Maybe<&2, List<&2, O.Row>>:
  match row rest:
    case Some{head} Some{tail}:
      Some{head <> tail}
    case _ _:
      None{}

def project_rows(rows: List<&2, K.Row>, ghost: Maybe<&2, List<&2, Ghost>>) ->
    Maybe<&2, List<&2, O.Row>>:
  match rows ghost:
    case Nil{} Some{_}:
      Some{Nil{}}
    case +head <> tail Some{+prior}:
      +next = {after_ghost(head, prior) : Maybe<&2, List<&2, Ghost>>}
      join_row(project_row(head, prior, next), project_rows(tail, next))
    case _ _:
      None{}

def project(raw: Maybe<&2, K.Episode>) -> Maybe<&2, O.Episode>:
  match raw:
    case Some{K.OrderedEpisode{+first, rows}}:
      +ledger = {initial_bookkeeping(first) : List<&2, Ghost>}
      do Maybe<&2, O.Episode>:
        opening : O.View <- view(first, ledger)
        history : List<&2, O.Row> <- project_rows(rows, Some{ledger})
        return O.ObservedEpisode{opening, history}
    case None{}:
      None{}

def episode(seed: K.Seed, inputs: List<&2, K.Input>) -> Maybe<&2, O.Episode>:
  project(R.expected_episode(seed, inputs))
