import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_start_horizontal.bend as H
import ./w600_outbound_x.bend as X
import ./w600_outbound_y.bend as Y
import ./w600_outbound_z.bend as Z
import ./w600_outbound_segment_conditional.bend as S
import ./w600_actual_single_x_query.bend as Q

def w600_actual_projected_literal_outbound_segment_blocked() ->
    {C.segment(M.projected_body(M.fixture(M.W600{})), M.projected_wall(M.fixture(M.W600{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) ==
      C.Blocked{0n, 250n, 0n, 83n} : C.Answer}:
  S.w600_literal_outbound_segment_from_axes(X.w600_projected_outbound_x_first_entry(),
    Y.w600_projected_outbound_y_overlap(), Z.w600_projected_outbound_z_overlap())

def w600_actual_projected_single_x_query_blocked() ->
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
      C.Route{H.state_foot(M.first_state(M.fixture(M.W600{}))),
        [C.X{Q.east_destination_x(M.fixture(M.W600{}))}]}) == C.Blocked{0n, 250n, 0n, 83n} : C.Answer}:
  Q.w600_actual_single_x_route_from_literal_segment(w600_actual_projected_literal_outbound_segment_blocked())
