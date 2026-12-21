import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./w600_start_horizontal.bend as X
import ./w600_outbound_link_gate.bend as L
import ./w600_outbound_pair_keys.bend as K
import ./w600_outbound_valid_origin.bend as O
import ./w500_valid_body_gate.bend as B
import ./w600_actual_single_x_query.bend as Q

def w600_outbound_ready_gate() ->
    {Bool.and(M.valid_origin(M.first_state(M.fixture(M.W600{})), M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n)) == True{} : Bool}:
  B.and_checked_true(M.valid_origin(M.first_state(M.fixture(M.W600{})), M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n),
    O.w600_first_state_west_valid_origin(), B.w500_body_support_gate_true())

def w600_outbound_literal_key_from_blocked(route_blocked:
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
        C.Route{X.state_foot(M.first_state(M.fixture(M.W600{}))), [C.X{Q.east_destination_x(M.fixture(M.W600{}))}]}) == C.Blocked{0n, 250n, 0n, 83n} : C.Answer}) ->
    {M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}) ==
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))} : M.Step}:
  %Equal.sym(Bool, L.scene_link_gate(M.fixture(M.W600{})), True{}, L.w600_authored_link_gate()) :
    {M.follow_when(_, M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}, M.Floor{23n, 0n, 0n, 0n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))} : M.Step}
  %Equal.sym(Bool, M.pair_key(M.id_of(M.Floor{23n, 0n, 0n, 0n}), M.id_of(M.Floor{61n, 2000n, 0n, 0n}), M.Neighbor{23n, 61n}), True{}, K.w600_outbound_matches_forward_literal()) :
    {M.follow_key(_, M.pair_key(M.id_of(M.Floor{61n, 2000n, 0n, 0n}), M.id_of(M.Floor{23n, 0n, 0n, 0n}), M.Neighbor{23n, 61n}), M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}, M.Floor{23n, 0n, 0n, 0n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))} : M.Step}
  %Equal.sym(Bool, Bool.and(M.valid_origin(M.first_state(M.fixture(M.W600{})), M.Frame{7n, 11n, 13n, 19n}, M.Floor{23n, 0n, 0n, 0n}, 1000n), M.supported(750n, 1000n, 1800n)), True{}, w600_outbound_ready_gate()) :
    {M.step_when(_, M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}, M.Floor{61n, 2000n, 0n, 0n}) ==
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))} : M.Step}
  %Equal.sym(C.Answer, C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
        C.Route{X.state_foot(M.first_state(M.fixture(M.W600{}))), [C.X{Q.east_destination_x(M.fixture(M.W600{}))}]}), C.Blocked{0n, 250n, 0n, 83n}, route_blocked) :
    {M.step_answer(_, M.Neighbor{23n, 61n}, M.first_state(M.fixture(M.W600{})), M.state(M.Frame{7n, 11n, 13n, 19n}, M.Floor{61n, 2000n, 0n, 0n}, 1000n)) ==
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))} : M.Step}
  {==}

def w600_outbound_retains_start_from_blocked(route_blocked:
    {C.first(M.projected_body(M.fixture(M.W600{})), [M.projected_wall(M.fixture(M.W600{}))],
      C.Route{X.state_foot(M.first_state(M.fixture(M.W600{}))),
        [C.X{Q.east_destination_x(M.fixture(M.W600{}))}]}) == C.Blocked{0n, 250n, 0n, 83n} : C.Answer}) ->
    {M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})),
      K.scene_outbound_key(M.fixture(M.W600{}))) ==
      M.BlockedWalk{K.scene_outbound_key(M.fixture(M.W600{})), C.Blocked{0n, 250n, 0n, 83n},
        M.first_state(M.fixture(M.W600{}))} : M.Step}:
  Equal.trans(M.Step,
    M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), K.scene_outbound_key(M.fixture(M.W600{}))),
    M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}),
    M.BlockedWalk{K.scene_outbound_key(M.fixture(M.W600{})), C.Blocked{0n, 250n, 0n, 83n},
      M.first_state(M.fixture(M.W600{}))},
    Equal.cong(M.Key, M.Step, key => M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), key),
      K.scene_outbound_key(M.fixture(M.W600{})), M.Neighbor{23n, 61n}, K.w600_outbound_key_identity()),
    Equal.trans(M.Step,
      M.follow(M.fixture(M.W600{}), M.first_state(M.fixture(M.W600{})), M.Neighbor{23n, 61n}),
      M.BlockedWalk{M.Neighbor{23n, 61n}, C.Blocked{0n, 250n, 0n, 83n}, M.first_state(M.fixture(M.W600{}))},
      M.BlockedWalk{K.scene_outbound_key(M.fixture(M.W600{})), C.Blocked{0n, 250n, 0n, 83n},
        M.first_state(M.fixture(M.W600{}))},
      w600_outbound_literal_key_from_blocked(route_blocked),
      Equal.cong(M.Key, M.Step, key => M.BlockedWalk{key, C.Blocked{0n, 250n, 0n, 83n},
        M.first_state(M.fixture(M.W600{}))}, M.Neighbor{23n, 61n}, K.scene_outbound_key(M.fixture(M.W600{})),
        Equal.sym(M.Key, K.scene_outbound_key(M.fixture(M.W600{})), M.Neighbor{23n, 61n},
          K.w600_outbound_key_identity()))))
