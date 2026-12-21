import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C

def east_x_addition() -> {Nat.add(2000n, 1000n) == 3000n : Nat}:
  {==}

# No follow/arrival result: select the actual authored East from the actual scene.
def east_state(s: M.Scene) -> M.State:
  M.Scene{frame, _, east, _, _, half, _, _} = s
  M.state(frame, east, half)

def w500_east_state_projection() ->
    {east_state(M.fixture(M.W500{})) ==
      M.State{M.Frame{7n, 11n, 13n, 17n}, 61n,
        C.Point{Nat.add(2000n, 1000n), 0n, 1000n}} : M.State}:
  {==}

# The expected state is spatial data, identical to original expect_b().
def w500_east_state_exact() ->
    {east_state(M.fixture(M.W500{})) ==
      M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}} : M.State}:
  Equal.trans(M.State, east_state(M.fixture(M.W500{})),
    M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{Nat.add(2000n, 1000n), 0n, 1000n}},
    M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{3000n, 0n, 1000n}},
    w500_east_state_projection(),
    Equal.cong(Nat, M.State,
      x => M.State{M.Frame{7n, 11n, 13n, 17n}, 61n, C.Point{x, 0n, 1000n}},
      Nat.add(2000n, 1000n), 3000n, east_x_addition()))
