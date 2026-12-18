import Base

# Word heads carry the low bit. A Site stores each signed coordinate
# biased by 2^31. Every U32 bit pattern is a representable site axis.
type TileId is Data:
  TileId{bits: Word(64n)}

type Site is Data:
  Site{x: U32, z: U32}

type Floor is Data:
  Floor{id: TileId, at: Site}

type Key is Data:
  Neighbor{source: TileId, destination: TileId}

type Travel is Data:
  Walk{}

type Entry is Data:
  Entry{key: Key, from: TileId, to: TileId, travel: Travel}

type Step is Data:
  Landed{current: TileId}
  MissingLink{requested: Key, current: TileId}
  WrongOrigin{current: TileId}

def same_tile(a: TileId, b: TileId) -> Bool:
  TileId{u} = a
  TileId{v} = b
  Cmp.is_eq(Word.cmp(64n, u, v))

def same_site(a: Site, b: Site) -> Bool:
  Site{x, z} = a
  Site{u, v} = b
  U32.is_eq(x, u) && U32.is_eq(z, v)

def same_key(a: Key, b: Key) -> Bool:
  Neighbor{u, v} = a
  Neighbor{x, z} = b
  same_tile(u, x) && same_tile(v, z)

def key_of(e: Entry) -> Key:
  Entry{k, _, _, _} = e
  k

def current_after(r: Step) -> TileId:
  match r:
    case Landed{c}:
      c
    case MissingLink{_, c}:
      c
    case WrongOrigin{c}:
      c

# Typed plain floors have only ID and site: no other layer, geometry,
# overlays, or authored link records enter this port.
def fresh(+id: TileId, +at: Site, fs: List<&2, Floor>) -> Bool:
  match fs:
    case Nil{}:
      True{}
    case Con{Floor{other_id, other_at}, rest}:
      Bool.not(same_tile(id, other_id)) &&
        Bool.not(same_site(at, other_at)) &&
        fresh(id, at, rest)

def unique(fs: List<&2, Floor>) -> Bool:
  match fs:
    case Nil{}:
      True{}
    case Con{Floor{id, at}, +rest}:
      fresh(id, at, rest) && unique(rest)

def admitted_map(+fs: List<&2, Floor>) -> Bool:
  match fs:
    case Nil{}:
      False{}
    case _:
      unique(fs)

def occupied(fs: List<&2, Floor>, +id: TileId) -> Bool:
  match fs:
    case Nil{}:
      False{}
    case Con{Floor{here, _}, rest}:
      same_tile(id, here) || occupied(rest, id)

def admitted_current(+fs: List<&2, Floor>, current: TileId) -> Bool:
  admitted_map(fs) && occupied(fs, current)
