import Base
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./input.bend as F
import ./admission-a.bend as P
import ./specialization-data-d0.bend as S
import ./atom-transport-t1.bend as T1
import ./ordered-guard-c1.bend as C1

# The three scene-dimension leaves use actual D0 equality and stock A evidence.
def ramp_r6_t2_atom12_unit_positive() ->
  {Nat.is_lt(0n, 250n) == True{} : Bool}:
  %S.ramp_r6_d0_scene_args() : {Nat.is_lt(0n, P.adm_a_unit(_)) == True{} : Bool}
  P.ramp_r6_admission_a12_unit_positive()

def ramp_r6_t2_atom13_body_positive() ->
  {Nat.is_lt(0n, 500n) == True{} : Bool}:
  %S.ramp_r6_d0_scene_args() : {Nat.is_lt(0n, P.adm_a_body(_)) == True{} : Bool}
  P.ramp_r6_admission_a13_body_positive()

def ramp_r6_t2_atom14_body_fits() ->
  {Nat.is_lt(500n, 2000n) == True{} : Bool}:
  %S.ramp_r6_d0_scene_args() : {Nat.is_lt(P.adm_a_body(_), 2000n) == True{} : Bool}
  %S.ramp_r6_d0_scene_args() : {Nat.is_lt(P.adm_a_body(F.scene()), P.adm_a_cell(_)) == True{} : Bool}
  P.ramp_r6_admission_a14_body_fits()

# B's exact left-associated guard after substituting the D0 input arguments.
def ramp_r6_t2_exact_b_guard() ->
  {(A.tile_equal(F.tile(27n), F.tile(27n)) &&
    A.tile_equal(F.tile(61n), F.tile(61n)) &&
    Nat.is_eq(1n+0n, 1n) &&
    Nat.is_eq(1n+1n, 2n) &&
    Nat.is_eq(0n, 0n) &&
    Nat.is_eq(0n, 0n) &&
    Nat.is_eq(1n, 1n) &&
    Nat.is_eq(1n+0n, 1n) &&
    Nat.is_lt(0n, 6n) &&
    Nat.is_lt(6n, 10n) &&
    Nat.is_eq(6n, 6n) &&
    Nat.is_lt(0n, 250n) &&
    Nat.is_lt(0n, 500n) &&
    Nat.is_lt(500n, 2000n)) == True{} : Bool}:
  C1.ramp_r6_c1_ordered_guard14(
    A.tile_equal(F.tile(27n), F.tile(27n)),
    A.tile_equal(F.tile(61n), F.tile(61n)),
    Nat.is_eq(1n+0n, 1n),
    Nat.is_eq(1n+1n, 2n),
    Nat.is_eq(0n, 0n),
    Nat.is_eq(0n, 0n),
    Nat.is_eq(1n, 1n),
    Nat.is_eq(1n+0n, 1n),
    Nat.is_lt(0n, 6n),
    Nat.is_lt(6n, 10n),
    Nat.is_eq(6n, 6n),
    Nat.is_lt(0n, 250n),
    Nat.is_lt(0n, 500n),
    Nat.is_lt(500n, 2000n),
    T1.ramp_r6_t1_atom01_source(),
    T1.ramp_r6_t1_atom02_destination(),
    T1.ramp_r6_t1_atom03_toe_turn_x(),
    T1.ramp_r6_t1_atom04_turn_crest_x(),
    T1.ramp_r6_t1_atom05_toe_turn_z(),
    T1.ramp_r6_t1_atom06_crest_turn_z(),
    T1.ramp_r6_t1_atom07_landing_turn_x(),
    T1.ramp_r6_t1_atom08_turn_landing_z(),
    T1.ramp_r6_t1_atom09_toe_turn_level(),
    T1.ramp_r6_t1_atom10_turn_crest_level(),
    T1.ramp_r6_t1_atom11_turn_landing_level(),
    ramp_r6_t2_atom12_unit_positive(),
    ramp_r6_t2_atom13_body_positive(),
    ramp_r6_t2_atom14_body_fits())
