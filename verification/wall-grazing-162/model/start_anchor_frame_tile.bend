import Base
import ./subject.bend as M
import ./proof_support_nat.bend as N

# Isolate exactly the first two checks of the real stationary_anchor.
def state_frame_tile_match(pose: M.State, frame: M.Frame, floor: M.Floor) -> Bool:
  M.State{at, tile, _} = pose
  Bool.and(M.same_frame(at, frame), Nat.is_eq(tile, M.id_of(floor)))

# These are the real W500 frame/tile comparisons, not a claim about X/Z.
def w500_first_state_west_frame_tile_projection() ->
    {state_frame_tile_match(M.first_state(M.fixture(M.W500{})),
      M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}) ==
      Bool.and(M.same_frame(M.Frame{7n, 11n, 13n, 17n}, M.Frame{7n, 11n, 13n, 17n}),
        Nat.is_eq(23n, 23n)) : Bool}:
  {==}

def w500_first_state_west_frame_tile() ->
    {state_frame_tile_match(M.first_state(M.fixture(M.W500{})),
      M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}) == True{} : Bool}:
  Equal.trans(Bool,
    state_frame_tile_match(M.first_state(M.fixture(M.W500{})),
      M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}),
    Bool.and(M.same_frame(M.Frame{7n, 11n, 13n, 17n}, M.Frame{7n, 11n, 13n, 17n}),
      Nat.is_eq(23n, 23n)),
    True{}, w500_first_state_west_frame_tile_projection(), N.eq_refl(23n))
