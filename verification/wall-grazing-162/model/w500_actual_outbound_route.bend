import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz_closed.bend as X
import ./w500_outbound_singleton_route.bend as Q
import ./w500_outbound_moving_segment.bend as S

# Connect the exact checked moving segment to the real same-scene query.
# This is only the one-leg collision query, not an enabled move or a commit.
def w500_actual_outbound_route_clear() ->
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{X.state_foot(M.first_state(M.fixture(M.W500{}))),
        [C.X{Q.east_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}:
  Q.w500_actual_outbound_route_from_segment(S.w500_projected_outbound_moving_segment_clear())
