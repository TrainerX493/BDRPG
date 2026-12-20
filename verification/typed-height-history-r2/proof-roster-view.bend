import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ../wall-height-160/approved/apply_port.bend as Port
import ./books.bend as B
import ./common.bend as O
import ./composition.bend as S
import ./reference.bend as R
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-ledger.bend as L
import ./proof-map-relation.bend as M
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-present-views.bend as P

# These witness types describe the paired private model states. The proof
# below computes neither observation from the other and does not assume one.
def RosterNames(rows: List<&2, G.PairedMap>) -> Type:
  match rows:
    case Nil{}:
      Unit
    case head <> tail:
      Pair(G.NamedFrames(head), RosterNames(tail))

def known(rows: List<&2, G.PairedMap>, +key: Nat) -> Bool:
  match rows:
    case Nil{}:
      False{}
    case head <> tail:
      Bool.or(Nat.is_eq(G.key_of(head), key), known(tail, key))

def unique(rows: List<&2, G.PairedMap>) -> Bool:
  match rows:
    case Nil{}:
      True{}
    case head <> +tail:
      Bool.and(Bool.not(known(tail, G.key_of(head))), unique(tail))

def sheets(rows: List<&2, G.PairedMap>) -> List<&2, S.Sheet>:
  K.map_data(G.PairedMap, S.Sheet, row => G.sheet_of(row), rows)

def cursors(rows: List<&2, G.PairedMap>) -> List<&2, C.CursorMap>:
  K.map_data(G.PairedMap, C.CursorMap, G.cursor_of, rows)

def ghosts(rows: List<&2, G.PairedMap>) -> List<&2, R.Ghost>:
  K.map_data(G.PairedMap, R.Ghost, G.ghost_of, rows)

def right_map(row: G.PairedMap) -> K.MapView:
  R183.map_view(C.readback_map(G.cursor_of(row)))

def right_maps(rows: List<&2, G.PairedMap>) -> List<&2, K.MapView>:
  K.map_data(G.PairedMap, K.MapView, right_map, rows)

def snapshot_maps(rows: List<&2, G.PairedMap>) -> List<&2, K.MapView>:
  K.map_data(C.MapCursorReadback, K.MapView, R183.map_view, C.readback_peers(cursors(rows)))

def snapshot_maps_agree(+rows: List<&2, G.PairedMap>) ->
    {snapshot_maps(rows) == right_maps(rows) : List<&2, K.MapView>}:
  match rows:
    case Nil{}:
      {==}
    case +head <> +tail:
      Equal.cong(List<&2, K.MapView>, List<&2, K.MapView>, rest => right_map(head) <> rest,
        snapshot_maps(tail), right_maps(tail), snapshot_maps_agree(tail))

def raw_of(row: G.PairedMap) -> List<&2, Nat>:
  G.PairedCell{_, _, _, _, _, _, issued, _} = row
  A.raw_ledgers(issued, False{})

def Lookup(-row: G.PairedMap, -store: List<&2, R.Ghost>) -> Type:
  {R.issued_for(store, G.key_of(row)) == Some{raw_of(row)} : Maybe<&2, List<&2, Nat>>}

def Lookups(+rows: List<&2, G.PairedMap>, -store: List<&2, R.Ghost>) -> Type:
  match rows:
    case Nil{}:
      Unit
    case head <> tail:
      Pair(Lookup(head, store), Lookups(tail, store))

def first_lookup(+row: G.PairedMap, -tail: List<&2, R.Ghost>) -> Lookup(row, G.ghost_of(row) <> tail):
  match row:
    case G.PairedCell{+key, _, _, _, _, _, +issued, _}:
      Equal.cong(Bool, Maybe<&2, List<&2, Nat>>,
        hit => R.prefer_raw(hit, A.raw_ledgers(issued, False{}), R.issued_for(tail, key)),
        Nat.is_eq(key, key), True{}, L.nat_self(key))

def skip_lookup(+key: Nat, -owner: Nat, -raw: List<&2, Nat>, -store: List<&2, R.Ghost>,
    miss: {Nat.is_eq(key, owner) == False{} : Bool}) ->
    {R.issued_for(R.IssuedAt{owner, raw} <> store, key) == R.issued_for(store, key) :
      Maybe<&2, List<&2, Nat>>}:
  Equal.cong(Bool, Maybe<&2, List<&2, Nat>>,
    hit => R.prefer_raw(hit, raw, R.issued_for(store, key)), Nat.is_eq(key, owner), False{}, miss)

def restore_lookup(+row: G.PairedMap, -owner: Nat, -raw: List<&2, Nat>, -store: List<&2, R.Ghost>,
    miss: {Nat.is_eq(G.key_of(row), owner) == False{} : Bool}, prior: Lookup(row, store)) ->
    Lookup(row, R.IssuedAt{owner, raw} <> store):
  Equal.trans(Maybe<&2, List<&2, Nat>>, R.issued_for(R.IssuedAt{owner, raw} <> store, G.key_of(row)),
    R.issued_for(store, G.key_of(row)), Some{raw_of(row)}, skip_lookup(G.key_of(row), owner, raw, store, miss), prior)

# The actual reference recurses with its full ghost list. A previously
# visited key can be restored in front of that list without changing any
# remaining actual lookup, because uniqueness excludes it from the tail.
def restore_lookups(+rows: List<&2, G.PairedMap>, +owner: Nat, -raw: List<&2, Nat>,
    -store: List<&2, R.Ghost>, absent: {known(rows, owner) == False{} : Bool}, prior: Lookups(rows, store)) ->
    Lookups(rows, R.IssuedAt{owner, raw} <> store):
  match rows:
    case Nil{}:
      Unit{}
    case +head <> +tail:
      (here, rest) = prior
      H.use_repeat({known(rows, owner) == False{} : Bool}, Lookups(rows, R.IssuedAt{owner, raw} <> store),
        front => back =>
          (restore_lookup(head, owner, raw, store,
             F.or_first_false(Nat.is_eq(G.key_of(head), owner), known(tail, owner), front), here),
           restore_lookups(tail, owner, raw, store,
             F.or_last_false(Nat.is_eq(G.key_of(head), owner), known(tail, owner), back), rest)),
        H.duplicate_bit_equality(known(rows, owner), False{}, absent))

def roster_lookups(+rows: List<&2, G.PairedMap>, distinct: {unique(rows) == True{} : Bool}) ->
    Lookups(rows, ghosts(rows)):
  match rows:
    case Nil{}:
      Unit{}
    case G.PairedCell{+key, +door, +allowed, +now, +past, +future, +issued, +dirty} <> +tail:
      +cell = {G.PairedCell{key, door, allowed, now, past, future, issued, dirty} : G.PairedMap}
      H.use_repeat({unique(rows) == True{} : Bool}, Lookups(rows, ghosts(rows)),
        front => back =>
          (first_lookup(cell, ghosts(tail)),
           restore_lookups(tail, key, A.raw_ledgers(issued, False{}), ghosts(tail),
             F.not_true_is_false(known(tail, key),
               F.and_first(Bool.not(known(tail, key)), unique(tail), front)),
             roster_lookups(tail, F.and_last(Bool.not(known(tail, key)), unique(tail), back)))),
        H.duplicate_bit_equality(unique(rows), True{}, distinct))

def Shared(-T: Data, -left: Maybe<&2, T>, -right: Maybe<&2, T>) -> Type:
  &value: T -> Pair({left == Some{value} : Maybe<&2, T>}, {right == Some{value} : Maybe<&2, T>})

def duplicate_equality(-T: Data, -a: T, -b: T, p: {a == b : T}) -> Pair({a == b : T}, {a == b : T}):
  %p : Pair({a == _ : T}, {a == _ : T})
  ({==}, {==})

def give_shared_point(-T: Data, -left: Maybe<&2, T>, -right: Maybe<&2, T>, point: T,
    agrees: {left == right : Maybe<&2, T>},
    witnesses: Pair({left == Some{point} : Maybe<&2, T>}, {left == Some{point} : Maybe<&2, T>})) ->
    Shared(T, left, right):
  (for_left, for_right) = witnesses
  (point, (for_left, Equal.trans(Maybe<&2, T>, right, left, Some{point},
    Equal.sym(Maybe<&2, T>, left, right, agrees), for_right)))

def present_on_both(-T: Data, -left: Maybe<&2, T>, -right: Maybe<&2, T>,
    agreed: {left == right : Maybe<&2, T>}, here: P.Present(T, left)) -> Shared(T, left, right):
  (point, present) = here
  give_shared_point(T, left, right, point, agreed,
    duplicate_equality(Maybe<&2, T>, left, Some{point}, present))

def ListNamePair(-frames: List<&2, H.FramePair>, -issued: List<&2, A.IssuedPair>) -> Type:
  Pair(H.ListNames(frames, issued), H.ListNames(frames, issued))

def duplicate_name_cons(-head: H.FramePair, -tail: List<&2, H.FramePair>, -issued: List<&2, A.IssuedPair>,
    front: Pair(H.FrameNames(head, issued), H.FrameNames(head, issued)),
    back: ListNamePair(tail, issued)) -> ListNamePair(head <> tail, issued):
  (a, b) = front
  (older, newer) = back
  ((a, older), (b, newer))

def duplicate_list_names(+frames: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>,
    names: H.ListNames(frames, issued)) -> ListNamePair(frames, issued):
  match frames:
    case Nil{}:
      (Unit{}, Unit{})
    case +head <> +tail:
      (first, rest) = names
      duplicate_name_cons(head, tail, issued, H.repeat_frame_names(head, issued, first),
        duplicate_list_names(tail, issued, rest))

def left_map(+row: G.PairedMap) -> Maybe<&2, O.MapView>:
  B.view_book(G.key_of(row), G.book_of(row))

def right_observation(+row: G.PairedMap) -> Maybe<&2, O.MapView>:
  R.observed_map(right_map(row), raw_of(row))

def single_reference_align(-actual: K.MapView, -model: K.MapView, -raw: List<&2, Nat>,
    -from_book: Maybe<&2, O.MapView>, aligned: {actual == model : K.MapView},
    same: {from_book == R.observed_map(model, raw) : Maybe<&2, O.MapView>}) ->
    {from_book == R.observed_map(actual, raw) : Maybe<&2, O.MapView>}:
  Equal.trans(Maybe<&2, O.MapView>, from_book, R.observed_map(model, raw), R.observed_map(actual, raw), same,
    Equal.cong(K.MapView, Maybe<&2, O.MapView>, map => R.observed_map(map, raw), model, actual,
      Equal.sym(K.MapView, actual, model, aligned)))

def pair_map_facts(+k: Nat, -d: U32, -allowed: List<&2, U32>, +now: H.FramePair, +past: List<&2, H.FramePair>,
    +future: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>, -dirty: Bool,
    current: Pair(H.FrameNames(now, issued), H.FrameNames(now, issued)),
    older: ListNamePair(past, issued), ahead: ListNamePair(future, issued)) ->
    Shared(O.MapView, left_map(G.PairedCell{k, d, allowed, now, past, future, issued, dirty}),
      right_observation(G.PairedCell{k, d, allowed, now, past, future, issued, dirty})):
  (for_left, for_right) = current
  (left_old, right_old) = older
  (left_ahead, right_ahead) = ahead
  -empty = {Port.Protected{Nil{}, Nil{}} : Port.Remainder}
  -cell = {G.PairedCell{k, d, allowed, now, past, future, issued, dirty} : G.PairedMap}
  present_on_both(O.MapView, left_map(cell), right_observation(cell),
    single_reference_align(right_map(cell), M.embedded_reference(k, d, now, past, future),
      A.raw_ledgers(issued, False{}), left_map(cell), G.map_shape_corresponds(k, d, now, past, future),
      M.paired_map_view_agrees(k, d, now, past, future, issued, dirty, empty, for_right, right_old, right_ahead)),
    P.presented_map(k, now, past, future, issued, dirty, empty, for_left, left_old, left_ahead))

def one_map_shared(+row: G.PairedMap, names: G.NamedFrames(row)) ->
    Shared(O.MapView, left_map(row), right_observation(row)):
  match row:
    case G.PairedCell{k, d, allowed, +now, +past, +future, +issued, dirty}:
      (here, history) = names
      (older, ahead) = history
      pair_map_facts(k, d, allowed, now, past, future, issued, dirty,
        H.repeat_frame_names(now, issued, here), duplicate_list_names(past, issued, older),
        duplicate_list_names(future, issued, ahead))

def put_maps(head: Maybe<&2, O.MapView>, +tail: Maybe<&2, List<&2, O.MapView>>) ->
    Maybe<&2, List<&2, O.MapView>>:
  do Maybe<&2, List<&2, O.MapView>>:
    first : O.MapView <- head
    rest : List<&2, O.MapView> <- tail
    return first <> rest

def reference_put(map: K.MapView, raw: Maybe<&2, List<&2, Nat>>, +tail: Maybe<&2, List<&2, O.MapView>>) ->
    Maybe<&2, List<&2, O.MapView>>:
  do Maybe<&2, List<&2, O.MapView>>:
    ledger : List<&2, Nat> <- raw
    first : O.MapView <- R.observed_map(map, ledger)
    rest : List<&2, O.MapView> <- tail
    return first <> rest

def put_maps_seen(-head: Maybe<&2, O.MapView>, -tail: Maybe<&2, List<&2, O.MapView>>,
    -v: O.MapView, -vs: List<&2, O.MapView>,
    p: {head == Some{v} : Maybe<&2, O.MapView>}, q: {tail == Some{vs} : Maybe<&2, List<&2, O.MapView>>}) ->
    {put_maps(head, tail) == Some{v <> vs} : Maybe<&2, List<&2, O.MapView>>}:
  Equal.trans(Maybe<&2, List<&2, O.MapView>>, put_maps(head, tail), put_maps(Some{v}, tail), Some{v <> vs},
    Equal.cong(Maybe<&2, O.MapView>, Maybe<&2, List<&2, O.MapView>>, seen => put_maps(seen, tail),
      head, Some{v}, p),
    Equal.cong(Maybe<&2, List<&2, O.MapView>>, Maybe<&2, List<&2, O.MapView>>, seen => put_maps(Some{v}, seen),
      tail, Some{vs}, q))

def reference_put_seen(-map: K.MapView, -maybe_raw: Maybe<&2, List<&2, Nat>>, -raw: List<&2, Nat>,
    -tail: Maybe<&2, List<&2, O.MapView>>, -v: O.MapView, -vs: List<&2, O.MapView>,
    got: {maybe_raw == Some{raw} : Maybe<&2, List<&2, Nat>>},
    p: {R.observed_map(map, raw) == Some{v} : Maybe<&2, O.MapView>},
    q: {tail == Some{vs} : Maybe<&2, List<&2, O.MapView>>}) ->
    {reference_put(map, maybe_raw, tail) == Some{v <> vs} : Maybe<&2, List<&2, O.MapView>>}:
  Equal.trans(Maybe<&2, List<&2, O.MapView>>, reference_put(map, maybe_raw, tail),
    put_maps(R.observed_map(map, raw), tail), Some{v <> vs},
    Equal.cong(Maybe<&2, List<&2, Nat>>, Maybe<&2, List<&2, O.MapView>>,
      seen => reference_put(map, seen, tail), maybe_raw, Some{raw}, got),
    put_maps_seen(R.observed_map(map, raw), tail, v, vs, p, q))

def RosterMaps(-rows: List<&2, G.PairedMap>, -store: List<&2, R.Ghost>) -> Type:
  Shared(List<&2, O.MapView>, S.view_sheets(sheets(rows)), R.observed_maps(right_maps(rows), store))

def attach_row(+row: G.PairedMap, -tail: List<&2, G.PairedMap>, -store: List<&2, R.Ghost>,
    lookup: Lookup(row, store), common_head: Shared(O.MapView, left_map(row), right_observation(row)),
    common_tail: RosterMaps(tail, store)) -> RosterMaps(row <> tail, store):
  match row:
    case G.PairedCell{+k, +d, +allowed, +now, +past, +future, +issued, +dirty}:
      (v, front) = common_head
      (s_here, r_here) = front
      (vs, rest) = common_tail
      (s_tail, r_tail) = rest
      -cell = {G.PairedCell{k, d, allowed, now, past, future, issued, dirty} : G.PairedMap}
      (v <> vs,
        (put_maps_seen(left_map(cell), S.view_sheets(sheets(tail)), v, vs, s_here, s_tail),
         reference_put_seen(right_map(cell), R.issued_for(store, k), raw_of(cell),
           R.observed_maps(right_maps(tail), store), v, vs, lookup, r_here, r_tail)))

def shared_maps(+rows: List<&2, G.PairedMap>, -store: List<&2, R.Ghost>,
    names: RosterNames(rows), lookups: Lookups(rows, store)) -> RosterMaps(rows, store):
  match rows:
    case Nil{}:
      (Nil{}, ({==}, {==}))
    case +head <> +tail:
      (head_names, tail_names) = names
      (head_lookup, tail_lookups) = lookups
      attach_row(head, tail, store, head_lookup, one_map_shared(head, head_names),
        shared_maps(tail, store, tail_names, tail_lookups))

def actual_reference_view(+active: Nat, clock: Nat, +rows: List<&2, G.PairedMap>) -> Maybe<&2, O.View>:
  R.view(R183.snapshot(Q.snapshot(Q.RunningEpisode{active, active, 1n+clock, cursors(rows)})), ghosts(rows))

def active_view(active: Nat, maps: Maybe<&2, List<&2, O.MapView>>) -> Maybe<&2, O.View>:
  do Maybe<&2, O.View>:
    observed : List<&2, O.MapView> <- maps
    return O.Viewed{active, observed}

def lift_active(+active: Nat, -source: Maybe<&2, List<&2, O.MapView>>, -views: List<&2, O.MapView>,
    got: {source == Some{views} : Maybe<&2, List<&2, O.MapView>>}) ->
    {active_view(active, source) == Some{O.Viewed{active, views}} : Maybe<&2, O.View>}:
  Equal.cong(Maybe<&2, List<&2, O.MapView>>, Maybe<&2, O.View>, v => active_view(active, v),
    source, Some{views}, got)

def RosterViews(-active: Nat, -clock: Nat, -rows: List<&2, G.PairedMap>) -> Type:
  Shared(O.View, S.view(S.Current{active, sheets(rows)}), actual_reference_view(active, clock, rows))

def attach_active(+active: Nat, -clock: Nat, +rows: List<&2, G.PairedMap>,
    observed: RosterMaps(rows, ghosts(rows))) -> RosterViews(active, clock, rows):
  (+views, matches) = observed
  (s_seen, r_seen) = matches
  (O.Viewed{active, views},
    (lift_active(active, S.view_sheets(sheets(rows)), views, s_seen),
     Equal.trans(Maybe<&2, O.View>, actual_reference_view(active, clock, rows),
       R.view(K.ActiveSnapshot{active, right_maps(rows)}, ghosts(rows)), Some{O.Viewed{active, views}},
       Equal.cong(List<&2, K.MapView>, Maybe<&2, O.View>,
         rs => R.view(K.ActiveSnapshot{active, rs}, ghosts(rows)),
         snapshot_maps(rows), right_maps(rows), snapshot_maps_agree(rows)),
       lift_active(active, R.observed_maps(right_maps(rows), ghosts(rows)), views, r_seen))))

def roster_views(+active: Nat, -clock: Nat, +rows: List<&2, G.PairedMap>,
    names: RosterNames(rows), unique_rows: {unique(rows) == True{} : Bool}) -> RosterViews(active, clock, rows):
  attach_active(active, clock, rows, shared_maps(rows, ghosts(rows), names, roster_lookups(rows, unique_rows)))
