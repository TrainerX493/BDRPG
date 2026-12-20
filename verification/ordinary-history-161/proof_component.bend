import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/component_type.bend as L
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/reference_boundary.bend as R
import ./proof_seed.bend as S
import ./proof_views.bend as V
import ./proof_shape.bend as H
import ./proof_rows.bend as P
import ./proof_history.bend as X

def with_initial(first: K.Snapshot, observed: Maybe<&2, List<&2, K.Row>>) -> Maybe<&2, K.Episode>:
  do Maybe<&2, K.Episode>:
    tail : List<&2, K.Row> <- observed
    return K.OrderedEpisode{first, tail}

def tape_finished(first: Maybe<&2, A.Snapshot>, raw: Maybe<&2, List<&2, A.Row>>) -> Maybe<&2, A.Episode>:
  do Maybe<&2, A.Episode>:
    view : A.Snapshot <- first
    tail : List<&2, A.Row> <- raw
    return A.TapeEpisode{view, tail}

def normalize_tape_episode(-first: A.Snapshot, +raw: Maybe<&2, List<&2, A.Row>>) ->
    {B.observed_episode(tape_finished(Some{first}, raw)) ==
      with_initial(B.snapshot(first), P.normalize_tape(raw)) : Maybe<&2, K.Episode>}:
  match raw:
    case None{}:
      {==}
    case Some{_}:
      {==}

def normalize_ref_episode(-first: Q.CursorSnapshot, +raw: Maybe<&2, List<&2, Q.OrderedObservation>>) ->
    {R.observed_episode(Q.add_initial(raw, first)) ==
      with_initial(R.snapshot(first), P.normalize_ref(raw)) : Maybe<&2, K.Episode>}:
  match raw:
    case None{}:
      {==}
    case Some{_}:
      {==}

def start_snapshot(a: Nat, maps: List<&2, K.SeedMap>) -> A.Snapshot:
  A.ViewSession{a, V.views(S.start_rows(maps))}

def candidate_complete(+a: Nat, +maps: List<&2, K.SeedMap>, +inputs: List<&2, K.Input>, -trace: List<&2, K.Row>,
    valid: {K.valid_seed(K.InitSession{a, maps}) == True{} : Bool},
    done: {X.actual_rows(a, 1n, S.start_rows(maps), inputs) == Some{trace} : Maybe<&2, List<&2, K.Row>>}) ->
    {B.candidate_episode(K.InitSession{a, maps}, inputs) ==
      Some{K.OrderedEpisode{B.snapshot(start_snapshot(a, maps)), trace}} : Maybe<&2, K.Episode>}:
  +initial = {K.InitSession{a, maps} : K.Seed}
  +rs = {S.start_rows(maps) : List<&2, V.LogicalMap>}
  -s = V.tape_world(a, 1n, rs)
  -raw_start = T.start(B.seed(initial))
  -known_start = {Some{s} : Maybe<&2, T.Session>}
  -i = X.tape_inputs(inputs)
  +raw = {A.read_steps(X.tape_inputs(inputs), V.tape_world(a, 1n, rs)) : Maybe<&2, List<&2, A.Row>>}
  -raw_first = A.read_state(s)
  -f = start_snapshot(a, maps)
  -actual = B.candidate_episode(initial, inputs)
  -y0 = B.observed_episode(A.from_start(known_start, i))
  -y1 = B.observed_episode(tape_finished(Some{f}, raw))
  -y2 = with_initial(B.snapshot(f), P.normalize_tape(raw))
  -goal = {Some{K.OrderedEpisode{B.snapshot(f), trace}} : Maybe<&2, K.Episode>}
  p = Equal.cong(Maybe<&2, T.Session>, Maybe<&2, K.Episode>, before => B.observed_episode(A.from_start(before, i)),
    raw_start, known_start, S.tape_start(initial, valid))
  q = Equal.cong(Maybe<&2, A.Snapshot>, Maybe<&2, K.Episode>, before => B.observed_episode(tape_finished(before, raw)),
    raw_first, Some{f}, V.observe_state(a, 1n, rs))
  v = Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, K.Episode>, rows => with_initial(B.snapshot(f), rows),
    P.normalize_tape(raw), Some{trace}, done)
  Equal.trans(Maybe<&2, K.Episode>, actual, y0, goal, p,
    Equal.trans(Maybe<&2, K.Episode>, y0, y1, goal, q,
      Equal.trans(Maybe<&2, K.Episode>, y1, y2, goal, normalize_tape_episode(f, raw), v)))

def ref_from(+s: Q.EpisodeState, inputs: List<&2, Q.EpisodeInput>) -> Maybe<&2, K.Episode>:
  R.observed_episode(Q.add_initial(Q.reference_prefixes(inputs, Some{s}), Q.snapshot(s)))

def reference_complete(+a: Nat, +maps: List<&2, K.SeedMap>, +inputs: List<&2, K.Input>, -trace: List<&2, K.Row>,
    done: {X.expected_rows(a, a, 1n, S.start_rows(maps), inputs) == Some{trace} : Maybe<&2, List<&2, K.Row>>}) ->
    {R.expected_episode(K.InitSession{a, maps}, inputs) ==
      Some{K.OrderedEpisode{B.snapshot(start_snapshot(a, maps)), trace}} : Maybe<&2, K.Episode>}:
  +initial = {K.InitSession{a, maps} : K.Seed}
  +rs = {S.start_rows(maps) : List<&2, V.LogicalMap>}
  -s = V.ref_world(a, a, 1n, rs)
  -i = X.ref_inputs(inputs)
  -raw_s = Q.seed_state(R.seed(initial))
  +raw = {Q.reference_prefixes(X.ref_inputs(inputs), Some{V.ref_world(a, a, 1n, rs)}) : Maybe<&2, List<&2, Q.OrderedObservation>>}
  -f = Q.snapshot(s)
  -actual = R.expected_episode(initial, inputs)
  -y0 = ref_from(s, i)
  -y1 = with_initial(R.snapshot(f), P.normalize_ref(raw))
  -y2 = {Some{K.OrderedEpisode{R.snapshot(f), trace}} : Maybe<&2, K.Episode>}
  -obs = B.snapshot(start_snapshot(a, maps))
  -goal = {Some{K.OrderedEpisode{obs, trace}} : Maybe<&2, K.Episode>}
  p = Equal.cong(Q.EpisodeState, Maybe<&2, K.Episode>, before => ref_from(before, i),
    raw_s, s, S.reference_start(initial))
  q = normalize_ref_episode(f, raw)
  u = Equal.cong(Maybe<&2, List<&2, K.Row>>, Maybe<&2, K.Episode>, rows => with_initial(R.snapshot(f), rows),
    P.normalize_ref(raw), Some{trace}, done)
  v = Equal.cong(K.Snapshot, Maybe<&2, K.Episode>, start => Some{K.OrderedEpisode{start, trace}},
    R.snapshot(f), obs, Equal.sym(K.Snapshot, obs, R.snapshot(f), V.snapshots(a, a, 1n, rs)))
  Equal.trans(Maybe<&2, K.Episode>, actual, y0, goal, p,
    Equal.trans(Maybe<&2, K.Episode>, y0, y1, goal, q,
      Equal.trans(Maybe<&2, K.Episode>, y1, y2, goal, u, v)))

def complete(-actual: Maybe<&2, K.Episode>, -expected: Maybe<&2, K.Episode>, -same: K.Episode,
    a: {actual == Some{same} : Maybe<&2, K.Episode>}, e: {expected == Some{same} : Maybe<&2, K.Episode>}) ->
    L.both_complete(actual, expected):
  %Equal.sym(Maybe<&2, K.Episode>, actual, Some{same}, a) : L.both_complete(_, expected)
  %Equal.sym(Maybe<&2, K.Episode>, expected, Some{same}, e) : L.both_complete(Some{same}, _)
  {==}

def use_history(+a: Nat, +maps: List<&2, K.SeedMap>, +inputs: List<&2, K.Input>,
    -admission: {K.admitted(K.InitSession{a, maps}, inputs) == True{} : Bool},
    valid: {K.valid_seed(K.InitSession{a, maps}) == True{} : Bool},
    proof: X.Witness(a, a, 1n, S.start_rows(maps), inputs)) ->
    L.OrdinaryNoInspectComponent(K.InitSession{a, maps}, inputs, admission):
  (trace, (tape, ref)) = proof
  -initial = {K.InitSession{a, maps} : K.Seed}
  -shared = {K.OrderedEpisode{B.snapshot(start_snapshot(a, maps)), trace} : K.Episode}
  complete(B.candidate_episode(initial, inputs), R.expected_episode(initial, inputs), shared,
    candidate_complete(a, maps, inputs, trace, valid, tape), reference_complete(a, maps, inputs, trace, ref))

# Sole premise is the original independent admission; both real computations
# are proved Some of the same complete observed prefix, not merely equal None.
def prove(+initial: K.Seed, +inputs: List<&2, K.Input>,
    admission: {K.admitted(initial, inputs) == True{} : Bool}) ->
    L.OrdinaryNoInspectComponent(initial, inputs, admission):
  match initial:
    case K.InitSession{+a, +maps}:
      +valid_seed = {K.valid_seed(initial) : Bool}
      +accepted = {K.admits_actions(inputs, maps, a) : Bool}
      +valid_maps = {K.valid_roster(maps) : Bool}
      +known = {K.known(maps, a) : Bool}
      +rs = {S.start_rows(maps) : List<&2, V.LogicalMap>}
      -goal = L.OrdinaryNoInspectComponent(initial, inputs, admission)
      S.unpack({valid_seed == True{} : Bool}, {accepted == True{} : Bool}, goal,
        H.split_true(valid_seed, accepted, admission), v0 => acts =>
        S.unpack({valid_seed == True{} : Bool}, {valid_seed == True{} : Bool}, goal,
          H.copy_true(valid_seed, v0), for_cand => for_trace =>
          S.unpack({valid_maps == True{} : Bool}, {known == True{} : Bool}, goal,
            H.split_true(valid_maps, known, for_trace), map_ok => active_ok =>
            use_history(a, maps, inputs, admission, for_cand,
              X.histories(inputs, a, a, 1n, rs, maps, H.start_shape(maps), H.start_caps(maps), map_ok, active_ok, acts)))))
