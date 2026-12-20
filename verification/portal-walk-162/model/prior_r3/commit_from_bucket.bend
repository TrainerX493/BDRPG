import Base
import ./port.bend as P
import ./reference.bend as R
import ./subject.bend as S
import ./identity_helpers.bend as I

def bucket_head(xs: List<&2, P.Entry>) -> Maybe<&2, P.Entry>:
  match xs:
    case Nil{}:
      None{}
    case Con{row, _}:
      Some{row}

def keep_first(keep: Bool, entry: P.Entry, -tail: List<&2, P.Entry>,
    -first: Maybe<&2, P.Entry>,
    eq: {first == bucket_head(tail) : Maybe<&2, P.Entry>}) ->
    {Bool.pick(Maybe<&2, P.Entry>, keep, Some{entry}, first) ==
      bucket_head(S.keep_entry(keep, entry, tail)) : Maybe<&2, P.Entry>}:
  match keep:
    case True{}:
      {==}
    case False{}:
      eq

# The subject's first-match lookup is exactly the first entry in its full
# exact-key bucket. This proof needs no authored-data assumption.
def find_view(table: List<&2, P.Entry>, +key: P.Key) ->
    {S.find_link(table, key) == bucket_head(S.entries_at(table, key)) :
      Maybe<&2, P.Entry>}:
  match table:
    case Nil{}:
      {==}
    case Con{+entry, +rest}:
      keep_first(P.same_key(P.key_of(entry), key), entry, S.entries_at(rest, key),
        S.find_link(rest, key), find_view(rest, key))

def present_case(here: Bool, key: P.Key, current: P.TileId, destination: P.TileId) ->
    R.Allows(R.required_row(True{}, here, key, current, destination),
      S.commit_if(here, current, destination)):
  match here:
    case True{}:
      {==}
    case False{}:
      {==}

def absent_case(here: Bool, key: P.Key, current: P.TileId, destination: P.TileId) ->
    R.Allows(R.required_row(False{}, here, key, current, destination),
      P.MissingLink{key, current}):
  match here:
    case True{}:
      {==}
    case False{}:
      Inl{{==}}

def on_reference(edge: Bool, +source: P.TileId, +destination: P.TileId,
    +current: P.TileId) ->
    R.Allows(
      R.required_row(edge, P.same_tile(source, current),
        P.Neighbor{source, destination}, current, destination),
      S.settle(bucket_head(R.entries_if(edge, P.Neighbor{source, destination})),
        current, P.Neighbor{source, destination})):
  match edge:
    case True{}:
      present_case(P.same_tile(source, current), P.Neighbor{source, destination},
        current, destination)
    case False{}:
      absent_case(P.same_tile(source, current), P.Neighbor{source, destination},
        current, destination)

# Only this key's structural table equality is needed; it supplies both
# original endpoint IDs and the exact stored payload to the trusted match.
def from_exact_bucket(+fs: List<&2, P.Floor>, +current: P.TileId, +key: P.Key,
    exact: {S.entries_at(S.compile(fs), key) == R.entries(fs, key) :
      List<&2, P.Entry>}) ->
    R.Allows(R.step_requirement(fs, current, key), S.follow(S.compile(fs), current, key)):
  match key:
    case P.Neighbor{source, destination}:
      %Equal.sym(Maybe<&2, P.Entry>, S.find_link(S.compile(fs), key),
          bucket_head(S.entries_at(S.compile(fs), key)), find_view(S.compile(fs), key)) :
        R.Allows(R.step_requirement(fs, current, key), S.settle(_, current, key))
      %Equal.sym(List<&2, P.Entry>, S.entries_at(S.compile(fs), key), R.entries(fs, key),
          exact) :
        R.Allows(R.step_requirement(fs, current, key),
          S.settle(bucket_head(_), current, key))
      on_reference(R.adjacent(fs, key), source, destination, current)

def from_admitted_parts(fs: List<&2, P.Floor>, current: P.TileId, key: P.Key,
    table_proof: {P.admitted_map(fs) == True{} : Bool} ->
      {S.entries_at(S.compile(fs), key) == R.entries(fs, key) : List<&2, P.Entry>},
    parts: Pair({P.admitted_map(fs) == True{} : Bool},
      {P.occupied(fs, current) == True{} : Bool})) ->
    R.Allows(R.step_requirement(fs, current, key), S.follow(S.compile(fs), current, key)):
  (map_ok, _) = parts
  from_exact_bucket(fs, current, key, table_proof(map_ok))

def from_admitted_table(+fs: List<&2, P.Floor>, +current: P.TileId, key: P.Key,
    table_proof: {P.admitted_map(fs) == True{} : Bool} ->
      {S.entries_at(S.compile(fs), key) == R.entries(fs, key) : List<&2, P.Entry>},
    admitted: {P.admitted_current(fs, current) == True{} : Bool}) ->
    R.Allows(R.step_requirement(fs, current, key), S.follow(S.compile(fs), current, key)):
  from_admitted_parts(fs, current, key, table_proof,
    I.and_sound(P.admitted_map(fs), P.occupied(fs, current), admitted))
