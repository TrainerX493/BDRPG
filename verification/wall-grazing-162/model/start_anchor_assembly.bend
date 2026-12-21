import Base
import ./subject.bend as M
import ./start_anchor_frame_tile.bend as FT
import ./start_anchor_xz_closed.bend as XZ

def anchor_parts(+pose: M.State, +frame: M.Frame, +floor: M.Floor, +half: Nat) ->
    {M.stationary_anchor(pose, frame, floor, half) ==
      Bool.and(FT.state_frame_tile_match(pose, frame, floor),
        M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half))) : Bool}:
  match pose:
    case M.State{at, tile, foot}: {==}

def anchor_from_parts(+pose: M.State, +frame: M.Frame, +floor: M.Floor, +half: Nat,
    frame_tile: {FT.state_frame_tile_match(pose, frame, floor) == True{} : Bool},
    horizontal: {M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half)) ==
      True{} : Bool}) ->
    {M.stationary_anchor(pose, frame, floor, half) == True{} : Bool}:
  Equal.trans(Bool, M.stationary_anchor(pose, frame, floor, half),
    Bool.and(FT.state_frame_tile_match(pose, frame, floor),
      M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half))), True{},
    anchor_parts(pose, frame, floor, half),
    Equal.trans(Bool,
      Bool.and(FT.state_frame_tile_match(pose, frame, floor),
        M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half))),
      Bool.and(True{}, M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half))),
      True{},
      Equal.cong(Bool, Bool,
        yes => Bool.and(yes, M.same_horizontal(XZ.state_foot(pose), M.centre(floor, half))),
        FT.state_frame_tile_match(pose, frame, floor), True{}, frame_tile),
      horizontal))

def w500_first_state_west_anchor() ->
    {M.stationary_anchor(M.first_state(M.fixture(M.W500{})),
      M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}, 1000n) == True{} : Bool}:
  anchor_from_parts(M.first_state(M.fixture(M.W500{})),
    M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}, 1000n,
    FT.w500_first_state_west_frame_tile(), XZ.w500_first_state_west_horizontal())
