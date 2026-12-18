import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./identity_helpers.bend as I

# These observations read typed results. The reference searches by ID,
# whereas the subject searches its separate index by coordinates.
def tile_hit(value: Maybe<&2, P.TileId>, id: P.TileId) -> Bool:
  match value:
    case None{}:
      False{}
    case Some{found}:
      P.same_tile(id, found)

def site_hit(value: Maybe<&2, P.Site>, at: P.Site) -> Bool:
  match value:
    case None{}:
      False{}
    case Some{found}:
      P.same_site(found, at)

def flags_equiv(a: Bool, b: Bool,
    ab: {a == True{} : Bool} -> {b == True{} : Bool},
    ba: {b == True{} : Bool} -> {a == True{} : Bool}) -> {a == b : Bool}:
  match a b:
    case False{} False{}:
      {==}
    case True{} True{}:
      {==}
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, I.false_not_true(ba({==})))
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, I.false_not_true(ab({==})))

def site_flip(+a: P.Site, +b: P.Site) -> {P.same_site(a, b) == P.same_site(b, a) : Bool}:
  flags_equiv(P.same_site(a, b), P.same_site(b, a),
    yes => I.site_complete(b, a, Equal.sym(P.Site, a, b, I.site_sound(a, b, yes))),
    yes => I.site_complete(a, b, Equal.sym(P.Site, b, a, I.site_sound(b, a, yes))))

def fresh_bits(i: Bool, s: Bool, t: Bool,
    ready: {(Bool.not(i) && Bool.not(s) && t) == True{} : Bool}) ->
    Pair({i == False{} : Bool}, Pair({s == False{} : Bool}, {t == True{} : Bool})):
  match i s t:
    case False{} False{} True{}:
      ({==}, ({==}, {==}))
    case True{} _ _:
      Empty.absurd(Pair({True{} == False{} : Bool},
        Pair({s == False{} : Bool}, {t == True{} : Bool})), I.false_not_true(ready))
    case False{} True{} _:
      Empty.absurd(Pair({False{} == False{} : Bool},
        Pair({True{} == False{} : Bool}, {t == True{} : Bool})), I.false_not_true(ready))
    case False{} False{} False{}:
      Empty.absurd(Pair({False{} == False{} : Bool},
        Pair({False{} == False{} : Bool}, {False{} == True{} : Bool})), I.false_not_true(ready))

def choose_tile_false(take: Bool, found: P.TileId, tail: Maybe<&2, P.TileId>, id: P.TileId,
    head_false: {P.same_tile(id, found) == False{} : Bool},
    tail_false: {tile_hit(tail, id) == False{} : Bool}) ->
    {tile_hit(Bool.pick(Maybe<&2, P.TileId>, take, Some{found}, tail), id) == False{} : Bool}:
  match take:
    case True{}:
      head_false
    case False{}:
      tail_false

def choose_site_false(take: Bool, found: P.Site, tail: Maybe<&2, P.Site>, at: P.Site,
    head_false: {P.same_site(found, at) == False{} : Bool},
    tail_false: {site_hit(tail, at) == False{} : Bool}) ->
    {site_hit(Bool.pick(Maybe<&2, P.Site>, take, Some{found}, tail), at) == False{} : Bool}:
  match take:
    case True{}:
      head_false
    case False{}:
      tail_false

def tile_miss_attach(+id: P.TileId, -spot: P.Site, +request: P.Site,
    +i: P.TileId, at: P.Site, tail: List<&2, P.Floor>,
    bad_id: {P.same_tile(id, i) == False{} : Bool},
    more: Pair({P.same_site(spot, at) == False{} : Bool}, {P.fresh(id, spot, tail) == True{} : Bool}),
    ih: {P.fresh(id, spot, tail) == True{} : Bool} ->
      {tile_hit(S.find_site(S.coordinate_index(tail), request), id) == False{} : Bool}) ->
    {tile_hit(S.find_site(S.coordinate_index(P.Floor{i, at} <> tail), request), id)
      == False{} : Bool}:
  (_, tail_ok) = more
  choose_tile_false(P.same_site(at, request), i, S.find_site(S.coordinate_index(tail), request),
    id, bad_id, ih(tail_ok))

def tile_miss_from_parts(id: P.TileId, -spot: P.Site, request: P.Site,
    i: P.TileId, at: P.Site, tail: List<&2, P.Floor>,
    parts: Pair({P.same_tile(id, i) == False{} : Bool},
      Pair({P.same_site(spot, at) == False{} : Bool}, {P.fresh(id, spot, tail) == True{} : Bool})),
    ih: {P.fresh(id, spot, tail) == True{} : Bool} ->
      {tile_hit(S.find_site(S.coordinate_index(tail), request), id) == False{} : Bool}) ->
    {tile_hit(S.find_site(S.coordinate_index(P.Floor{i, at} <> tail), request), id)
      == False{} : Bool}:
  (bad_id, more) = parts
  tile_miss_attach(id, spot, request, i, at, tail, bad_id, more, ih)

def tile_miss(fs: List<&2, P.Floor>, +id: P.TileId, +spot: P.Site, +request: P.Site,
    clear: {P.fresh(id, spot, fs) == True{} : Bool}) ->
    {tile_hit(S.find_site(S.coordinate_index(fs), request), id) == False{} : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{P.Floor{+head_id, +head_at}, +rest}:
      tile_miss_from_parts(id, spot, request, head_id, head_at, rest,
        fresh_bits(P.same_tile(id, head_id), P.same_site(spot, head_at), P.fresh(id, spot, rest), clear),
        tail_ok => tile_miss(rest, id, spot, request, tail_ok))

def site_miss_attach(-id: P.TileId, +spot: P.Site, +request: P.TileId,
    i: P.TileId, +at: P.Site, tail: List<&2, P.Floor>,
    more: Pair({P.same_site(spot, at) == False{} : Bool}, {P.fresh(id, spot, tail) == True{} : Bool}),
    ih: {P.fresh(id, spot, tail) == True{} : Bool} ->
      {site_hit(R.authored_site(tail, request), spot) == False{} : Bool}) ->
    {site_hit(R.authored_site(P.Floor{i, at} <> tail, request), spot) == False{} : Bool}:
  (bad_site, tail_ok) = more
  choose_site_false(P.same_tile(request, i), at, R.authored_site(tail, request),
    spot,
    Equal.trans(Bool, P.same_site(at, spot), P.same_site(spot, at), False{},
      site_flip(at, spot), bad_site), ih(tail_ok))

def site_miss_from_parts(-id: P.TileId, spot: P.Site, request: P.TileId,
    i: P.TileId, at: P.Site, tail: List<&2, P.Floor>,
    parts: Pair({P.same_tile(id, i) == False{} : Bool},
      Pair({P.same_site(spot, at) == False{} : Bool}, {P.fresh(id, spot, tail) == True{} : Bool})),
    ih: {P.fresh(id, spot, tail) == True{} : Bool} ->
      {site_hit(R.authored_site(tail, request), spot) == False{} : Bool}) ->
    {site_hit(R.authored_site(P.Floor{i, at} <> tail, request), spot) == False{} : Bool}:
  (_, more) = parts
  site_miss_attach(id, spot, request, i, at, tail, more, ih)

def site_miss(fs: List<&2, P.Floor>, +id: P.TileId, +spot: P.Site, +request: P.TileId,
    clear: {P.fresh(id, spot, fs) == True{} : Bool}) ->
    {site_hit(R.authored_site(fs, request), spot) == False{} : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{P.Floor{+head_id, +head_at}, +rest}:
      site_miss_from_parts(id, spot, request, head_id, head_at, rest,
        fresh_bits(P.same_tile(id, head_id), P.same_site(spot, head_at), P.fresh(id, spot, rest), clear),
        tail_ok => site_miss(rest, id, spot, request, tail_ok))

def head_agrees(id_here: Bool, site_here: Bool, +id: P.TileId, +at: P.Site,
    +request_id: P.TileId, +request_site: P.Site, +tail: List<&2, P.Floor>,
    id_bit: {P.same_tile(request_id, id) == id_here : Bool},
    site_bit: {P.same_site(at, request_site) == site_here : Bool},
    fresh: {P.fresh(id, at, tail) == True{} : Bool},
    ih: {tile_hit(S.find_site(S.coordinate_index(tail), request_site), request_id)
      == site_hit(R.authored_site(tail, request_id), request_site) : Bool}) ->
    {tile_hit(Bool.pick(Maybe<&2, P.TileId>, site_here, Some{id},
        S.find_site(S.coordinate_index(tail), request_site)), request_id)
      == site_hit(Bool.pick(Maybe<&2, P.Site>, id_here, Some{at},
        R.authored_site(tail, request_id)), request_site) : Bool}:
  match id_here site_here:
    case True{} True{}:
      Equal.trans(Bool, P.same_tile(request_id, id), True{}, P.same_site(at, request_site),
        id_bit, Equal.sym(Bool, P.same_site(at, request_site), True{}, site_bit))
    case False{} False{}:
      ih
    case True{} False{}:
      -found = S.find_site(S.coordinate_index(tail), request_site)
      %Equal.sym(Bool, P.same_site(at, request_site), False{}, site_bit) :
        {tile_hit(found, request_id) == _ : Bool}
      %Equal.sym(P.TileId, request_id, id, I.tile_sound(request_id, id, id_bit)) :
        {tile_hit(found, _) == False{} : Bool}
      tile_miss(tail, id, at, request_site, fresh)
    case False{} True{}:
      -found = R.authored_site(tail, request_id)
      %Equal.sym(Bool, P.same_tile(request_id, id), False{}, id_bit) :
        {_ == site_hit(found, request_site) : Bool}
      %I.site_sound(at, request_site, site_bit) : {False{} == site_hit(found, _) : Bool}
      Equal.sym(Bool, site_hit(found, at), False{}, site_miss(tail, id, at, request_id, fresh))

def lookup_from_parts(+id: P.TileId, +at: P.Site,
    +request_id: P.TileId, +request_site: P.Site, +tail: List<&2, P.Floor>,
    parts: Pair({P.fresh(id, at, tail) == True{} : Bool}, {P.unique(tail) == True{} : Bool}),
    ih: {P.unique(tail) == True{} : Bool} ->
      {tile_hit(S.find_site(S.coordinate_index(tail), request_site), request_id)
         == site_hit(R.authored_site(tail, request_id), request_site) : Bool}) ->
    {tile_hit(S.find_site(S.coordinate_index(P.Floor{id, at} <> tail), request_site), request_id)
      == site_hit(R.authored_site(P.Floor{id, at} <> tail, request_id), request_site) : Bool}:
  (fresh, tail_ok) = parts
  head_agrees(P.same_tile(request_id, id), P.same_site(at, request_site),
    id, at, request_id, request_site, tail, {==}, {==}, fresh, ih(tail_ok))

def lookup_reflects(fs: List<&2, P.Floor>, +request_id: P.TileId, +request_site: P.Site,
    valid: {P.unique(fs) == True{} : Bool}) ->
    {tile_hit(S.find_site(S.coordinate_index(fs), request_site), request_id)
      == site_hit(R.authored_site(fs, request_id), request_site) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case Con{P.Floor{+id, +at}, +tail}:
      lookup_from_parts(id, at, request_id, request_site, tail,
        I.and_sound(P.fresh(id, at, tail), P.unique(tail), valid),
        ok => lookup_reflects(tail, request_id, request_site, ok))
