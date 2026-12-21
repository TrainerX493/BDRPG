import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_outbound_pair_keys.bend as K
import ./w600_outbound_dispatch.bend as D
import ./w600_closed_literal_and_query.bend as Q

def w600_actual_outbound_blocked_retains_start() ->
    {M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})),
      K.scene_outbound_key(M.fixture(M.W600{}))) ==
      M.BlockedWalk{K.scene_outbound_key(M.fixture(M.W600{})), C.Blocked{0n, 250n, 0n, 83n},
        M.first_state(M.fixture(M.W600{}))} : M.Step}:
  D.w600_outbound_retains_start_from_blocked(Q.w600_actual_projected_single_x_query_blocked())
