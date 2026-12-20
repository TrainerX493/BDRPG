import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./identity_helpers.bend as I
import ./emit_bucket.bend as E
import ./nat_cardinal.bend as G
import ./site_offers.bend as J

# This expression unfolds to exactly one head of the approved subject's
# build recursion, with its already-compiled tail left undisturbed.
def emit_row(+index: List<&2, S.Indexed>, +origin: P.TileId, +site: P.Site,
    tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  S.emit(index, origin, site, S.West{},
    S.emit(index, origin, site, S.East{},
      S.emit(index, origin, site, S.North{},
        S.emit(index, origin, site, S.South{}, tail))))

def fold4(w: Bool, e: Bool, n: Bool, s: Bool, +key: P.Key,
    view: List<&2, P.Entry>) -> List<&2, P.Entry>:
  E.selected(w, key, E.selected(e, key, E.selected(n, key, E.selected(s, key, view))))

def emitted_view(+index: List<&2, S.Indexed>, +origin: P.TileId, +site: P.Site, +key: P.Key,
    +tail: List<&2, P.Entry>) ->
    {S.entries_at(emit_row(index, origin, site, tail), key) ==
      fold4(E.guard_of(index, origin, site, S.West{}, key),
        E.guard_of(index, origin, site, S.East{}, key),
        E.guard_of(index, origin, site, S.North{}, key),
        E.guard_of(index, origin, site, S.South{}, key), key, S.entries_at(tail, key)) :
      List<&2, P.Entry>}:
  +s_tail = S.emit(index, origin, site, S.South{}, tail)
  +n_tail = S.emit(index, origin, site, S.North{}, s_tail)
  +e_tail = S.emit(index, origin, site, S.East{}, n_tail)
  -lhs = S.entries_at(emit_row(index, origin, site, tail), key)
  -w = E.guard_of(index, origin, site, S.West{}, key)
  -e = E.guard_of(index, origin, site, S.East{}, key)
  -n = E.guard_of(index, origin, site, S.North{}, key)
  %E.filter_emit(index, origin, site, S.South{}, key, tail) :
    {lhs == E.selected(w, key, E.selected(e, key, E.selected(n, key, _))) : List<&2, P.Entry>}
  %E.filter_emit(index, origin, site, S.North{}, key, s_tail) :
    {lhs == E.selected(w, key, E.selected(e, key, _)) : List<&2, P.Entry>}
  %E.filter_emit(index, origin, site, S.East{}, key, n_tail) :
    {lhs == E.selected(w, key, _) : List<&2, P.Entry>}
  E.filter_emit(index, origin, site, S.West{}, key, e_tail)

def FourTrue(-b: Bool) -> Type:
  Pair({b == True{} : Bool}, Pair({b == True{} : Bool},
    Pair({b == True{} : Bool}, {b == True{} : Bool})))

def four_true(b: Bool, yes: {b == True{} : Bool}) -> FourTrue(b):
  match b:
    case False{}:
      Empty.absurd(FourTrue(False{}), I.false_not_true(yes))
    case True{}:
      ({==}, ({==}, ({==}, {==})))

def align_guards(+fs: List<&2, P.Floor>, +origin: P.TileId, +site: P.Site, +key: P.Key,
    view: List<&2, P.Entry>, permits: FourTrue(P.unique(fs))) ->
    {fold4(E.guard_of(S.coordinate_index(fs), origin, site, S.West{}, key),
        E.guard_of(S.coordinate_index(fs), origin, site, S.East{}, key),
        E.guard_of(S.coordinate_index(fs), origin, site, S.North{}, key),
        E.guard_of(S.coordinate_index(fs), origin, site, S.South{}, key), key, view)
      == fold4(J.desired_guard(S.West{}, site, origin, key, fs),
        J.desired_guard(S.East{}, site, origin, key, fs),
        J.desired_guard(S.North{}, site, origin, key, fs),
        J.desired_guard(S.South{}, site, origin, key, fs), key, view) :
      List<&2, P.Entry>}:
  match permits:
    case Tuple{wv, Tuple{ev, Tuple{nv, sv}}}:
      -w = E.guard_of(S.coordinate_index(fs), origin, site, S.West{}, key)
      -e = E.guard_of(S.coordinate_index(fs), origin, site, S.East{}, key)
      -n = E.guard_of(S.coordinate_index(fs), origin, site, S.North{}, key)
      -s = E.guard_of(S.coordinate_index(fs), origin, site, S.South{}, key)
      -dw = J.desired_guard(S.West{}, site, origin, key, fs)
      -de = J.desired_guard(S.East{}, site, origin, key, fs)
      -dn = J.desired_guard(S.North{}, site, origin, key, fs)
      -ds = J.desired_guard(S.South{}, site, origin, key, fs)
      -lhs = fold4(w, e, n, s, key, view)
      %J.exact_guard(fs, origin, site, S.West{}, key, wv) :
        {lhs == fold4(_, de, dn, ds, key, view) : List<&2, P.Entry>}
      %J.exact_guard(fs, origin, site, S.East{}, key, ev) :
        {lhs == fold4(w, _, dn, ds, key, view) : List<&2, P.Entry>}
      %J.exact_guard(fs, origin, site, S.North{}, key, nv) :
        {lhs == fold4(w, e, _, ds, key, view) : List<&2, P.Entry>}
      %J.exact_guard(fs, origin, site, S.South{}, key, sv) :
        {lhs == fold4(w, e, n, _, key, view) : List<&2, P.Entry>}
      {==}

def combined_row(from: P.Site, to: P.Site, key: P.Key, tail: List<&2, P.Entry>) ->
    {fold4(J.direction(J.coordinate_directions(from, to), S.West{}),
        J.direction(J.coordinate_directions(from, to), S.East{}),
        J.direction(J.coordinate_directions(from, to), S.North{}),
        J.direction(J.coordinate_directions(from, to), S.South{}), key, tail) ==
      E.selected(R.adjacent_sites(Some{from}, Some{to}), key, tail) : List<&2, P.Entry>}:
  P.Site{x, z} = from
  P.Site{u, v} = to
  G.exact_row(U32.to_nat(x), U32.to_nat(u), U32.to_nat(z), U32.to_nat(v), E.entry_for(key), tail)

def reduce_row(current_source: Bool, from: P.Site, destination: Maybe<&2, P.Site>,
    key: P.Key, view: List<&2, P.Entry>) ->
    {fold4(Bool.and(current_source, J.desired_side(S.West{}, from, destination)),
        Bool.and(current_source, J.desired_side(S.East{}, from, destination)),
        Bool.and(current_source, J.desired_side(S.North{}, from, destination)),
        Bool.and(current_source, J.desired_side(S.South{}, from, destination)), key, view) ==
      E.selected(Bool.and(current_source, R.adjacent_sites(Some{from}, destination)),
        key, view) : List<&2, P.Entry>}:
  match current_source destination:
    case False{} _:
      {==}
    case True{} None{}:
      {==}
    case True{} Some{to}:
      combined_row(from, to, key, view)

def source_edge(fs: List<&2, P.Floor>, origin: P.TileId, site: P.Site, key: P.Key) -> Bool:
  P.Neighbor{u, v} = key
  Bool.and(P.same_tile(origin, u), R.adjacent_sites(Some{site}, R.authored_site(fs, v)))

def single_row(+fs: List<&2, P.Floor>, +origin: P.TileId, +site: P.Site, +key: P.Key,
    +tail: List<&2, P.Entry>, map_unique: {P.unique(fs) == True{} : Bool}) ->
    {S.entries_at(emit_row(S.coordinate_index(fs), origin, site, tail), key) ==
      E.selected(source_edge(fs, origin, site, key), key, S.entries_at(tail, key)) :
      List<&2, P.Entry>}:
  match key:
    case P.Neighbor{+source, +destination}:
      +index = S.coordinate_index(fs)
      +view = S.entries_at(tail, key)
      -lhs = S.entries_at(emit_row(index, origin, site, tail), key)
      -mid = fold4(J.desired_guard(S.West{}, site, origin, key, fs),
        J.desired_guard(S.East{}, site, origin, key, fs),
        J.desired_guard(S.North{}, site, origin, key, fs),
        J.desired_guard(S.South{}, site, origin, key, fs), key, view)
      %reduce_row(P.same_tile(origin, source), site, R.authored_site(fs, destination), key, view) :
        {lhs == _ : List<&2, P.Entry>}
      %align_guards(fs, origin, site, key, view, four_true(P.unique(fs), map_unique)) :
        {lhs == _ : List<&2, P.Entry>}
      emitted_view(index, origin, site, key, tail)
