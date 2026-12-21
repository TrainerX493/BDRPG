import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_east_state.bend as E
import ./w500_outbound_moving_segment.bend as T
import ./w500_body_projection.bend as B
import ./w500_wall_projection.bend as W
import ./w500_east_singleton_fold.bend as F

def stored_foot(pose: M.State) -> C.Point:
  M.State{_, _, foot} = pose
  foot

def east_query_foot() -> C.Point:
  stored_foot(E.east_state(M.fixture(M.W500{})))

def w500_east_stored_foot_exact() ->
    {east_query_foot() == C.Point{3000n, 0n, 1000n} : C.Point}:
  Equal.cong(M.State, C.Point, s => stored_foot(s),
    E.east_state(M.fixture(M.W500{})),
    M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}},
    E.w500_east_state_exact())

def w500_east_same_point_segment_clear() ->
    {C.segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
      east_query_foot(), east_query_foot(), 0n, 0n) == C.Clear{} : C.Answer}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W500{})), C.Body{749n, 1799n}, B.w500_projected_body()) :
    {C.segment(_, M.projected_wall(M.fixture(M.W500{})), east_query_foot(), east_query_foot(), 0n, 0n) ==
      C.Clear{} : C.Answer}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W500{})),
    C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n}, W.w500_projected_wall()) :
    {C.segment(C.Body{749n, 1799n}, _, east_query_foot(), east_query_foot(), 0n, 0n) ==
      C.Clear{} : C.Answer}
  Equal.trans(C.Answer, C.segment(C.Body{749n, 1799n},
    C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n},
    east_query_foot(), east_query_foot(), 0n, 0n),
    C.segment(C.Body{749n, 1799n},
      C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n},
      C.Point{3000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n),
    C.Clear{},
    Equal.cong(C.Point, C.Answer,
      foot => C.segment(C.Body{749n, 1799n},
        C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n}, foot, foot, 0n, 0n),
      east_query_foot(), C.Point{3000n, 0n, 1000n}, w500_east_stored_foot_exact()),
    T.w500_moving_segment_from_z_tangency(3000n, 3000n, 0n))

# Exact stationary collision query; no support/Standing or movement claim.
def w500_east_actual_stationary_collision_clear() ->
    {M.stationary_collision(M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{}))) ==
      C.Clear{} : C.Answer}:
  F.singleton_stand_from_segment(M.projected_body(M.fixture(M.W500{})),
    M.projected_wall(M.fixture(M.W500{})), east_query_foot(),
    w500_east_same_point_segment_clear())
