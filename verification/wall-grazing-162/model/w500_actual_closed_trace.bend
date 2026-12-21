import Base
import ./subject.bend as M
import ./w500_east_state.bend as E
import ./w500_trace_return_key.bend as G
import ./w500_positive_trace_conditional.bend as T
import ./w500_actual_return_walk.bend as R

# Apply the actual run trace cut to the checked reverse dispatcher result.
# Only pure aliases for the same scene, return key and full Walk are unfolded
# at the call boundary; neither M.run nor M.follow is evaluated to connect them.
def w500_actual_closed_out_and_back() ->
    {M.run(M.fixture(M.W500{})) ==
      M.OutAndBack{
        M.Walk{M.Neighbor{23n, 61n}, E.east_state(M.fixture(M.W500{}))},
        M.Standable{},
        M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))}} : M.Trace}:
  T.w500_actual_positive_trace_if_reverse(R.w500_actual_return_walk_commits_west())
