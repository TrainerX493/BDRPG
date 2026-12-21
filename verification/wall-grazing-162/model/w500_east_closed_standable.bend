import Base
import ./subject.bend as M
import ./w500_east_state.bend as E
import ./w500_east_support_closed.bend as Support
import ./w500_east_stationary_collision.bend as Collision
import ./w500_standable_from_both.bend as Both

# Exact modeled state only, not a claim any move reaches or returns from it.
def w500_east_actual_standable() ->
    {M.stationary(M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{}))) ==
      M.Standable{} : M.Standing}:
  Both.standable_from_both(M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})),
    Support.w500_east_stationary_support_closed(),
    Collision.w500_east_actual_stationary_collision_clear())
