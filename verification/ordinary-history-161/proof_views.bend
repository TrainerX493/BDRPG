import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/bound_cursor_candidate.bend as C
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/reference_boundary.bend as R
import ./proof_split.bend as P

# A proof carrier for corresponding states, not a third executor.
type LogicalMap is Data:
  AtFrame{key: Nat, door: U32, past: List<&2, T.Frame>, current: T.Frame,
    future: List<&2, T.Frame>}

def to_frame(x: T.Frame) -> C.CursorFrame:
  T.AuthoredHeight{T.FrameToken{id}, T.RevisionTag{rev}, h} = x
  C.HeightFrame{id, rev, h}

def to_frames(xs: List<&2, T.Frame>) -> List<&2, C.CursorFrame>:
  K.map_data(T.Frame, C.CursorFrame, to_frame, xs)

def physical_map(x: LogicalMap) -> T.MapTape:
  AtFrame{k, d, p, n, f} = x
  P.tape(k, d, p, n, f)

def logical_map(x: LogicalMap) -> C.CursorMap:
  AtFrame{k, d, p, n, f} = x
  C.MapCursor{k, d, to_frames(p), to_frame(n), to_frames(f)}

def actual_view(x: LogicalMap) -> A.MapView:
  AtFrame{k, d, p, n, f} = x
  P.expected_map(k, d, p, n, f)

def tapes(rows: List<&2, LogicalMap>) -> List<&2, T.MapTape>:
  K.map_data(LogicalMap, T.MapTape, physical_map, rows)

def cursors(rows: List<&2, LogicalMap>) -> List<&2, C.CursorMap>:
  K.map_data(LogicalMap, C.CursorMap, logical_map, rows)

def views(rows: List<&2, LogicalMap>) -> List<&2, A.MapView>:
  K.map_data(LogicalMap, A.MapView, actual_view, rows)

def tape_world(active: Nat, serial: Nat, rows: List<&2, LogicalMap>) -> T.Session:
  T.TapeSession{active, serial, tapes(rows)}

def ref_world(active: Nat, inspected: Nat, serial: Nat, rows: List<&2, LogicalMap>) -> Q.EpisodeState:
  Q.RunningEpisode{active, inspected, serial, cursors(rows)}

def cons_equal(-A0: Data, -a: A0, -b: A0, -s: List<&2, A0>, -t: List<&2, A0>,
    head: {a == b : A0}, tail: {s == t : List<&2, A0>}) -> {a <> s == b <> t : List<&2, A0>}:
  Equal.trans(List<&2, A0>, a <> s, b <> s, b <> t,
    Equal.cong(A0, List<&2, A0>, x => x <> s, a, b, head),
    Equal.cong(List<&2, A0>, List<&2, A0>, xs => b <> xs, s, t, tail))

def frame_match(+f: T.Frame) -> {B.frame(f) == R.frame(to_frame(f)) : K.Frame}:
  match f:
    case T.AuthoredHeight{T.FrameToken{_}, T.RevisionTag{_}, _}:
      {==}

def frame_list_match(+xs: List<&2, T.Frame>) ->
    {K.map_data(T.Frame, K.Frame, B.frame, xs) ==
      K.map_data(C.CursorFrame, K.Frame, R.frame, to_frames(xs)) : List<&2, K.Frame>}:
  match xs:
    case Nil{}:
      {==}
    case +x <> +tail:
      cons_equal(K.Frame, B.frame(x), R.frame(to_frame(x)),
        K.map_data(T.Frame, K.Frame, B.frame, tail),
        K.map_data(C.CursorFrame, K.Frame, R.frame, to_frames(tail)),
        frame_match(x), frame_list_match(tail))

def empty_match(+xs: List<&2, T.Frame>) ->
    {List.is_empty(&2, T.Frame, xs) == List.is_empty(&2, C.CursorFrame, to_frames(xs)) : Bool}:
  match xs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def fields_equal(-k: Nat, -d: U32, -p: List<&2, K.Frame>, -q: List<&2, K.Frame>,
    -n: K.Frame, -m: K.Frame, -f: List<&2, K.Frame>, -g: List<&2, K.Frame>,
    -u: Bool, -v: Bool, -r: Bool, -s: Bool,
    past: {p == q : List<&2, K.Frame>}, head: {n == m : K.Frame}, future: {f == g : List<&2, K.Frame>},
    undo: {u == v : Bool}, redo: {r == s : Bool}) ->
    {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, q, m, g, v, s} : K.MapView}:
  %past : {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, _, m, g, v, s} : K.MapView}
  %head : {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, p, _, g, v, s} : K.MapView}
  %future : {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, p, n, _, v, s} : K.MapView}
  %undo : {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, p, n, f, _, s} : K.MapView}
  %redo : {K.MapSnapshot{k, d, p, n, f, u, r} == K.MapSnapshot{k, d, p, n, f, u, _} : K.MapView}
  {==}

def map_view_match(+row: LogicalMap) ->
    {B.map_view(actual_view(row)) == R.map_view(C.readback_map(logical_map(row))) : K.MapView}:
  match row:
    case AtFrame{k, d, +p, +n, +f}:
      -pt = to_frames(p)
      -ft = to_frames(f)
      fields_equal(k, d,
        K.map_data(T.Frame, K.Frame, B.frame, p), K.map_data(C.CursorFrame, K.Frame, R.frame, pt),
        B.frame(n), R.frame(to_frame(n)),
        K.map_data(T.Frame, K.Frame, B.frame, f), K.map_data(C.CursorFrame, K.Frame, R.frame, ft),
        Bool.not(List.is_empty(&2, T.Frame, p)), Bool.not(List.is_empty(&2, C.CursorFrame, pt)),
        Bool.not(List.is_empty(&2, T.Frame, f)), Bool.not(List.is_empty(&2, C.CursorFrame, ft)),
        frame_list_match(p), frame_match(n), frame_list_match(f),
        Equal.cong(Bool, Bool, Bool.not, List.is_empty(&2, T.Frame, p), List.is_empty(&2, C.CursorFrame, pt), empty_match(p)),
        Equal.cong(Bool, Bool, Bool.not, List.is_empty(&2, T.Frame, f), List.is_empty(&2, C.CursorFrame, ft), empty_match(f)))

def map_observes(+row: LogicalMap) ->
    {A.read_map(physical_map(row)) == Some{actual_view(row)} : Maybe<&2, A.MapView>}:
  match row:
    case AtFrame{k, d, p, n, f}:
      P.map_image(k, d, p, n, f)

def map_list_match(+rows: List<&2, LogicalMap>) ->
    {K.map_data(A.MapView, K.MapView, B.map_view, views(rows)) ==
      K.map_data(C.MapCursorReadback, K.MapView, R.map_view, C.readback_peers(cursors(rows))) : List<&2, K.MapView>}:
  match rows:
    case Nil{}:
      {==}
    case +row <> +tail:
      cons_equal(K.MapView, B.map_view(actual_view(row)), R.map_view(C.readback_map(logical_map(row))),
        K.map_data(A.MapView, K.MapView, B.map_view, views(tail)),
        K.map_data(C.MapCursorReadback, K.MapView, R.map_view, C.readback_peers(cursors(tail))),
        map_view_match(row), map_list_match(tail))

def join_views(first: Maybe<&2, A.MapView>, rest: Maybe<&2, List<&2, A.MapView>>) ->
    Maybe<&2, List<&2, A.MapView>>:
  do Maybe<&2, List<&2, A.MapView>>:
    row : A.MapView <- first
    peers : List<&2, A.MapView> <- rest
    return row <> peers

def maps_observe(+rows: List<&2, LogicalMap>) ->
    {A.read_maps(tapes(rows)) == Some{views(rows)} : Maybe<&2, List<&2, A.MapView>>}:
  match rows:
    case Nil{}:
      {==}
    case +row <> +tail:
      -mp = A.read_map(physical_map(row))
      -tp = A.read_maps(tapes(tail))
      -mr = {Some{actual_view(row)} : Maybe<&2, A.MapView>}
      -tr = {Some{views(tail)} : Maybe<&2, List<&2, A.MapView>>}
      Equal.trans(Maybe<&2, List<&2, A.MapView>>, join_views(mp, tp), join_views(mr, tp), join_views(mr, tr),
        Equal.cong(Maybe<&2, A.MapView>, Maybe<&2, List<&2, A.MapView>>, x => join_views(x, tp),
          mp, mr, map_observes(row)),
        Equal.cong(Maybe<&2, List<&2, A.MapView>>, Maybe<&2, List<&2, A.MapView>>, x => join_views(mr, x),
          tp, tr, maps_observe(tail)))

def with_snapshot(maps: Maybe<&2, List<&2, A.MapView>>, a: Nat) -> Maybe<&2, A.Snapshot>:
  do Maybe<&2, A.Snapshot>:
    rows : List<&2, A.MapView> <- maps
    return A.ViewSession{a, rows}

def observe_state(+a: Nat, -serial: Nat, +rows: List<&2, LogicalMap>) ->
    {A.read_state(tape_world(a, serial, rows)) == Some{A.ViewSession{a, views(rows)}} : Maybe<&2, A.Snapshot>}:
  Equal.cong(Maybe<&2, List<&2, A.MapView>>, Maybe<&2, A.Snapshot>, ms => with_snapshot(ms, a),
    A.read_maps(tapes(rows)), Some{views(rows)}, maps_observe(rows))

def snapshots(+a: Nat, -inspected: Nat, -serial: Nat, +rows: List<&2, LogicalMap>) ->
    {B.snapshot(A.ViewSession{a, views(rows)}) ==
      R.snapshot(Q.snapshot(ref_world(a, inspected, serial, rows))) : K.Snapshot}:
  Equal.cong(List<&2, K.MapView>, K.Snapshot, maps => K.ActiveSnapshot{a, maps},
    K.map_data(A.MapView, K.MapView, B.map_view, views(rows)),
    K.map_data(C.MapCursorReadback, K.MapView, R.map_view, C.readback_peers(cursors(rows))),
    map_list_match(rows))
