import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz_closed.bend as X
import ./w500_east_state.bend as E
import ./w500_singleton_return_route.bend as Q
import ./w500_return_moving_segment.bend as S

# Close exactly the same actual reverse query with its sealed segment proof.
# No claim that the return is enabled or commits, or that East is Standable.
def w500_actual_return_query_clear() ->
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
      C.Route{X.state_foot(E.east_state(M.fixture(M.W500{}))),
        [C.X{Q.west_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}:
  Q.w500_actual_return_route_from_segment(S.w500_projected_return_moving_segment_clear())
