import Base
import ../connections.bend as C
import ../ordinary-default-162/policy.bend as P

# Positive rise 1+extra saved ticks; the lower datum and two adjacent
# cardinal columns are fixed. No doors, jumps, or further floors.
type MarkCase is Data:
  Clear{}
  LowFace{}
  HighFace{}
  LowFar{}
  HighFar{}

def low() -> C.Floor:
  C.Floor{1n, C.Pos{0n}, C.Pos{1n}, C.Pos{0n}}

def high(extra: Nat) -> C.Floor:
  C.Floor{2n, C.Pos{0n}, C.Pos{0n}, C.Pos{1n+extra}}

def boundary(choice: MarkCase) -> List<&2, C.Boundary>:
  match choice:
    case Clear{}:
      Nil{}
    case LowFace{}:
      [C.Boundary{1n, C.North{}, C.Wall{}}]
    case HighFace{}:
      [C.Boundary{2n, C.South{}, C.Wall{}}]
    case LowFar{}:
      [C.Boundary{1n, C.South{}, C.Wall{}}]
    case HighFar{}:
      [C.Boundary{2n, C.North{}, C.Wall{}}]

# Use the existing checked default, not a private new reach setting.
def plan(extra: Nat, choice: MarkCase) -> C.Plan:
  C.Plan{P.ordinary_default_reach(), [low(), high(extra)], boundary(choice), Nil{}}

def lower_read(+extra: Nat, +choice: MarkCase) -> Maybe<&2, C.PlacedFace>:
  +p : C.Plan = plan(extra, choice)
  C.face_on.numbered(p, C.Plan.boundaries(p), C.edge(low(), C.North{}), 1n)

def upper_read(+extra: Nat, +choice: MarkCase) -> Maybe<&2, C.PlacedFace>:
  +p : C.Plan = plan(extra, choice)
  C.face_on.numbered(p, C.Plan.boundaries(p), C.edge(high(extra), C.South{}), 1n)

# Independent expectations for the authored placement; one boundary,
# when present, has ordinal 1. A wall on the far side is not a facing wall.
def lower_expected(choice: MarkCase) -> Maybe<&2, C.PlacedFace>:
  match choice:
    case LowFace{}:
      Some{C.PlacedFace{C.Wall{}, 1n}}
    case _:
      None{}

def upper_expected(choice: MarkCase) -> Maybe<&2, C.PlacedFace>:
  match choice:
    case HighFace{}:
      Some{C.PlacedFace{C.Wall{}, 1n}}
    case _:
      None{}

def passage_expected(choice: MarkCase) -> Maybe<&2, C.Crossing>:
  match choice:
    case LowFace{}:
      None{}
    case HighFace{}:
      None{}
    case _:
      Some{C.OnFoot{}}

# The expected inclusive bound is a literal 70, independent of the
# actual P.ordinary_default_reach and C.matches computations.
def expected(extra: Nat, choice: MarkCase) -> Maybe<&2, C.Crossing>:
  Bool.pick(Maybe<&2, C.Crossing>, Nat.is_le(1n+extra, 70n), passage_expected(choice), None{})

def MarkDuty(-extra: Nat, -choice: MarkCase) -> Type:
  Pair(
    {lower_read(extra, choice) == lower_expected(choice) : Maybe<&2, C.PlacedFace>},
    {upper_read(extra, choice) == upper_expected(choice) : Maybe<&2, C.PlacedFace>})

def CrossingDuty(-extra: Nat, -choice: MarkCase, -want: Maybe<&2, C.Crossing>) -> Type:
  Pair(
    {C.valid(plan(extra, choice)) == True{} : Bool},
    Pair(
      {C.crossing(plan(extra, choice), low(), high(extra)) == want : Maybe<&2, C.Crossing>},
      {C.crossing(plan(extra, choice), high(extra), low()) == want : Maybe<&2, C.Crossing>}))

law facing_marks:
  for extra: Nat
  for choice: MarkCase
  MarkDuty(extra, choice)

law reciprocal_classification:
  for extra: Nat
  for choice: MarkCase
  CrossingDuty(extra, choice, expected(extra, choice))

# Meaningful literal witnesses: cap=70, one-over=71, facing walls
# on either floor at the cap, and one unrelated wall on either floor.
law boundary_witnesses:
  Pair(CrossingDuty(69n, Clear{}, Some{C.OnFoot{}}),
    Pair(CrossingDuty(70n, Clear{}, None{}),
      Pair(CrossingDuty(69n, LowFace{}, None{}),
        Pair(CrossingDuty(69n, HighFace{}, None{}),
          Pair(CrossingDuty(69n, LowFar{}, Some{C.OnFoot{}}),
               CrossingDuty(69n, HighFar{}, Some{C.OnFoot{}}))))))
