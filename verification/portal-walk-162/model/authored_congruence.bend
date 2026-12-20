import Base
import ./domain.bend as D
import ./reference.bend as R
import ./authored_word_refinement.bend as K
import ./prior_r3/port.bend as P
import ./prior_r3/reference.bend as A
import ./word_geometry.bend as N

# Internal only. These are the fields of an arbitrary AuthoredMap (the only
# Snapshot constructor), not restrictions on accepted maps. The equalities
# concern the exact same ordered B/C, A/B and A/C site operands.
def lift_authored_admission(+a: D.Floor, +b: D.Floor, +c: D.Floor,
    +jump: D.PortalRecord, +edge: D.SharedEdge,
    unit: {Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n) ==
      N.unit_words(D.site(b), D.site(c)) : Bool},
    far_ab: {Nat.is_gt(A.cell_distance(D.site(a), D.site(b)), 1n) ==
      N.far_words(D.site(a), D.site(b)) : Bool},
    far_ac: {Nat.is_gt(A.cell_distance(D.site(a), D.site(c)), 1n) ==
      N.far_words(D.site(a), D.site(c)) : Bool}) ->
    {R.admitted(D.AuthoredMap{a, b, c, jump, edge}) ==
      K.admitted_fast(D.AuthoredMap{a, b, c, jump, edge}) : Bool}:
  D.AuthoredPortal{_, +from, +to} = jump
  +distinct = R.distinct_tiles(a, b, c)
  +different = Bool.not(R.same_level(a, b))
  +level_match = R.same_level(b, c)
  +edge_ok = R.ordinary_edge(edge)
  +source_ok = P.same_tile(from, D.tile(a))
  +destination_ok = P.same_tile(to, D.tile(b))
  +unit_original = Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n)
  +unit_word = N.unit_words(D.site(b), D.site(c))
  +far_ab_original = Nat.is_gt(A.cell_distance(D.site(a), D.site(b)), 1n)
  +far_ab_word = N.far_words(D.site(a), D.site(b))
  +far_ac_original = Nat.is_gt(A.cell_distance(D.site(a), D.site(c)), 1n)
  +far_ac_word = N.far_words(D.site(a), D.site(c))
  +pair_word = (level_match && unit_word) && edge_ok
  +after_unit = distinct && different && pair_word &&
    far_ab_original && far_ac_original && source_ok && destination_ok
  +after_ab = distinct && different && pair_word &&
    far_ab_word && far_ac_original && source_ok && destination_ok
  through_unit = Equal.cong(Bool, Bool,
    flag => distinct && different && ((level_match && flag) && edge_ok) &&
      far_ab_original && far_ac_original && source_ok && destination_ok,
    unit_original, unit_word, unit)
  through_ab = Equal.cong(Bool, Bool,
    flag => distinct && different && pair_word &&
      flag && far_ac_original && source_ok && destination_ok,
    far_ab_original, far_ab_word, far_ab)
  through_ac = Equal.cong(Bool, Bool,
    flag => distinct && different && pair_word &&
      far_ab_word && flag && source_ok && destination_ok,
    far_ac_original, far_ac_word, far_ac)
  Equal.trans(Bool, R.admitted(D.AuthoredMap{a, b, c, jump, edge}),
    after_unit, K.admitted_fast(D.AuthoredMap{a, b, c, jump, edge}), through_unit,
    Equal.trans(Bool, after_unit, after_ab,
      K.admitted_fast(D.AuthoredMap{a, b, c, jump, edge}), through_ab, through_ac))

# No assumption about admission, levels, edge, correct Portal endpoints, or
# eventual movement. Keep expected_if itself and all typed payloads unchanged.
def lift_authored_expected_route(+a: D.Floor, +b: D.Floor, +c: D.Floor,
    +jump: D.PortalRecord, +edge: D.SharedEdge,
    unit: {Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n) ==
      N.unit_words(D.site(b), D.site(c)) : Bool}) ->
    {R.expected_route(D.AuthoredMap{a, b, c, jump, edge}) ==
      K.expected_route_fast(D.AuthoredMap{a, b, c, jump, edge}) : Maybe<&2, D.Trace>}:
  Equal.cong(Bool, Maybe<&2, D.Trace>,
    flag => R.expected_if((R.same_level(b, c) && flag) && R.ordinary_edge(edge),
      b, c, jump),
    Nat.is_eq(A.cell_distance(D.site(b), D.site(c)), 1n),
    N.unit_words(D.site(b), D.site(c)), unit)
