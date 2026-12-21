import Base
import ./subject.bend as M
import ./w500_east_support_cut.bend as Cut
import ./w500_east_anchor.bend as Anchor
import ./w500_east_state.bend as State
import ./w500_east_floor_top.bend as Top
import ./w500_valid_body_gate.bend as Body
import ./w500_east_checked_id.bend as Id

# Support predicate only; this does not run stationary collision or a movement.
def w500_east_stationary_support_closed() ->
    {M.supported_stationary(M.fixture(M.W500{}), Cut.east_state(M.fixture(M.W500{}))) ==
      True{} : Bool}:
  Cut.w500_east_stationary_support_cut(
    State.w500_east_state_exact(),
    Anchor.w500_east_state_anchor(),
    Top.w500_east_floor_top(),
    Body.w500_body_support_gate_true(),
    Id.w500_selector_east())
