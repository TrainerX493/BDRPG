import Base
import ./subject.bend as M
import ./statements.bend as L
import ./w600_first_state.bend as S

# The first two predicates of the actual stationary_anchor, in order.
def state_frame_tile_match(pose: M.State, frame: M.Frame, floor: M.Floor) -> Bool:
  M.State{at, tile, _} = pose
  Bool.and(M.same_frame(at, frame), Nat.is_eq(tile, M.id_of(floor)))

def frozen_a600_frame_tile() ->
    {state_frame_tile_match(L.expect_a600(),
      M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}) == True{} : Bool}:
  {==}

def w600_actual_start_frame_tile() ->
    {state_frame_tile_match(M.first_state(M.fixture(M.W600{})),
      M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}) == True{} : Bool}:
  Equal.trans(Bool,
    state_frame_tile_match(M.first_state(M.fixture(M.W600{})),
      M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}),
    state_frame_tile_match(L.expect_a600(),
      M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}),
    True{},
    Equal.cong(M.State, Bool, pose => state_frame_tile_match(pose,
      M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}),
      M.first_state(M.fixture(M.W600{})), L.expect_a600(), S.w600_first_state_is_expected_a()),
    frozen_a600_frame_tile())
