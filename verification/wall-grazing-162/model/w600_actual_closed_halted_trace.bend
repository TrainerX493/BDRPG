import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_outbound_pair_keys.bend as K
import ./w600_actual_closed_retained.bend as R
import ./w600_first_state.bend as F
import ./statements.bend as L

def s600() -> M.Scene:
  M.fixture(M.W600{})

def return_key(s: M.Scene) -> M.Key:
  M.Scene{_, west, east, _, _, _, _, _} = s
  M.Neighbor{M.id_of(east), M.id_of(west)}

def actual_outbound() -> M.Step:
  M.follow(s600(), M.first_state(s600()), K.scene_outbound_key(s600()))

def retained_blocked() -> M.Step:
  M.BlockedWalk{K.scene_outbound_key(s600()), C.Blocked{0n, 250n, 0n, 83n}, M.first_state(s600())}

def halt_with(+key: M.Key, +pose: M.State) -> M.Trace:
  M.Halted{M.BlockedWalk{key, C.Blocked{0n, 250n, 0n, 83n}, pose}}

# Reduce only the real run projection, before follow can determine its result.
def w600_run_projection() ->
    {M.run(s600()) == M.resume(actual_outbound(), s600(), return_key(s600())) : M.Trace}:
  {==}

# The Step is the checked outcome of actual follow, not a supplied substitute.
# Only the BlockedWalk branch of resume is reduced.
def w600_actual_resume_halts() ->
    {M.resume(actual_outbound(), s600(), return_key(s600())) ==
      halt_with(K.scene_outbound_key(s600()), M.first_state(s600())) : M.Trace}:
  Equal.cong(M.Step, M.Trace, step => M.resume(step, s600(), return_key(s600())),
    actual_outbound(), retained_blocked(),
    R.w600_actual_outbound_blocked_retains_start())

def w600_halt_retains_exact_start() ->
    {halt_with(K.scene_outbound_key(s600()), M.first_state(s600())) ==
      halt_with(M.Neighbor{23n, 61n}, L.expect_a600()) : M.Trace}:
  Equal.trans(M.Trace, halt_with(K.scene_outbound_key(s600()), M.first_state(s600())),
    halt_with(M.Neighbor{23n, 61n}, M.first_state(s600())),
    halt_with(M.Neighbor{23n, 61n}, L.expect_a600()),
    Equal.cong(M.Key, M.Trace, key => halt_with(key, M.first_state(s600())),
      K.scene_outbound_key(s600()), M.Neighbor{23n, 61n}, K.w600_outbound_key_identity()),
    Equal.cong(M.State, M.Trace, pose => halt_with(M.Neighbor{23n, 61n}, pose),
      M.first_state(s600()), L.expect_a600(), F.w600_first_state_is_expected_a()))

def w600_actual_run_halts_retaining_west() ->
    {M.run(M.fixture(M.W600{})) ==
      M.Halted{M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n},
        M.State{M.Frame{7n, 11n, 13n, 19n}, 23n, C.Point{1000n, 0n, 1000n}}}} : M.Trace}:
  Equal.trans(M.Trace, M.run(s600()),
    M.resume(actual_outbound(), s600(), return_key(s600())),
    halt_with(M.Neighbor{23n, 61n}, L.expect_a600()), w600_run_projection(),
    Equal.trans(M.Trace, M.resume(actual_outbound(), s600(), return_key(s600())),
      halt_with(K.scene_outbound_key(s600()), M.first_state(s600())),
      halt_with(M.Neighbor{23n, 61n}, L.expect_a600()),
      w600_actual_resume_halts(), w600_halt_retains_exact_start()))
