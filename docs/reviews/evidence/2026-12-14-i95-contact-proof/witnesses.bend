import Base
import ./contact.bend as M
import ./contact_spec.bend as S

def both(-b: M.Body, -xs: List<&2, M.Solid>, -q: M.Query, -ans: M.Answer) -> Type:
  {M.first(b, xs, q) == ans : M.Answer} & {S.exact(b, xs, q) == ans : M.Answer}

# A height-one open body misses every flat slab at every integer pose.
def thin(-q: M.Query, -ans: M.Answer) -> Type:
  both(M.Body{0n, 0n},
    [M.Solid{9n, M.Point{0n, 4n, 0n}, 0n, 0n, 0n},
     M.Solid{7n, M.Point{0n, 3n, 0n}, 0n, 0n, 0n},
     M.Solid{0n, M.Point{0n, 3n, 0n}, 0n, 0n, 0n},
     M.Solid{7n, M.Point{0n, 3n, 0n}, 0n, 0n, 0n}], q, ans)

def low() -> thin(M.Stand{M.Point{0n, 2n, 0n}}, M.Clear{}):
  ({==}, {==})

def high() -> thin(M.Stand{M.Point{0n, 3n, 0n}}, M.Clear{}):
  ({==}, {==})

def ascent() -> thin(M.Route{M.Point{0n, 2n, 0n}, [M.Y{3n}]}, M.Blocked{0n, 0n, 1n, 7n}):
  ({==}, {==})

def descent() -> thin(M.Route{M.Point{0n, 3n, 0n}, [M.Y{2n}]}, M.Blocked{0n, 0n, 1n, 7n}):
  ({==}, {==})

def up() -> thin(M.Route{M.Point{0n, 0n, 0n}, [M.Y{5n}]}, M.Blocked{0n, 2n, 1n, 7n}):
  ({==}, {==})

def down() -> thin(M.Route{M.Point{0n, 6n, 0n}, [M.Y{0n}]}, M.Blocked{0n, 2n, 0n, 9n}):
  ({==}, {==})

def pauses() -> thin(M.Route{M.Point{0n, 0n, 0n},
    [M.X{0n}, M.Y{0n}, M.Z{0n}, M.Y{2n}, M.Y{3n}, M.Y{4n}]}, M.Blocked{4n, 0n, 1n, 7n}):
  ({==}, {==})

# At x=5, box 0 just grazes, box 1 touches the ceiling, box 2 overlaps.
def wide(-q: M.Query, -ans: M.Answer) -> Type:
  both(M.Body{1n, 2n},
    [M.Solid{8n, M.Point{1n, 1n, 2n}, 1n, 0n, 1n},
     M.Solid{2n, M.Point{2n, 3n, 2n}, 1n, 0n, 1n},
     M.Solid{0n, M.Point{2n, 1n, 2n}, 1n, 0n, 0n}], q, ans)

def empty() -> wide(M.EmptyRoute{}, M.Clear{}):
  ({==}, {==})

def parked() -> wide(M.Route{M.Point{5n, 0n, 2n}, []}, M.Clear{}):
  ({==}, {==})

def stand() -> wide(M.Stand{M.Point{5n, 0n, 2n}}, M.Blocked{0n, 0n, 2n, 0n}):
  ({==}, {==})

def wait() -> wide(M.Route{M.Point{5n, 0n, 2n}, [M.Z{2n}, M.X{4n}]}, M.Blocked{0n, 0n, 2n, 0n}):
  ({==}, {==})

def inward() -> wide(M.Route{M.Point{5n, 0n, 2n}, [M.X{4n}]}, M.Blocked{0n, 0n, 0n, 8n}):
  ({==}, {==})

def kiss() -> wide(M.Route{M.Point{8n, 0n, 2n}, [M.X{6n}]}, M.Clear{}):
  ({==}, {==})

def reverse_x() -> wide(M.Route{M.Point{8n, 0n, 2n}, [M.X{3n}]}, M.Blocked{0n, 2n, 2n, 0n}):
  ({==}, {==})

def reverse_z() -> wide(M.Route{M.Point{2n, 0n, 8n}, [M.Z{3n}]}, M.Blocked{0n, 2n, 0n, 8n}):
  ({==}, {==})
