import Base
import ./subject.bend as S
import ./statements.bend as L
import ./order.bend as O
import ./proof.bend as P

# Fixed cases with hand-worked answers, for reading the two laws. Along the walk one
# unit is 250 mm, so a default Tile Space is 8 and the default 500 mm body is 2.
# One height unit is 18.75 mm.

# The run in docs/ARCHITECTURE.md: Tile Space centers at 4, 12 and 20 are 0, 150 and
# 300 mm high, with ramps between them and flat halves at both ends.
def run() -> List<&2, S.Patch>:
  [S.Rising{0n, 4n, 0n, 0n}, S.Rising{4n, 8n, 0n, 1n}, S.Rising{12n, 8n, 8n, 1n},
    S.Rising{20n, 4n, 16n, 0n}]

# The same run walked from its high end.
def down() -> List<&2, S.Patch>:
  [S.Falling{0n, 4n, 16n, 0n}, S.Falling{4n, 8n, 8n, 1n}, S.Falling{12n, 8n, 0n, 1n},
    S.Falling{20n, 4n, 0n, 0n}]

# A plain 750 mm step up at 8, then nothing from 16 to 20.
def step() -> List<&2, S.Patch>:
  [S.Rising{0n, 8n, 0n, 0n}, S.Rising{8n, 8n, 40n, 0n}, S.Rising{20n, 4n, 40n, 0n}]

# Centers rest at 18.75, 168.75 and 300 mm, not at 0, 150 and 300.
def run_centers() ->
    Pair({S.body_base(run(), 3n, 2n) == Some{1n} : Maybe<&2, Nat>},
      Pair({S.body_base(run(), 11n, 2n) == Some{9n} : Maybe<&2, Nat>},
        {S.body_base(run(), 19n, 2n) == Some{16n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

def down_centers() ->
    Pair({S.body_base(down(), 3n, 2n) == Some{16n} : Maybe<&2, Nat>},
      Pair({S.body_base(down(), 11n, 2n) == Some{9n} : Maybe<&2, Nat>},
        {S.body_base(down(), 19n, 2n) == Some{1n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# Short of the step, touching it, and up on it.
def step_heights() ->
    Pair({S.body_base(step(), 5n, 2n) == Some{0n} : Maybe<&2, Nat>},
      Pair({S.body_base(step(), 6n, 2n) == Some{40n} : Maybe<&2, Nat>},
        {S.body_base(step(), 9n, 2n) == Some{40n} : Maybe<&2, Nat>})):
  ({==}, ({==}, {==}))

# The gap holds nobody up unless the body still touches an edge.
def gap_heights() ->
    Pair({S.body_base(step(), 16n, 2n) == Some{40n} : Maybe<&2, Nat>},
      {S.body_base(step(), 17n, 2n) == None{} : Maybe<&2, Nat>}):
  ({==}, {==})

# Steep pieces that start away from 0 and off the ground: 22 at the high end, 7 at the low.
def steep_heights() ->
    Pair({S.body_base([S.Rising{2n, 5n, 7n, 3n}], 3n, 2n) == Some{16n} : Maybe<&2, Nat>},
      Pair({S.body_base([S.Rising{2n, 5n, 7n, 3n}], 6n, 2n) == Some{22n} : Maybe<&2, Nat>},
        Pair({S.body_base([S.Falling{2n, 5n, 7n, 3n}], 1n, 2n) == Some{22n} : Maybe<&2, Nat>},
          {S.body_base([S.Falling{2n, 5n, 7n, 3n}], 4n, 2n) == Some{16n} : Maybe<&2, Nat>}))):
  ({==}, ({==}, ({==}, {==})))

# The meaning gives those heights too, and is a claim about places, not about the model.
def steep_surface() ->
    Pair({L.surface(S.Rising{2n, 5n, 7n, 3n}, 5n) == 16n : Nat},
      {L.surface(S.Falling{2n, 5n, 7n, 3n}, 4n) == 16n : Nat}):
  ({==}, {==})

def claims_places(claim: L.Highest(run(), 11n, 2n, Some{9n})) ->
    Pair(L.Reached(run(), 11n, 2n, 9n), L.NothingAbove(run(), 11n, 2n, 9n)):
  claim

def is_nine(m: Maybe<&2, Nat>) -> Bool:
  match m:
    case None{}:
      False{}
    case Some{y}:
      Nat.is_eq(y, 9n)

# At the middle of the run, the meaning itself rejects every answer but 168.75 mm.
def only_nine(m: Maybe<&2, Nat>, wrong: {is_nine(m) == False{} : Bool},
    claim: L.Highest(run(), 11n, 2n, m)) -> Empty:
  O.clash(is_nine(m), wrong,
    Equal.sym(Bool, True{}, is_nine(m),
      Equal.cong(Maybe<&2, Nat>, Bool, x => is_nine(x), Some{9n}, m,
        P.unique(run(), 11n, 2n, Some{9n}, m, P.scan_fits(run(), 11n, 2n), claim))))

# The authored center height, a height above the floor, and no support at all.
def center_height_is_wrong(claim: L.Highest(run(), 11n, 2n, Some{8n})) -> Empty:
  only_nine(Some{8n}, {==}, claim)

def floating_is_wrong(claim: L.Highest(run(), 11n, 2n, Some{10n})) -> Empty:
  only_nine(Some{10n}, {==}, claim)

def falling_through_is_wrong(claim: L.Highest(run(), 11n, 2n, None{})) -> Empty:
  only_nine(None{}, {==}, claim)
