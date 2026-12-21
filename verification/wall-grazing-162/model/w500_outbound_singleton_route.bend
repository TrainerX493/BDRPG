import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz_closed.bend as X

# Follow the actual step_when endpoint calculation, with the actual East
# floor from the same frozen scene. This is not evidence follow is enabled.
def east_destination_x(s: M.Scene) -> Nat:
  M.Scene{_, _, east, _, _, half, _, _} = s
  M.x_of(M.centre(east, half))

def east_x_addition() -> {Nat.add(2000n, 1000n) == 3000n : Nat}:
  {==}

def w500_actual_east_destination_x() ->
    {east_destination_x(M.fixture(M.W500{})) == 3000n : Nat}:
  east_x_addition()

def w500_actual_west_query_foot() ->
    {X.state_foot(M.first_state(M.fixture(M.W500{}))) ==
      C.Point{1000n, 0n, 1000n} : C.Point}:
  X.first_w500_foot_is_west_centre()

# One leg contributes one Clear tail; the one-solid scan adds a second.
# The body is the Clear case, and the goal is the actual segment expression.
def singleton_x_from_segment(+body: C.Body, +wall: C.Solid, +foot: C.Point, +x: Nat,
    segment_clear: {C.segment(body, wall, foot, C.destination(C.X{x}, foot), 0n, 0n) ==
      C.Clear{} : C.Answer}) ->
    {C.first(body, [wall], C.Route{foot, [C.X{x}]}) == C.Clear{} : C.Answer}:
  %Equal.sym(C.Answer, C.segment(body, wall, foot, C.destination(C.X{x}, foot), 0n, 0n),
      C.Clear{}, segment_clear) :
    {C.earlier(C.earlier(_, C.Clear{}), C.Clear{}) == C.Clear{} : C.Answer}
  {==}

# This conditional source stage does not import or assume the pending
# moving-segment verdict. The later exact assembly must supply that premise.
def w500_actual_outbound_route_from_segment(segment_clear:
    {C.segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}) ->
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{X.state_foot(M.first_state(M.fixture(M.W500{}))),
        [C.X{east_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}:
  %Equal.sym(C.Point, X.state_foot(M.first_state(M.fixture(M.W500{}))),
      C.Point{1000n, 0n, 1000n}, w500_actual_west_query_foot()) :
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{_, [C.X{east_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}
  %Equal.sym(Nat, east_destination_x(M.fixture(M.W500{})), 3000n, w500_actual_east_destination_x()) :
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{C.Point{1000n, 0n, 1000n}, [C.X{_}]}) == C.Clear{} : C.Answer}
  singleton_x_from_segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
    C.Point{1000n, 0n, 1000n}, 3000n, segment_clear)
