import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./proof_support_nat.bend as N
import ./w600_start_frame_tile.bend as F
import ./w600_start_horizontal.bend as X
import ./w500_valid_body_gate.bend as T

def same_foot_self(+p: C.Point) -> {M.same_foot(p, p) == True{} : Bool}:
  match p:
    case C.Point{+x, +y, +z}:
      T.and_checked_true(Bool.and(Nat.is_eq(x, x), Nat.is_eq(y, y)), Nat.is_eq(z, z),
        T.and_checked_true(Nat.is_eq(x, x), Nat.is_eq(y, y), N.eq_refl(x), N.eq_refl(y)),
        N.eq_refl(z))

# Prove the stock whole-origin predicate, not just a supporting floor or axis.
def origin_from_frame_tile_and_foot(+pose: M.State, +frame: M.Frame,
    +floor: M.Floor, +half: Nat,
    frame_tile: {F.state_frame_tile_match(pose, frame, floor) == True{} : Bool},
    foot_matches: {X.state_foot(pose) == M.centre(floor, half) : C.Point}) ->
    {M.valid_origin(pose, frame, floor, half) == True{} : Bool}:
  match pose:
    case M.State{+at, +tile, +foot}:
      T.and_checked_true(Bool.and(M.same_frame(at, frame), Nat.is_eq(tile, M.id_of(floor))),
        M.same_foot(foot, M.centre(floor, half)), frame_tile,
        Equal.trans(Bool, M.same_foot(foot, M.centre(floor, half)),
          M.same_foot(M.centre(floor, half), M.centre(floor, half)), True{},
          Equal.cong(C.Point, Bool, p => M.same_foot(p, M.centre(floor, half)),
            foot, M.centre(floor, half), foot_matches),
          same_foot_self(M.centre(floor, half))))

def w600_first_state_west_valid_origin() ->
    {M.valid_origin(M.first_state(M.fixture(M.W600{})), M.Frame{7n, 11n, 13n, 19n},
       M.Floor{23n, 0n, 0n, 0n}, 1000n) == True{} : Bool}:
  origin_from_frame_tile_and_foot(M.first_state(M.fixture(M.W600{})), M.Frame{7n, 11n, 13n, 19n},
    M.Floor{23n, 0n, 0n, 0n}, 1000n, F.w600_actual_start_frame_tile(), X.actual_first_foot_matches_west_centre())
