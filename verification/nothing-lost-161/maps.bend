import Base
import ./subject.bend as M

# Small maps, places and histories that the examples and the controls share.

def p(x: Nat, z: Nat, h: Nat) -> M.Place:
  M.Place{x, z, h}

def c(x: Nat, z: Nat) -> M.Cell:
  M.Cell{x, z}

# The west side of a place, and its north side.
def west(x: Nat, z: Nat, h: Nat) -> M.Line:
  M.Line{x, z, h, True{}}

def north(x: Nat, z: Nat, h: Nat) -> M.Line:
  M.Line{x, z, h, False{}}

# With these things on it. The next floor, side and portal get number 10.
def map(things: List<&2, M.Thing>) -> M.Version:
  M.Version{things, 9n, 9n, 9n}

# Two floors side by side with a door between them, a wall, a portal, a Ramp, the Start, an anchor, and
# two settings. Side sorts are 0 for a wall and 1 for a door, finishes 0 for a Step and 1 for a Ramp.
def two() -> M.Version:
  map([M.Floor{1n, p(0n, 0n, 0n)}, M.Floor{2n, p(1n, 0n, 0n)}, M.Side{1n, west(1n, 0n, 0n), 1n}, M.Side{2n, north(0n, 0n, 0n), 0n},
    M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 1n}, M.Start{1n, 3n}, M.Hung{0n, 1n, 1n, 7n}, M.Alone{1n, 0n, 30n}, M.Alone{2n, 0n, 1n}])

# Three in a row, with a portal and a Ramp between the first two and a Step between the last two.
def three() -> M.Version:
  map([M.Floor{1n, p(0n, 0n, 0n)}, M.Floor{2n, p(1n, 0n, 0n)}, M.Floor{3n, p(2n, 0n, 0n)}, M.Portal{1n, 1n, 2n}, M.Finish{1n, 2n, 1n}, M.Finish{2n, 3n, 0n}])

# Steps in the order in which they happen.
def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def steps(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

# The Start turns to and fro, so that each one is a step.
def turns(n: Nat) -> List<&2, M.Step>:
  match n:
    case 0n:
      Nil{}
    case 1n+(+n):
      M.Change{M.Face{n}} <> turns(n)

def often(n: Nat, +step: M.Step, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match n:
    case 0n:
      history
    case 1n+n:
      step <> often(n, step, history)
