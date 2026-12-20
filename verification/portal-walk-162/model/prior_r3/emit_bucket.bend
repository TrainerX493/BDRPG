import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./identity_helpers.bend as I
import ./index_link.bend as X

def entry_for(+key: P.Key) -> P.Entry:
  P.Neighbor{u, v} = key
  P.Entry{key, u, v, P.Walk{}}

def selected(keep: Bool, key: P.Key, tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  S.keep_entry(keep, entry_for(key), tail)

def tile_flip(+a: P.TileId, +b: P.TileId) -> {P.same_tile(a, b) == P.same_tile(b, a) : Bool}:
  X.flags_equiv(P.same_tile(a, b), P.same_tile(b, a),
    yes => I.tile_complete(b, a, Equal.sym(P.TileId, a, b, I.tile_sound(a, b, yes))),
    yes => I.tile_complete(a, b, Equal.sym(P.TileId, b, a, I.tile_sound(b, a, yes))))

def offered_id_matches(found: Maybe<&2, P.TileId>, origin: P.TileId, key: P.Key) -> Bool:
  P.Neighbor{u, v} = key
  Bool.and(P.same_tile(origin, u), X.tile_hit(found, v))

def offered_site_matches(candidate: Maybe<&2, P.Site>, index: List<&2, S.Indexed>,
    origin: P.TileId, key: P.Key) -> Bool:
  match candidate:
    case None{}:
      False{}
    case Some{site}:
      offered_id_matches(S.find_site(index, site), origin, key)

def guard_of(index: List<&2, S.Indexed>, origin: P.TileId, site: P.Site,
    side: S.Side, key: P.Key) -> Bool:
  offered_site_matches(S.offered(side, site), index, origin, key)

def selected_key(keep: Bool, +actual: P.Key, +requested: P.Key, tail: List<&2, P.Entry>,
    trigger: {P.same_key(actual, requested) == keep : Bool}) ->
    {selected(keep, actual, tail) == selected(keep, requested, tail) : List<&2, P.Entry>}:
  match keep:
    case False{}:
      {==}
    case True{}:
      %I.key_sound(actual, requested, trigger) :
        {entry_for(actual) <> tail == entry_for(_) <> tail : List<&2, P.Entry>}
      {==}

def absent_filter(head: Bool, key: P.Key, tail: List<&2, P.Entry>) ->
    {tail == selected(Bool.and(head, False{}), key, tail) : List<&2, P.Entry>}:
  match head:
    case False{}:
      {==}
    case True{}:
      {==}

# The filtered compiler insertion uses the exact requested payload if it
# kept any entry. It doesn't fabricate a positive from its reference.
def filter_one(found: Maybe<&2, P.TileId>, +origin: P.TileId, +key: P.Key,
    tail: List<&2, P.Entry>) ->
    {S.entries_at(S.emit_id(found, origin, tail), key) ==
      selected(offered_id_matches(found, origin, key), key, S.entries_at(tail, key)) :
      List<&2, P.Entry>}:
  match found key:
    case None{} P.Neighbor{from, _}:
      absent_filter(P.same_tile(origin, from), key, S.entries_at(tail, key))
    case Some{+to} P.Neighbor{+from, +dest}:
      +actual = {P.Neighbor{origin, to} : P.Key}
      +view = S.entries_at(tail, key)
      %tile_flip(to, dest) :
        {selected(P.same_key(actual, key), actual, view) ==
          selected(Bool.and(P.same_tile(origin, from), _), key, view) : List<&2, P.Entry>}
      selected_key(P.same_key(actual, key), actual, key, view, {==})

def filter_optional(candidate: Maybe<&2, P.Site>, +index: List<&2, S.Indexed>,
    +origin: P.TileId, +key: P.Key, tail: List<&2, P.Entry>) ->
    {S.entries_at(S.emit_at(candidate, index, origin, tail), key) ==
      selected(offered_site_matches(candidate, index, origin, key), key, S.entries_at(tail, key)) :
      List<&2, P.Entry>}:
  match candidate:
    case None{}:
      {==}
    case Some{site}:
      filter_one(S.find_site(index, site), origin, key, tail)

def filter_emit(+index: List<&2, S.Indexed>, origin: P.TileId, site: P.Site, side: S.Side,
    key: P.Key, tail: List<&2, P.Entry>) ->
    {S.entries_at(S.emit(index, origin, site, side, tail), key) ==
      selected(guard_of(index, origin, site, side, key), key, S.entries_at(tail, key)) :
      List<&2, P.Entry>}:
  filter_optional(S.offered(side, site), index, origin, key, tail)

def authored_guard(candidate: Maybe<&2, P.Site>, fs: List<&2, P.Floor>,
    origin: P.TileId, key: P.Key) -> Bool:
  match candidate key:
    case None{} _:
      False{}
    case Some{spot} P.Neighbor{from, to}:
      Bool.and(P.same_tile(origin, from), X.site_hit(R.authored_site(fs, to), spot))

# Relate the site lookup to the reference's destination by the independently
# proved index reflection. The source key comparison remains exact.
def admitted_guard(candidate: Maybe<&2, P.Site>, +fs: List<&2, P.Floor>, origin: P.TileId,
    key: P.Key, ready: {P.unique(fs) == True{} : Bool}) ->
    {offered_site_matches(candidate, S.coordinate_index(fs), origin, key) ==
      authored_guard(candidate, fs, origin, key) : Bool}:
  match candidate key:
    case None{} _:
      {==}
    case Some{+spot} P.Neighbor{from, +to}:
      Equal.cong(Bool, Bool, b => Bool.and(P.same_tile(origin, from), b),
        X.tile_hit(S.find_site(S.coordinate_index(fs), spot), to),
        X.site_hit(R.authored_site(fs, to), spot),
        X.lookup_reflects(fs, to, spot, ready))
