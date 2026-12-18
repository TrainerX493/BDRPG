import Base
import ./port.bend as P
import ./reference.bend as R
import ./identity_helpers.bend as I
import ./index_link.bend as X
import ./emit_bucket.bend as E

# Freshness of the source ID in the tail makes its exact ID lookup
# absent, regardless of the tail's coordinate ordering.
def source_miss_attach(+id: P.TileId, -site: P.Site, +other_id: P.TileId,
    other_site: P.Site, rest: List<&2, P.Floor>,
    bad_id: {P.same_tile(id, other_id) == False{} : Bool},
    more: Pair({P.same_site(site, other_site) == False{} : Bool},
      {P.fresh(id, site, rest) == True{} : Bool}),
    ih: {P.fresh(id, site, rest) == True{} : Bool} ->
      {R.authored_site(rest, id) == None{} : Maybe<&2, P.Site>}) ->
    {R.authored_site(P.Floor{other_id, other_site} <> rest, id) == None{} : Maybe<&2, P.Site>}:
  (_, tail_ok) = more
  %Equal.sym(Bool, P.same_tile(id, other_id), False{}, bad_id) :
    {Bool.pick(Maybe<&2, P.Site>, _, Some{other_site}, R.authored_site(rest, id)) ==
      None{} : Maybe<&2, P.Site>}
  ih(tail_ok)

def miss_source_parts(id: P.TileId, -site: P.Site, other_id: P.TileId,
    other_site: P.Site, rest: List<&2, P.Floor>,
    parts: Pair({P.same_tile(id, other_id) == False{} : Bool},
      Pair({P.same_site(site, other_site) == False{} : Bool},
        {P.fresh(id, site, rest) == True{} : Bool})),
    ih: {P.fresh(id, site, rest) == True{} : Bool} ->
      {R.authored_site(rest, id) == None{} : Maybe<&2, P.Site>}) ->
    {R.authored_site(P.Floor{other_id, other_site} <> rest, id) == None{} : Maybe<&2, P.Site>}:
  (bad_id, more) = parts
  source_miss_attach(id, site, other_id, other_site, rest, bad_id, more, ih)

def miss_fresh_source(fs: List<&2, P.Floor>, +id: P.TileId, +site: P.Site,
    valid: {P.fresh(id, site, fs) == True{} : Bool}) ->
    {R.authored_site(fs, id) == None{} : Maybe<&2, P.Site>}:
  match fs:
    case Nil{}:
      {==}
    case Con{P.Floor{+other_id, +other_site}, +rest}:
      miss_source_parts(id, site, other_id, other_site, rest,
        X.fresh_bits(P.same_tile(id, other_id), P.same_site(site, other_site), P.fresh(id, site, rest), valid),
        tail_ok => miss_fresh_source(rest, id, site, tail_ok))

def miss_for_alias(+rest: List<&2, P.Floor>, +id: P.TileId, +asked: P.TileId, site: P.Site,
    matches: {P.same_tile(asked, id) == True{} : Bool},
    fresh: {P.fresh(id, site, rest) == True{} : Bool}) ->
    {R.authored_site(rest, asked) == None{} : Maybe<&2, P.Site>}:
  %Equal.sym(P.TileId, asked, id, I.tile_sound(asked, id, matches)) :
    {R.authored_site(rest, _) == None{} : Maybe<&2, P.Site>}
  miss_fresh_source(rest, id, site, fresh)

def empty_source(destination: Maybe<&2, P.Site>, key: P.Key) ->
    {R.entries_if(R.adjacent_sites(None{}, destination), key) == Nil{} : List<&2, P.Entry>}:
  match destination:
    case None{}:
      {==}
    case Some{_}:
      {==}

def empty_tail(-view: List<&2, P.Entry>, -source: Maybe<&2, P.Site>,
    +destination: Maybe<&2, P.Site>, +key: P.Key,
    tail_is_exact: {view == R.entries_if(R.adjacent_sites(source, destination), key) : List<&2, P.Entry>},
    no_source: {source == None{} : Maybe<&2, P.Site>}) ->
    {view == Nil{} : List<&2, P.Entry>}:
  %Equal.sym(List<&2, P.Entry>, view, R.entries_if(R.adjacent_sites(source, destination), key),
      tail_is_exact) : {_ == Nil{} : List<&2, P.Entry>}
  %Equal.sym(Maybe<&2, P.Site>, source, None{}, no_source) :
    {R.entries_if(R.adjacent_sites(_, destination), key) == Nil{} : List<&2, P.Entry>}
  empty_source(destination, key)

def with_empty_tail(edge: Bool, key: P.Key) ->
    {E.selected(edge, key, Nil{}) == R.entries_if(edge, key) : List<&2, P.Entry>}:
  match edge key:
    case False{} _:
      {==}
    case True{} P.Neighbor{_, _}:
      {==}

# Merge a filtered head row with an already exact tail. When the source
# is this head, its uniqueness discharges the tail's bucket as empty.
def merge_head(here: Bool, +head_site: P.Site, -tail_site: Maybe<&2, P.Site>,
    +dest_site: Maybe<&2, P.Site>, +key: P.Key, -tail_view: List<&2, P.Entry>,
    tail_is_exact: {tail_view == R.entries_if(R.adjacent_sites(tail_site, dest_site), key) :
      List<&2, P.Entry>},
    head_rules_out_tail: {here == True{} : Bool} -> {tail_site == None{} : Maybe<&2, P.Site>}) ->
    {E.selected(Bool.and(here, R.adjacent_sites(Some{head_site}, dest_site)), key, tail_view) ==
      R.entries_if(R.adjacent_sites(Bool.pick(Maybe<&2, P.Site>, here, Some{head_site}, tail_site),
        dest_site), key) : List<&2, P.Entry>}:
  match here:
    case False{}:
      tail_is_exact
    case True{}:
      +edge = R.adjacent_sites(Some{head_site}, dest_site)
      %Equal.sym(List<&2, P.Entry>, tail_view, Nil{},
          empty_tail(tail_view, tail_site, dest_site, key, tail_is_exact, head_rules_out_tail({==}))) :
        {E.selected(edge, key, _) == R.entries_if(edge, key) : List<&2, P.Entry>}
      with_empty_tail(edge, key)
