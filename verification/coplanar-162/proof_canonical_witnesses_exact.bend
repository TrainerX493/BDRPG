import Base
import ./statements/coplanar_types.bend as T
import ./statements/coplanar_exact.bend as A
import ./statements/coplanar_semantics.bend as S
import ./statements/coplanar_interval.bend as I
import ./statements/coplanar_order.bend as O
import ./statements/coplanar_rational_reference.bend as R
import ./statements/coplanar_canonical_law.bend as C
import ./statements/coplanar_witnesses.bend as W
import ./statements/canonical_address_proof.bend as Addresses
import ./proof_canonical_centres.bend as X
import ./proof_canonical_scan_from_parameters.bend as F
import ./proof_canonical_scalar_inverse.bend as Math
import ./proof_canonical_affine_points.bend as Aft
import ./proof_canonical_named.bend as N
import ./proof_canonical_route_context.bend as B
import ./proof_canonical_straight.bend as P
import ./proof_canonical_witness_rejection.bend as Rj
import ./proof_canonical_witness_support.bend as Spt
import ./proof_canonical_route_reflection.bend as Reflection

def reject_after_gate(+p: T.RectPair, +r: T.Route,
    exact: {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    no: {O.check_gate(T.PairReady{p, r}) == False{} : Bool}) -> {O.check(T.Offer{p, r}) == False{} : Bool}:
  %Equal.sym(T.Gate, I.gate(T.Offer{p, r}), T.PairReady{p, r}, exact) : {O.check_gate(_) == False{} : Bool}
  no

def package_noncanonical(+p: T.RectPair, +r: T.Route,
    semantic: {S.classify(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    support: {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    scan: {I.gate(T.Offer{p, r}) == T.PairReady{p, r} : T.Gate},
    vertices: {I.every_vertex(I.bounds(p), B.vertices(r)) == True{} : Bool},
    rejected: {O.check_gate(T.PairReady{p, r}) == False{} : Bool}) -> C.SupportedNoncanonical(p, r):
  (semantic, (Spt.support_by_vertices(p, r, support, vertices), reject_after_gate(p, r, scan, rejected)))

def detour_admitted(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) ->
   {S.classify(T.Offer{p, Spt.generic_detour(p)}) == T.PairReady{p, Spt.generic_detour(p)} : T.Gate}:
  +a = S.first_centre(p)
  +b = S.last_centre(p)
  N.named_semantic(p, [W.lift_z(a), W.lift_z(b)], valid)

def backtrack_admitted(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) ->
   {S.classify(T.Offer{p, Spt.generic_backtrack(p)}) == T.PairReady{p, Spt.generic_backtrack(p)} : T.Gate}:
  N.named_semantic(p, [S.last_centre(p), S.first_centre(p)], valid)

def checked_detour(+p: T.RectPair, valid: Pair({S.valid_pair(p) == True{} : Bool},
      Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool})),
    h: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
    pad: R.AtMost(A.nat(600n), A.nat(Spt.PadFor(p))),
    forward: {A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp}) ->
    C.SupportedNoncanonical(p, Spt.generic_detour(p)):
  (for_semantic, (for_support, for_order)) = valid
  +r = Spt.generic_detour(p)
  package_noncanonical(p, r, detour_admitted(p, for_semantic),
    P.actual_gate(p, r, detour_admitted(p, for_support)), P.actual_gate(p, r, detour_admitted(p, for_order)),
    Spt.detour_vertices(p, F.copy_same(X.y_coord(I.destination(p)), X.y_coord(I.start(p)), h),
      Math.copy_order(A.nat(600n), A.nat(Spt.PadFor(p)), pad)), Rj.detour_order_no(p, forward))

def checked_backtrack(+p: T.RectPair, valid: Pair({S.valid_pair(p) == True{} : Bool},
      Pair({S.valid_pair(p) == True{} : Bool}, {S.valid_pair(p) == True{} : Bool})),
    h: R.Same(X.y_coord(I.destination(p)), X.y_coord(I.start(p))),
    forward: {A.cmp(X.x_coord(I.start(p)), X.x_coord(I.destination(p))) == LT{} : Cmp}) ->
    C.SupportedNoncanonical(p, Spt.generic_backtrack(p)):
  (for_semantic, (for_support, for_order)) = valid
  +r = Spt.generic_backtrack(p)
  package_noncanonical(p, r, backtrack_admitted(p, for_semantic),
    P.actual_gate(p, r, backtrack_admitted(p, for_support)), P.actual_gate(p, r, backtrack_admitted(p, for_order)),
    Spt.backtrack_vertices(p, F.copy_same(X.y_coord(I.destination(p)), X.y_coord(I.start(p)), h)),
    Rj.backtrack_order_no(p, forward))

def detour_alias() -> {Spt.generic_detour(W.pair()) == W.detour() : T.Route}:
  Reflection.route_sound(Spt.generic_detour(W.pair()), W.detour(), {==})

def backtrack_alias() -> {Spt.generic_backtrack(W.pair()) == W.backtrack() : T.Route}:
  Reflection.route_sound(Spt.generic_backtrack(W.pair()), W.backtrack(), {==})

def straight_alias() -> {P.straight_route(W.pair()) == W.straight() : T.Route}:
  Reflection.route_sound(P.straight_route(W.pair()), W.straight(), {==})

def carry_noncanonical(-p: T.RectPair, -a: T.Route, -b: T.Route, same: {a == b : T.Route},
    evidence: C.SupportedNoncanonical(p, a)) -> C.SupportedNoncanonical(p, b):
  %same : C.SupportedNoncanonical(p, _)
  evidence

def carry_positive(-p: T.RectPair, -a: T.Route, -b: T.Route, same: {a == b : T.Route},
    evidence: C.PositiveDuty(p, a)) -> C.PositiveDuty(p, b):
  %same : C.PositiveDuty(p, _)
  evidence

def witness_detour() -> C.SupportedNoncanonical(W.pair(), W.detour()):
  carry_noncanonical(W.pair(), Spt.generic_detour(W.pair()), W.detour(), detour_alias(),
    checked_detour(W.pair(), Aft.three_checks(S.valid_pair(W.pair()), Spt.WitnessPairValid()),
      Spt.witness_level(), Spt.witness_padding(), Rj.example_increasing()))

def witness_backtrack() -> C.SupportedNoncanonical(W.pair(), W.backtrack()):
  carry_noncanonical(W.pair(), Spt.generic_backtrack(W.pair()), W.backtrack(), backtrack_alias(),
    checked_backtrack(W.pair(), Aft.three_checks(S.valid_pair(W.pair()), Spt.WitnessPairValid()),
      Spt.witness_level(), Rj.example_increasing()))

def witness_straight() -> C.StraightDuty(W.pair()):
  P.straight(W.pair(), Spt.WitnessPairValid())

def witness_duty() -> C.WitnessDuty():
  (Spt.WitnessPairValid(), (witness_straight(), (witness_detour(), witness_backtrack())))

def straight_named_template(+p: T.RectPair, valid: {S.valid_pair(p) == True{} : Bool}) ->
    C.PositiveDuty(p, P.straight_route(p)):
  P.straight(p, valid)

def exact_straight_address() -> C.PositiveDuty(W.pair(), W.straight()):
  carry_positive(W.pair(), P.straight_route(W.pair()), W.straight(), straight_alias(),
    straight_named_template(W.pair(), Spt.WitnessPairValid()))

def address_duty() -> C.AddressWitnessDuty():
  (exact_straight_address(), Addresses.reject_wrong_addresses())
