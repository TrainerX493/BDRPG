import Base
import ./subject.bend as M
import ./w500_east_state.bend as E
import ./w500_return_dispatch_gates.bend as G
import ./w500_return_dispatch.bend as D
import ./w500_actual_return_query.bend as R

# Exact closed composition source only. Conditional dispatcher requires
# its own independent repeat before this can be eligible for runtime review.
def w500_actual_return_walk_commits_west() ->
    {M.follow(M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{}))) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}:
  D.w500_return_dispatch_from_clear(R.w500_actual_return_query_clear())
