import Base
import ./port.bend as P

# Look up by authored ID and compare mathematical coordinate gaps.
# The common bias cancels in both differences. No word arithmetic for
# offsets, subject index, or compiled table is consulted here.
def authored_site(fs: List<&2, P.Floor>, +id: P.TileId) -> Maybe<&2, P.Site>:
  match fs:
    case Nil{}:
      None{}
    case Con{P.Floor{here, at}, rest}:
      Bool.pick(Maybe<&2, P.Site>, P.same_tile(id, here),
        Some{at}, authored_site(rest, id))

def gap(+a: Nat, +b: Nat) -> Nat:
  Nat.max(Nat.sub(a, b), Nat.sub(b, a))

def cell_distance(a: P.Site, b: P.Site) -> Nat:
  P.Site{x, z} = a
  P.Site{u, v} = b
  Nat.add(gap(U32.to_nat(x), U32.to_nat(u)),
          gap(U32.to_nat(z), U32.to_nat(v)))

def adjacent_sites(a: Maybe<&2, P.Site>, b: Maybe<&2, P.Site>) -> Bool:
  match a b:
    case Some{from} Some{to}:
      Nat.is_eq(cell_distance(from, to), 1n)
    case _ _:
      False{}

def adjacent(+fs: List<&2, P.Floor>, key: P.Key) -> Bool:
  P.Neighbor{u, v} = key
  adjacent_sites(authored_site(fs, u), authored_site(fs, v))

def entries_if(edge: Bool, +key: P.Key) -> List<&2, P.Entry>:
  match edge:
    case True{}:
      P.Neighbor{u, v} = key
      [P.Entry{key, u, v, P.Walk{}}]
    case False{}:
      Nil{}

# A dictionary observation at this exact key: a typed singleton, or absent.
def entries(fs: List<&2, P.Floor>, +key: P.Key) -> List<&2, P.Entry>:
  entries_if(adjacent(fs, key), key)

type Requirement is Data:
  Exactly{value: P.Step}
  BothFaults{key: P.Key, current: P.TileId}

def required_row(edge: Bool, here: Bool, key: P.Key, current: P.TileId,
    destination: P.TileId) -> Requirement:
  match edge here:
    case True{} True{}:
      Exactly{P.Landed{destination}}
    case False{} True{}:
      Exactly{P.MissingLink{key, current}}
    case True{} False{}:
      Exactly{P.WrongOrigin{current}}
    case False{} False{}:
      BothFaults{key, current}

def step_requirement(fs: List<&2, P.Floor>, +current: P.TileId,
    +key: P.Key) -> Requirement:
  P.Neighbor{u, v} = key
  required_row(adjacent(fs, key), P.same_tile(u, current), key, current, v)

# For two simultaneous faults the reason is not prioritized. Structural
# result equality here preserves the entire requested key when it is present.
def Allows(expected: Requirement, -actual: P.Step) -> Type:
  match expected:
    case Exactly{value}:
      {actual == value : P.Step}
    case BothFaults{key, +c}:
      Or({actual == P.MissingLink{key, c} : P.Step},
         {actual == P.WrongOrigin{c} : P.Step})
