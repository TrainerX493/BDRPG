import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/component_type.bend as L
import ./approved/sources/tape_subject.bend as T
import ./approved/sources/tape_observe.bend as A
import ./approved/sources/tape_boundary.bend as B
import ./approved/sources/ordered_cursor_prefix.bend as Q
import ./approved/sources/bound_cursor_candidate.bend as C
import ./approved/sources/reference_boundary.bend as R
import ./proof_split.bend as P
import ./proof_numbers.bend as N
import ./proof_views.bend as V

def start_row(x: K.SeedMap) -> V.LogicalMap:
  K.InitMap{k, d, h} = x
  V.AtFrame{k, d, Nil{}, T.seed_frame(h, 0n), Nil{}}

def start_rows(rows: List<&2, K.SeedMap>) -> List<&2, V.LogicalMap>:
  K.map_data(K.SeedMap, V.LogicalMap, start_row, rows)

def seed_to_reference(rows: List<&2, K.SeedMap>) -> List<&2, Q.InitialCursorMap>:
  K.map_data(K.SeedMap, Q.InitialCursorMap, R.seed_map, rows)

def seed_to_tape(rows: List<&2, K.SeedMap>) -> List<&2, T.SeedMap>:
  K.map_data(K.SeedMap, T.SeedMap, B.seed_map, rows)

def reference_roster(+rows: List<&2, K.SeedMap>) ->
    {Q.seed_rows(seed_to_reference(rows)) == V.cursors(start_rows(rows)) : List<&2, C.CursorMap>}:
  match rows:
    case Nil{}:
      {==}
    case K.InitMap{k, d, h} <> +rest:
      -row = V.logical_map(start_row(K.InitMap{k, d, h}))
      Equal.cong(List<&2, C.CursorMap>, List<&2, C.CursorMap>, tail => row <> tail,
        Q.seed_rows(seed_to_reference(rest)), V.cursors(start_rows(rest)), reference_roster(rest))

def ref_initial(seed: K.Seed) -> Q.EpisodeState:
  K.InitSession{+a, rows} = seed
  V.ref_world(a, a, 1n, start_rows(rows))

def tape_initial(seed: K.Seed) -> T.Session:
  K.InitSession{a, rows} = seed
  V.tape_world(a, 1n, start_rows(rows))

def reference_start(+seed: K.Seed) ->
    {Q.seed_state(R.seed(seed)) == ref_initial(seed) : Q.EpisodeState}:
  match seed:
    case K.InitSession{+active, +ms}:
      Equal.cong(List<&2, C.CursorMap>, Q.EpisodeState, maps => Q.RunningEpisode{active, active, 1n, maps},
        Q.seed_rows(seed_to_reference(ms)), V.cursors(start_rows(ms)), reference_roster(ms))

def prefer_seen(+hit: Bool, here: T.MapTape, +rest: Maybe<&2, T.MapTape>) ->
    {Maybe.is_some(&2, T.MapTape, T.prefer_map(hit, here, rest)) ==
      Bool.or(hit, Maybe.is_some(&2, T.MapTape, rest)) : Bool}:
  match hit:
    case False{}:
      {==}
    case True{}:
      {==}

def seen(+rows: List<&2, K.SeedMap>, +key: Nat) ->
    {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), key)) ==
      K.known(rows, key) : Bool}:
  match rows:
    case Nil{}:
      {==}
    case K.InitMap{+k, +d, +h} <> +rest:
      +row = {V.physical_map(start_row(K.InitMap{k, d, h})) : T.MapTape}
      +later = {T.find_map(V.tapes(start_rows(rest)), key) : Maybe<&2, T.MapTape>}
      +hit = {Nat.is_eq(k, key) : Bool}
      -found = T.find_map(V.tapes(start_rows(rows)), key)
      -later_seen = Maybe.is_some(&2, T.MapTape, later)
      Equal.trans(Bool, Maybe.is_some(&2, T.MapTape, found), Bool.or(hit, later_seen), K.known(rows, key),
        prefer_seen(hit, row, later),
        Equal.cong(Bool, Bool, b => Bool.or(hit, b), later_seen, K.known(rest, key), seen(rest, key)))

def none_is_not_some(+found: Maybe<&2, T.MapTape>) ->
    {Maybe.is_none(&2, T.MapTape, found) == Bool.not(Maybe.is_some(&2, T.MapTape, found)) : Bool}:
  match found:
    case None{}:
      {==}
    case Some{_}:
      {==}

def not_seen(+rows: List<&2, K.SeedMap>, +key: Nat) ->
    {Maybe.is_none(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), key)) ==
      Bool.not(K.known(rows, key)) : Bool}:
  +lookup = {T.find_map(V.tapes(start_rows(rows)), key) : Maybe<&2, T.MapTape>}
  -hit = Maybe.is_some(&2, T.MapTape, lookup)
  Equal.trans(Bool, Maybe.is_none(&2, T.MapTape, lookup), Bool.not(hit), Bool.not(K.known(rows, key)),
    none_is_not_some(lookup), Equal.cong(Bool, Bool, Bool.not, hit, K.known(rows, key), seen(rows, key)))

def both(+a: Bool, +b: Bool, pa: {a == True{} : Bool}, pb: {b == True{} : Bool}) ->
    {Bool.and(a, b) == True{} : Bool}:
  Equal.trans(Bool, Bool.and(a, b), b, True{},
    Equal.cong(Bool, Bool, x => Bool.and(x, b), a, True{}, pa), pb)

def guard(+d: U32, +h: U32, door: {U32.is_lt(0, d) == True{} : Bool},
    gap: {U32.is_lt(d, h) == True{} : Bool}, top: {U32.is_le(h, 100000) == True{} : Bool}) ->
    {Bool.and(U32.is_gt(d, 0), T.accepts_height(d, h)) == True{} : Bool}:
  p = Equal.trans(Bool, U32.is_gt(d, 0), U32.is_lt(0, d), True{}, N.gt_lt(d, 0), door)
  q = Equal.trans(Bool, T.accepts_height(d, h), C.height_v1(d, h), True{},
    N.authored_agrees(d, h), both(U32.is_lt(d, h), U32.is_le(h, 100000), gap, top))
  both(U32.is_gt(d, 0), T.accepts_height(d, h), p, q)

def active_guard(+rows: List<&2, K.SeedMap>, +k: Nat, e: {K.known(rows, k) == True{} : Bool}) ->
    {Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), k)) == True{} : Bool}:
  Equal.trans(Bool, Maybe.is_some(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), k)),
    K.known(rows, k), True{}, seen(rows, k), e)

def absent_guard(+rows: List<&2, K.SeedMap>, +k: Nat, e: {Bool.not(K.known(rows, k)) == True{} : Bool}) ->
    {Maybe.is_none(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), k)) == True{} : Bool}:
  Equal.trans(Bool, Maybe.is_none(&2, T.MapTape, T.find_map(V.tapes(start_rows(rows)), k)),
    Bool.not(K.known(rows, k)), True{}, not_seen(rows, k), e)

def unpack(-A0: Type, -B0: Type, -P0: Type, both: A0 & B0, next: A0 -> B0 -> P0) -> P0:
  (a, b) = both
  next(a, b)

def roster_and(+a: Bool, +b: Bool, e: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool} & {b == True{} : Bool}:
  match a:
    case True{}:
      ({==}, e)
    case False{}:
      N.absurd({False{} == True{} : Bool} & {b == True{} : Bool}, e)

def start_one(+k: Nat, +d: U32, +h: U32, +rest: List<&2, K.SeedMap>,
    good: {Bool.and(U32.is_gt(d, 0), T.accepts_height(d, h)) == True{} : Bool},
    unique: {Maybe.is_none(&2, T.MapTape, T.find_map(V.tapes(start_rows(rest)), k)) == True{} : Bool},
    tail: {T.seed_maps(seed_to_tape(rest)) == Some{V.tapes(start_rows(rest))} : Maybe<&2, List<&2, T.MapTape>>}) ->
    {T.seed_maps(seed_to_tape(K.InitMap{k, d, h} <> rest)) ==
      Some{V.tapes(start_rows(K.InitMap{k, d, h} <> rest))} : Maybe<&2, List<&2, T.MapTape>>}:
  -before = T.seed_maps(seed_to_tape(rest))
  -later = V.tapes(start_rows(rest))
  -expect = {Some{later} : Maybe<&2, List<&2, T.MapTape>>}
  -ok = Bool.and(U32.is_gt(d, 0), T.accepts_height(d, h))
  -new = Maybe.is_none(&2, T.MapTape, T.find_map(later, k))
  -wanted = {Some{V.tapes(start_rows(K.InitMap{k, d, h} <> rest))} : Maybe<&2, List<&2, T.MapTape>>}
  -a = T.insert_seed(expect, ok, k, d, h)
  -b = T.initial_tape(new, k, d, h, later)
  Equal.trans(Maybe<&2, List<&2, T.MapTape>>, T.insert_seed(before, ok, k, d, h), a, wanted,
    Equal.cong(Maybe<&2, List<&2, T.MapTape>>, Maybe<&2, List<&2, T.MapTape>>,
      m => T.insert_seed(m, ok, k, d, h), before, expect, tail),
    Equal.trans(Maybe<&2, List<&2, T.MapTape>>, a, b, wanted,
      Equal.cong(Bool, Maybe<&2, List<&2, T.MapTape>>, flag => T.insert_seed(expect, flag, k, d, h), ok, True{}, good),
      Equal.cong(Bool, Maybe<&2, List<&2, T.MapTape>>, flag => T.initial_tape(flag, k, d, h, later), new, True{}, unique)))

def tape_roster(+rows: List<&2, K.SeedMap>, valid: {K.valid_roster(rows) == True{} : Bool}) ->
    {T.seed_maps(seed_to_tape(rows)) == Some{V.tapes(start_rows(rows))} : Maybe<&2, List<&2, T.MapTape>>}:
  match rows:
    case Nil{}:
      {==}
    case K.InitMap{+k, +d, +h} <> +rest:
      +d_ok = {U32.is_lt(0, d) : Bool}
      +h_ok = {U32.is_lt(d, h) : Bool}
      +mx_ok = {U32.is_le(h, 100000) : Bool}
      +new = {Bool.not(K.known(rest, k)) : Bool}
      +tail_ok = {K.valid_roster(rest) : Bool}
      +last = {Bool.and(new, tail_ok) : Bool}
      +bounds = {Bool.and(mx_ok, last) : Bool}
      +walls = {Bool.and(h_ok, bounds) : Bool}
      -goal = {T.seed_maps(seed_to_tape(rows)) == Some{V.tapes(start_rows(rows))} : Maybe<&2, List<&2, T.MapTape>>}
      unpack({d_ok == True{} : Bool}, {walls == True{} : Bool}, goal, roster_and(d_ok, walls, valid), vd => vw =>
        unpack({h_ok == True{} : Bool}, {bounds == True{} : Bool}, goal, roster_and(h_ok, bounds, vw), vh => vb =>
          unpack({mx_ok == True{} : Bool}, {last == True{} : Bool}, goal, roster_and(mx_ok, last, vb), vmax => vl =>
            unpack({new == True{} : Bool}, {tail_ok == True{} : Bool}, goal, roster_and(new, tail_ok, vl), vn => vt =>
              start_one(k, d, h, rest, guard(d, h, vd, vh, vmax), absent_guard(rest, k, vn),
                tape_roster(rest, vt))))))

def tape_start(+seed: K.Seed, valid: {K.valid_seed(seed) == True{} : Bool}) ->
    {T.start(B.seed(seed)) == Some{tape_initial(seed)} : Maybe<&2, T.Session>}:
  match seed:
    case K.InitSession{+a, +rows}:
      +roster_ok = {K.valid_roster(rows) : Bool}
      +active_ok = {K.known(rows, a) : Bool}
      -before = T.seed_maps(seed_to_tape(rows))
      -maps = V.tapes(start_rows(rows))
      -after = {Some{maps} : Maybe<&2, List<&2, T.MapTape>>}
      -hit = Maybe.is_some(&2, T.MapTape, T.find_map(maps, a))
      -goal = {T.start(B.seed(seed)) == Some{tape_initial(seed)} : Maybe<&2, T.Session>}
      unpack({roster_ok == True{} : Bool}, {active_ok == True{} : Bool}, goal,
        roster_and(roster_ok, active_ok, valid), ro => ak =>
        Equal.trans(Maybe<&2, T.Session>, T.start_checked(before, a), T.start_checked(after, a), Some{tape_initial(seed)},
          Equal.cong(Maybe<&2, List<&2, T.MapTape>>, Maybe<&2, T.Session>, m => T.start_checked(m, a),
            before, after, tape_roster(rows, ro)),
          Equal.cong(Bool, Maybe<&2, T.Session>, known => T.start_session(known, a, maps),
            hit, True{}, active_guard(rows, a, ak))))
