import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz.bend as H

# Return precisely the foot of the actual subject State constructor.
def state_foot(pose: M.State) -> C.Point:
  M.State{_, _, foot} = pose
  foot

def first_w500_foot_is_west_centre() ->
    {state_foot(M.first_state(M.fixture(M.W500{}))) ==
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n) : C.Point}:
  {==}

def same_horizontal_from_actual_foot(+a: C.Point, +centre: C.Point,
    projects: {a == centre : C.Point},
    centre_refl: {M.same_horizontal(centre, centre) == True{} : Bool}) ->
    {M.same_horizontal(a, centre) == True{} : Bool}:
  Equal.trans(Bool,
    M.same_horizontal(a, centre), M.same_horizontal(centre, centre), True{},
    Equal.cong(C.Point, Bool, foot => M.same_horizontal(foot, centre),
      a, centre, projects),
    centre_refl)

def w500_first_state_west_horizontal() ->
    {M.same_horizontal(state_foot(M.first_state(M.fixture(M.W500{}))),
      M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n)) == True{} : Bool}:
  same_horizontal_from_actual_foot(
    state_foot(M.first_state(M.fixture(M.W500{}))),
    M.centre(M.Floor{23n, 0n, 0n, 0n}, 1000n),
    first_w500_foot_is_west_centre(),
    H.generated_centre_same_horizontal(23n, 0n, 0n, 0n, 1000n))
