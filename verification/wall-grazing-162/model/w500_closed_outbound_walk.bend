import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w500_outbound_dispatch.bend as D
import ./w500_actual_outbound_route.bend as R
import ./w500_east_state.bend as E

# Lift the checked full East identity through the same authored Neighbor.
def w500_outbound_walk_canonicalizes() ->
    {M.Walk{M.Neighbor{23n, 61n}, E.east_state(M.fixture(M.W500{}))} ==
      M.Walk{M.Neighbor{23n, 61n}, M.State{M.Frame{7n, 11n, 13n, 17n}, 61n,
        C.Point{3000n, 0n, 1000n}}} : M.Step}:
  Equal.cong(M.State, M.Step, pose => M.Walk{M.Neighbor{23n, 61n}, pose},
    E.east_state(M.fixture(M.W500{})),
    M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}},
    E.w500_east_state_exact())

# Combined source only: the exact dispatcher independent repeat is pending.
def w500_actual_outbound_walk_commits_east() ->
    {M.follow(M.fixture(M.W500{}), M.first_state(M.fixture(M.W500{})), M.Neighbor{23n, 61n}) ==
      M.Walk{M.Neighbor{23n, 61n}, M.State{M.Frame{7n, 11n, 13n, 17n}, 61n,
        C.Point{3000n, 0n, 1000n}}} : M.Step}:
  Equal.trans(M.Step,
    M.follow(M.fixture(M.W500{}), M.first_state(M.fixture(M.W500{})), M.Neighbor{23n, 61n}),
    M.Walk{M.Neighbor{23n, 61n}, E.east_state(M.fixture(M.W500{}))},
    M.Walk{M.Neighbor{23n, 61n}, M.State{M.Frame{7n, 11n, 13n, 17n}, 61n,
      C.Point{3000n, 0n, 1000n}}},
    D.w500_outbound_dispatch_from_clear(R.w500_actual_outbound_route_clear()),
    w500_outbound_walk_canonicalizes())
