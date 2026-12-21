import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./model_tangency.bend as T
import ./authored_segment.bend as A
import ./w500_body_projection.bend as B
import ./w500_wall_projection.bend as W

# The stock moving segment keeps the two X endpoints open. Y is shared
# and open; only Z is fixed. All X/Y arithmetic remains in the motive.
def w500_moving_segment_from_z_tangency(+x: Nat, +u: Nat, +y: Nat) ->
    {C.segment(C.Body{749n, 1799n},
      C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n},
      C.Point{x, y, 1000n}, C.Point{u, y, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}:
  %T.model_z_touches() :
    {C.contact(C.axis(x, u, 2000n, 2000n, 750n, 750n),
      C.axis(y, y, 0n, 3000n, 0n, 1800n), _, 0n, 0n, 83n) == C.Clear{} : C.Answer}
  A.contact_without_z(C.axis(x, u, 2000n, 2000n, 750n, 750n),
    C.axis(y, y, 0n, 3000n, 0n, 1800n))

# Pin the real projected body/wall. The two points are literal here;
# real stored foot and destination projection are not transported yet.
def w500_projected_outbound_moving_segment_clear() ->
    {C.segment(M.projected_body(M.fixture(M.W500{})), M.projected_wall(M.fixture(M.W500{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) ==
      C.Clear{} : C.Answer}:
  %Equal.sym(C.Body, M.projected_body(M.fixture(M.W500{})), C.Body{749n, 1799n}, B.w500_projected_body()) :
    {C.segment(_, M.projected_wall(M.fixture(M.W500{})),
      C.Point{1000n, 0n, 1000n}, C.Point{3000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}
  %Equal.sym(C.Solid, M.projected_wall(M.fixture(M.W500{})),
    C.Solid{83n, C.Point{2000n, 0n, 1750n}, 1999n, 3000n, 499n}, W.w500_projected_wall()) :
    {C.segment(C.Body{749n, 1799n}, _, C.Point{1000n, 0n, 1000n},
      C.Point{3000n, 0n, 1000n}, 0n, 0n) == C.Clear{} : C.Answer}
  w500_moving_segment_from_z_tangency(1000n, 3000n, 0n)
