import Base

# One straight piece of floor along the walking axis, from `low` to `low + length`.
# All numbers count whole steps of one shared length unit and one shared height unit.
#   Rising:  `foot` high at its low end, `slope` higher per unit towards the far end.
#   Falling: `foot` high at its far end, `slope` higher per unit towards the low end.
# A flat floor is either one with slope 0.
type Patch is Data:
  Rising{low: Nat, length: Nat, foot: Nat, slope: Nat}
  Falling{low: Nat, length: Nat, foot: Nat, slope: Nat}

# The higher of two candidate heights. None means that this candidate gives no support.
def higher(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  match a b:
    case None{} None{}:
      None{}
    case None{} Some{y}:
      Some{y}
    case Some{y} None{}:
      Some{y}
    case Some{+y} Some{+z}:
      Some{Nat.max(y, z)}

def when(active: Bool, y: Nat) -> Maybe<&2, Nat>:
  match active:
    case False{}:
      None{}
    case True{}:
      Some{y}

# The body stands on the closed interval from `back` to `front`.
# While its front edge is on a rising piece, the front edge sets the height.
# Once the front edge is past the far end, that end does, until the back edge leaves it.
def rising(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +front: Nat) -> Maybe<&2, Nat>:
  +end = Nat.add(low, length)
  higher(
    when(Bool.and(Nat.is_le(low, front), Nat.is_le(front, end)),
      Nat.add(foot, Nat.mul(Nat.sub(front, low), slope))),
    when(Bool.and(Nat.is_le(end, front), Nat.is_le(back, end)),
      Nat.add(foot, Nat.mul(length, slope))))

# A falling piece is highest at its low end, then under the back edge.
def falling(+low: Nat, +length: Nat, +foot: Nat, +slope: Nat, +back: Nat, +front: Nat) -> Maybe<&2, Nat>:
  +end = Nat.add(low, length)
  higher(
    when(Bool.and(Nat.is_le(back, low), Nat.is_le(low, front)),
      Nat.add(foot, Nat.mul(length, slope))),
    when(Bool.and(Nat.is_le(low, back), Nat.is_le(back, end)),
      Nat.add(foot, Nat.mul(Nat.sub(end, back), slope))))

def one(patch: Patch, +back: Nat, +front: Nat) -> Maybe<&2, Nat>:
  match patch:
    case Rising{+low, +length, +foot, +slope}:
      rising(low, length, foot, slope, back, front)
    case Falling{+low, +length, +foot, +slope}:
      falling(low, length, foot, slope, back, front)

def scan(patches: List<&2, Patch>, +back: Nat, +front: Nat) -> Maybe<&2, Nat>:
  match patches:
    case Nil{}:
      None{}
    case Con{patch, rest}:
      higher(one(patch, back, front), scan(rest, back, front))

# Body-base height for a body of this width whose back edge is at `back`.
def body_base(patches: List<&2, Patch>, +back: Nat, width: Nat) -> Maybe<&2, Nat>:
  scan(patches, back, Nat.add(back, width))
