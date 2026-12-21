import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./proof_support_nat.bend as N
import ./w500_start_west_top.bend as T
import ./start_anchor_frame_tile.bend as F
import ./w500_outbound_pair_keys.bend as K
import ./w500_outbound_valid_origin.bend as O
import ./w500_east_state.bend as E

# Same real return key as run's Neighbor(id_of East, id_of West).
def scene_return_key(s: M.Scene) -> M.Key:
  M.Scene{_, west, east, _, _, _, _, _} = s
  M.Neighbor{M.id_of(east), M.id_of(west)}

def w500_return_key_identity() ->
    {scene_return_key(M.fixture(M.W500{})) == M.Neighbor{61n, 23n} : M.Key}:
  {==}

# False/True pair (forward, reverse) passed by actual follow_when to follow_key.
def w500_return_matches_reverse() ->
    {K.reverse_matches(M.fixture(M.W500{}), scene_return_key(M.fixture(M.W500{}))) == True{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(61n, 61n), True{}, N.eq_refl(61n)) :
    {_ && Nat.is_eq(23n, 23n) == True{} : Bool}
  N.eq_refl(23n)

def w500_return_does_not_match_forward() ->
    {K.forward_matches(M.fixture(M.W500{}), scene_return_key(M.fixture(M.W500{}))) == False{} : Bool}:
  %Equal.sym(Bool, Nat.is_eq(23n, 61n), False{}, {==}) :
    {_ && Nat.is_eq(61n, 23n) == False{} : Bool}
  {==}

def w500_east_canonical_frame_tile() ->
    {F.state_frame_tile_match(M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}}, M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}) == True{} : Bool}:
  T.and_from_checks(M.same_frame(M.Frame{7n, 11n, 13n, 17n}, M.Frame{7n, 11n, 13n, 17n}), Nat.is_eq(61n,61n),
    {==}, N.eq_refl(61n))

def w500_east_full_centre() ->
    {C.Point{3000n, 0n, 1000n} == M.centre(M.Floor{61n, 2000n, 0n, 0n}, 1000n) : C.Point}:
  Equal.sym(C.Point, M.centre(M.Floor{61n, 2000n, 0n, 0n}, 1000n), C.Point{3000n, 0n, 1000n},
    Equal.cong(Nat, C.Point, x => C.Point{x, 0n, 1000n},
      Nat.add(2000n, 1000n), 3000n, E.east_x_addition()))

# The actual constructed East state is used, not a substitute origin.
def w500_constructed_east_valid_return_origin() ->
    {M.valid_origin(E.east_state(M.fixture(M.W500{})), M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n) == True{} : Bool}:
  %Equal.sym(M.State, E.east_state(M.fixture(M.W500{})), M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}}, E.w500_east_state_exact()) :
    {M.valid_origin(_, M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n) == True{} : Bool}
  O.origin_from_frame_tile_and_foot(M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}},
    M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n, w500_east_canonical_frame_tile(), w500_east_full_centre())
