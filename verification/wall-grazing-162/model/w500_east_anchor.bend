import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./proof_support_nat.bend as N
import ./start_anchor_frame_tile.bend as FT
import ./start_anchor_xz.bend as H
import ./start_anchor_xz_closed.bend as XZ
import ./start_anchor_assembly.bend as A

def east_state(s: M.Scene) -> M.State:
  M.Scene{frame, _, east, _, _, half, _, _} = s
  M.state(frame, east, half)

def east_frame() -> M.Frame:
  M.Frame{7n, 11n, 13n, 17n}

def east_floor() -> M.Floor:
  M.Floor{61n, 2000n, 0n, 0n}

def east_frame_tile_projection() ->
    {FT.state_frame_tile_match(east_state(M.fixture(M.W500{})), east_frame(), east_floor()) ==
      Bool.and(M.same_frame(east_frame(), east_frame()), Nat.is_eq(61n, 61n)) : Bool}:
  {==}

def east_frame_tile() ->
    {FT.state_frame_tile_match(east_state(M.fixture(M.W500{})), east_frame(), east_floor()) ==
      True{} : Bool}:
  Equal.trans(Bool,
    FT.state_frame_tile_match(east_state(M.fixture(M.W500{})), east_frame(), east_floor()),
    Bool.and(M.same_frame(east_frame(), east_frame()), Nat.is_eq(61n, 61n)), True{},
    east_frame_tile_projection(), N.eq_refl(61n))

def east_centre_projection() ->
    {XZ.state_foot(east_state(M.fixture(M.W500{}))) == M.centre(east_floor(), 1000n) : C.Point}:
  {==}

# Anchor only: no physical support/standing, collision, or reachability.
def w500_east_state_anchor() ->
    {M.stationary_anchor(east_state(M.fixture(M.W500{})), east_frame(), east_floor(), 1000n) ==
      True{} : Bool}:
  A.anchor_from_parts(east_state(M.fixture(M.W500{})), east_frame(), east_floor(), 1000n,
    east_frame_tile(),
    XZ.same_horizontal_from_actual_foot(XZ.state_foot(east_state(M.fixture(M.W500{}))),
      M.centre(east_floor(), 1000n), east_centre_projection(),
      H.generated_centre_same_horizontal(61n, 2000n, 0n, 0n, 1000n)))
