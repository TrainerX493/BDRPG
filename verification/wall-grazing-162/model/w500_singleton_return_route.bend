import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz_closed.bend as X
import ./w500_outbound_singleton_route.bend as Q
import ./w500_east_state.bend as E

# Match the same real step_when centre projection, selecting original West.
def west_destination_x(s: M.Scene) -> Nat:
  M.Scene{_, west, _, _, _, half, _, _} = s
  M.x_of(M.centre(west, half))

def w500_actual_west_destination_x() ->
    {west_destination_x(M.fixture(M.W500{})) == 1000n : Nat}:
  {==}

def w500_constructed_east_query_foot() ->
    {X.state_foot(E.east_state(M.fixture(M.W500{}))) ==
      C.Point{3000n, 0n, 1000n} : C.Point}:
  Equal.cong(M.State, C.Point, s => X.state_foot(s),
    E.east_state(M.fixture(M.W500{})),
    M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}},
    E.w500_east_state_exact())

# Query only. The reverse literal segment is a typed premise, not imported.
def w500_actual_return_route_from_segment(segment_clear:
    {C.segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
      C.Point{3000n, 0n, 1000n}, C.Point{1000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}) ->
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{X.state_foot(E.east_state(M.fixture(M.W500{}))),
        [C.X{west_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}:
  %Equal.sym(C.Point, X.state_foot(E.east_state(M.fixture(M.W500{}))),
      C.Point{3000n, 0n, 1000n}, w500_constructed_east_query_foot()) :
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{_, [C.X{west_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}
  %Equal.sym(Nat, west_destination_x(M.fixture(M.W500{})), 1000n, w500_actual_west_destination_x()) :
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{C.Point{3000n, 0n, 1000n}, [C.X{_}]}) == C.Clear{} : C.Answer}
  Q.singleton_x_from_segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
    C.Point{3000n, 0n, 1000n}, 1000n, segment_clear)
