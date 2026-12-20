import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./identity_helpers.bend as I
import ./emit_bucket.bend as E
import ./row_table.bend as W
import ./source_head.bend as H

def source_bucket(rows: List<&2, P.Floor>, all: List<&2, P.Floor>, +key: P.Key) ->
    List<&2, P.Entry>:
  P.Neighbor{from, to} = key
  R.entries_if(R.adjacent_sites(R.authored_site(rows, from), R.authored_site(all, to)), key)

def nil_source_view(+all: List<&2, P.Floor>, +key: P.Key) ->
    {Nil{} == source_bucket(Nil{}, all, key) : List<&2, P.Entry>}:
  match key:
    case P.Neighbor{_, +to}:
      +destination = R.authored_site(all, to)
      Equal.sym(List<&2, P.Entry>, R.entries_if(R.adjacent_sites(None{}, destination), key),
        Nil{}, H.empty_source(destination, key))

# A Boolean fact can be used in both pieces of the induction by case
# analysis, without duplicating an affine proof.
def twice_true(b: Bool, yes: {b == True{} : Bool}) ->
    Pair({b == True{} : Bool}, {b == True{} : Bool}):
  match b:
    case False{}:
      Empty.absurd(Pair({False{} == True{} : Bool}, {False{} == True{} : Bool}),
        I.false_not_true(yes))
    case True{}:
      ({==}, {==})

def add_exact_source(+id: P.TileId, +at: P.Site, +rest: List<&2, P.Floor>,
    +all: List<&2, P.Floor>, +key: P.Key,
    fresh: {P.fresh(id, at, rest) == True{} : Bool},
    unique_all: {P.unique(all) == True{} : Bool},
    tail_exact: {S.entries_at(S.build(rest, S.coordinate_index(all)), key) ==
      source_bucket(rest, all, key) : List<&2, P.Entry>}) ->
    {S.entries_at(S.build(P.Floor{id, at} <> rest, S.coordinate_index(all)), key) ==
      source_bucket(P.Floor{id, at} <> rest, all, key) : List<&2, P.Entry>}:
  match key:
    case P.Neighbor{+source, +destination}:
      +sub = S.build(rest, S.coordinate_index(all))
      +view = S.entries_at(sub, key)
      +from_tail = R.authored_site(rest, source)
      +to_site = R.authored_site(all, destination)
      -target = source_bucket(P.Floor{id, at} <> rest, all, key)
      %Equal.sym(List<&2, P.Entry>,
          S.entries_at(W.emit_row(S.coordinate_index(all), id, at, sub), key),
          E.selected(W.source_edge(all, id, at, key), key, view),
          W.single_row(all, id, at, key, sub, unique_all)) :
        {_ == target : List<&2, P.Entry>}
      %E.tile_flip(source, id) :
        {E.selected(Bool.and(_, R.adjacent_sites(Some{at}, to_site)), key, view) ==
          target : List<&2, P.Entry>}
      H.merge_head(P.same_tile(source, id), at, from_tail, to_site, key, view, tail_exact,
        yes => H.miss_for_alias(rest, id, source, at, yes, fresh))

def add_with_invariants(id: P.TileId, at: P.Site, rest: List<&2, P.Floor>,
    all: List<&2, P.Floor>, key: P.Key,
    row_valid: Pair({P.fresh(id, at, rest) == True{} : Bool}, {P.unique(rest) == True{} : Bool}),
    index_valid: Pair({P.unique(all) == True{} : Bool}, {P.unique(all) == True{} : Bool}),
    recurse: {P.unique(rest) == True{} : Bool} -> {P.unique(all) == True{} : Bool} ->
      {S.entries_at(S.build(rest, S.coordinate_index(all)), key) ==
        source_bucket(rest, all, key) : List<&2, P.Entry>}) ->
    {S.entries_at(S.build(P.Floor{id, at} <> rest, S.coordinate_index(all)), key) ==
      source_bucket(P.Floor{id, at} <> rest, all, key) : List<&2, P.Entry>}:
  match row_valid index_valid:
    case Tuple{fresh, rest_ok} Tuple{head_ok, index_tail_ok}:
      add_exact_source(id, at, rest, all, key, fresh, head_ok, recurse(rest_ok, index_tail_ok))

# In the step, the source list shrinks. The destination index is always
# the same complete authored map, never a freshly shrunk search table.
def build_exact(rows: List<&2, P.Floor>, +all: List<&2, P.Floor>, +key: P.Key,
    row_unique: {P.unique(rows) == True{} : Bool},
    index_unique: {P.unique(all) == True{} : Bool}) ->
    {S.entries_at(S.build(rows, S.coordinate_index(all)), key) ==
      source_bucket(rows, all, key) : List<&2, P.Entry>}:
  match rows:
    case Nil{}:
      nil_source_view(all, key)
    case Con{P.Floor{+id, +at}, +rest}:
      add_with_invariants(id, at, rest, all, key,
        I.and_sound(P.fresh(id, at, rest), P.unique(rest), row_unique),
        twice_true(P.unique(all), index_unique),
        rows_ok => all_ok => build_exact(rest, all, key, rows_ok, all_ok))

def whole_map_view(fs: List<&2, P.Floor>, key: P.Key) ->
    {source_bucket(fs, fs, key) == R.entries(fs, key) : List<&2, P.Entry>}:
  match key:
    case P.Neighbor{_, _}:
      {==}

def admitted_unique(fs: List<&2, P.Floor>, yes: {P.admitted_map(fs) == True{} : Bool}) ->
    {P.unique(fs) == True{} : Bool}:
  match fs:
    case Nil{}:
      Empty.absurd({P.unique(Nil{}) == True{} : Bool}, I.false_not_true(yes))
    case Con{_, _}:
      yes

def full_from_two(+fs: List<&2, P.Floor>, +key: P.Key,
    checks: Pair({P.unique(fs) == True{} : Bool}, {P.unique(fs) == True{} : Bool})) ->
    {S.entries_at(S.compile(fs), key) == R.entries(fs, key) : List<&2, P.Entry>}:
  (rows, index) = checks
  Equal.trans(List<&2, P.Entry>, S.entries_at(S.compile(fs), key), source_bucket(fs, fs, key),
    R.entries(fs, key), build_exact(fs, fs, key, rows, index), whole_map_view(fs, key))

def table(+fs: List<&2, P.Floor>, key: P.Key, yes: {P.admitted_map(fs) == True{} : Bool}) ->
    {S.entries_at(S.compile(fs), key) == R.entries(fs, key) : List<&2, P.Entry>}:
  full_from_two(fs, key, twice_true(P.unique(fs), admitted_unique(fs, yes)))
