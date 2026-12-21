import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_outbound_moving_segment.bend as O
import ./w500_body_projection.bend as B
import ./w500_wall_projection.bend as W

# Literal endpoints only. The sealed open segment lemma allows both X
# endpoints to vary, retaining Y and Z; no numeric X/Y sweep is re-evaluated.
def w500_projected_return_moving_segment_clear() ->
    {C.segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
      C.Point{3000n, 0n, 1000n}, C.Point{1000n, 0n, 1000n}, 0n, 0n) ==
      C.Clear{} : C.Answer}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W500{})), C.Body{749n, 1799n}, B.w500_projected_body()) :
    {C.segment(_, M.projected_wall(M.fixture(M.W500{})),
      C.Point{3000n, 0n, 1000n}, C.Point{1000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W500{})),
    C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n}, W.w500_projected_wall()) :
    {C.segment(C.Body{749n, 1799n}, _, C.Point{3000n, 0n, 1000n},
      C.Point{1000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}
  O.w500_moving_segment_from_z_tangency(3000n, 1000n, 0n)
