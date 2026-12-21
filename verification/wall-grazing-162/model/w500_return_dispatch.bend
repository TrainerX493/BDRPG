import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./start_anchor_xz_closed.bend as X
import ./w500_outbound_link_gate.bend as L
import ./w500_outbound_pair_keys.bend as K
import ./w500_valid_body_gate.bend as B
import ./w500_east_state.bend as E
import ./w500_return_dispatch_gates.bend as G
import ./w500_singleton_return_route.bend as Q

def w500_return_ready_gate() ->
    {Bool.and(M.valid_origin(E.east_state(M.fixture(M.W500{})), M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n)) == True{} : Bool}:
  B.and_checked_true(M.valid_origin(E.east_state(M.fixture(M.W500{})), M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n),
    G.w500_constructed_east_valid_return_origin(), B.w500_body_support_gate_true())

# Conditional cut: real stock selector and the same full stored East state.
# The actual C.first Clear proof is not imported or called here.
def w500_return_dispatch_from_clear(route_clear:
    {C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
        C.Route{X.state_foot(E.east_state(M.fixture(M.W500{}))), [C.X{Q.west_destination_x(M.fixture(M.W500{}))}]}) == C.Clear{} : C.Answer}) ->
    {M.follow(M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{}))) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}:
  %Equal.sym(Bool, L.scene_link_gate(M.fixture(M.W500{})), True{}, L.w500_authored_link_gate()) :
    {M.follow_when(_, M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{})), M.Floor{23n, 0n, 0n, 0n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}
  %Equal.sym(Bool, K.forward_matches(M.fixture(M.W500{}), G.scene_return_key(M.fixture(M.W500{}))), False{}, G.w500_return_does_not_match_forward()) :
    {M.follow_key(_, M.pair_key(M.id_of(M.Floor{61n, 2000n, 0n, 0n}), M.id_of(M.Floor{23n, 0n, 0n, 0n}), G.scene_return_key(M.fixture(M.W500{}))), M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{})), M.Floor{23n, 0n, 0n, 0n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}
  %Equal.sym(Bool, K.reverse_matches(M.fixture(M.W500{}), G.scene_return_key(M.fixture(M.W500{}))), True{}, G.w500_return_matches_reverse()) :
    {M.follow_key(False{}, _, M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{})), M.Floor{23n, 0n, 0n, 0n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}
  %Equal.sym(Bool, Bool.and(M.valid_origin(E.east_state(M.fixture(M.W500{})), M.Frame{7n, 11n, 13n, 17n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n)), True{}, w500_return_ready_gate()) :
    {M.step_when(_, M.fixture(M.W500{}), E.east_state(M.fixture(M.W500{})), G.scene_return_key(M.fixture(M.W500{})), M.Floor{23n, 0n, 0n, 0n}) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}
  %Equal.sym(C.Answer, C.first(M.projected_body(M.fixture(M.W500{})), [M.projected_wall(M.fixture(M.W500{}))],
        C.Route{X.state_foot(E.east_state(M.fixture(M.W500{}))), [C.X{Q.west_destination_x(M.fixture(M.W500{}))}]}), C.Clear{}, route_clear) :
    {M.step_answer(_, G.scene_return_key(M.fixture(M.W500{})), E.east_state(M.fixture(M.W500{})), M.state(M.Frame{7n, 11n, 13n, 17n}, M.Floor{23n, 0n, 0n, 0n}, 1000n)) ==
      M.Walk{G.scene_return_key(M.fixture(M.W500{})), M.first_state(M.fixture(M.W500{}))} : M.Step}
  {==}
