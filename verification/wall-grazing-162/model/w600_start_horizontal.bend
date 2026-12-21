import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./proof_support_nat.bend as N
import ./statements.bend as L
import ./w600_first_state.bend as S

# Establish actual same_horizontal for identical open coordinates; never
# reduce a large closed same-value Nat comparison by reflexivity.
def same_horizontal_same_point(+x: Nat, +y: Nat, +z: Nat) ->
    {M.same_horizontal(C.Point{x, y, z}, C.Point{x, y, z}) == True{} : Bool}:
  Equal.trans(Bool,
    M.same_horizontal(C.Point{x, y, z}, C.Point{x, y, z}),
    Bool.and(Nat.is_eq(x, x), Nat.is_eq(z, z)), True{}, {==},
    Equal.trans(Bool,
      Bool.and(Nat.is_eq(x, x), Nat.is_eq(z, z)),
      Bool.and(True{}, Nat.is_eq(z, z)), True{},
      Equal.cong(Bool, Bool, b => Bool.and(b, Nat.is_eq(z, z)),
        Nat.is_eq(x, x), True{}, N.eq_refl(x)),
      N.eq_refl(z)))

def state_foot(pose: M.State) -> C.Point:
  M.State{_, _, foot} = pose
  foot

def actual_first_foot_matches_west_centre() ->
    {state_foot(M.first_state(M.fixture(M.W600{}))) ==
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n) : C.Point}:
  Equal.trans(C.Point,
    state_foot(M.first_state(M.fixture(M.W600{}))), state_foot(L.expect_a600()),
    M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n),
    Equal.cong(M.State, C.Point, pose => state_foot(pose),
      M.first_state(M.fixture(M.W600{})), L.expect_a600(), S.w600_first_state_is_expected_a()),
    {==})

def w600_actual_start_horizontal() ->
    {M.same_horizontal(state_foot(M.first_state(M.fixture(M.W600{}))),
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n)) == True{} : Bool}:
  Equal.trans(Bool,
    M.same_horizontal(state_foot(M.first_state(M.fixture(M.W600{}))),
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n)),
    M.same_horizontal(M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n),
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n)),
    True{},
    Equal.cong(C.Point, Bool, foot => M.same_horizontal(foot,
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n)),
      state_foot(M.first_state(M.fixture(M.W600{}))),
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n), actual_first_foot_matches_west_centre()),
    same_horizontal_same_point(1000n, 0n, 1000n))
