import Base
import ./port.bend as P

type Indexed is Data:
  Indexed{site: P.Site, id: P.TileId}

type Side is Data:
  West{}
  East{}
  North{}
  South{}

def coordinate_index(fs: List<&2, P.Floor>) -> List<&2, Indexed>:
  match fs:
    case Nil{}:
      Nil{}
    case Con{P.Floor{id, at}, rest}:
      Indexed{at, id} <> coordinate_index(rest)

def find_site(index: List<&2, Indexed>, +site: P.Site) -> Maybe<&2, P.TileId>:
  match index:
    case Nil{}:
      None{}
    case Con{Indexed{at, id}, rest}:
      Bool.pick(Maybe<&2, P.TileId>, P.same_site(at, site),
        Some{id}, find_site(rest, site))

def max_axis() -> U32:
  U32.not(0)

# Offset word arithmetic would wrap at its ends, so check the relevant
# bound before even offering the coordinate to the index.
def offer_if(blocked: Bool, side: Side, x: U32, z: U32) -> Maybe<&2, P.Site>:
  match blocked side:
    case True{} _:
      None{}
    case False{} West{}:
      Some{P.Site{U32.sub(x, 1), z}}
    case False{} East{}:
      Some{P.Site{U32.inc(x), z}}
    case False{} North{}:
      Some{P.Site{x, U32.sub(z, 1)}}
    case False{} South{}:
      Some{P.Site{x, U32.inc(z)}}

def offered(side: Side, site: P.Site) -> Maybe<&2, P.Site>:
  match side site:
    case West{} P.Site{+x, z}:
      offer_if(U32.is_zero(x), West{}, x, z)
    case East{} P.Site{+x, z}:
      offer_if(U32.is_eq(x, max_axis()), East{}, x, z)
    case North{} P.Site{x, +z}:
      offer_if(U32.is_zero(z), North{}, x, z)
    case South{} P.Site{x, +z}:
      offer_if(U32.is_eq(z, max_axis()), South{}, x, z)

def emit_id(found: Maybe<&2, P.TileId>, +from: P.TileId,
    tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  match found:
    case None{}:
      tail
    case Some{+to}:
      P.Entry{P.Neighbor{from, to}, from, to, P.Walk{}} <> tail

def emit_at(candidate: Maybe<&2, P.Site>, index: List<&2, Indexed>,
    from: P.TileId, tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  match candidate:
    case None{}:
      tail
    case Some{position}:
      emit_id(find_site(index, position), from, tail)

def emit(index: List<&2, Indexed>, from: P.TileId, site: P.Site,
    side: Side, tail: List<&2, P.Entry>) -> List<&2, P.Entry>:
  emit_at(offered(side, site), index, from, tail)

def build(fs: List<&2, P.Floor>, +index: List<&2, Indexed>) -> List<&2, P.Entry>:
  match fs:
    case Nil{}:
      Nil{}
    case Con{P.Floor{+id, +site}, rest}:
      tail = build(rest, index)
      s = emit(index, id, site, South{}, tail)
      n = emit(index, id, site, North{}, s)
      e = emit(index, id, site, East{}, n)
      emit(index, id, site, West{}, e)

def compile(+fs: List<&2, P.Floor>) -> List<&2, P.Entry>:
  build(fs, coordinate_index(fs))

def keep_entry(keep: Bool, entry: P.Entry, tail: List<&2, P.Entry>) ->
    List<&2, P.Entry>:
  match keep:
    case True{}:
      entry <> tail
    case False{}:
      tail

# Observe all entries at the key, not a first hit. This exposes
# duplicate keys and any incorrect stored payload to the table law.
def entries_at(table: List<&2, P.Entry>, +key: P.Key) -> List<&2, P.Entry>:
  match table:
    case Nil{}:
      Nil{}
    case Con{+entry, rest}:
      keep_entry(P.same_key(P.key_of(entry), key), entry, entries_at(rest, key))

# The subject kernel takes the first matching stored entry. Under the
# table law there is exactly one when an authored edge exists.
def find_link(table: List<&2, P.Entry>, +key: P.Key) -> Maybe<&2, P.Entry>:
  match table:
    case Nil{}:
      None{}
    case Con{+entry, rest}:
      Bool.pick(Maybe<&2, P.Entry>, P.same_key(P.key_of(entry), key),
        Some{entry}, find_link(rest, key))

def commit_if(current_origin: Bool, current: P.TileId, to: P.TileId) -> P.Step:
  match current_origin:
    case False{}:
      P.WrongOrigin{current}
    case True{}:
      P.Landed{to}

def settle(found: Maybe<&2, P.Entry>, +current: P.TileId, key: P.Key) -> P.Step:
  match found:
    case None{}:
      P.MissingLink{key, current}
    case Some{P.Entry{_, from, to, _}}:
      commit_if(P.same_tile(from, current), current, to)

def follow(table: List<&2, P.Entry>, current: P.TileId, +key: P.Key) -> P.Step:
  settle(find_link(table, key), current, key)
