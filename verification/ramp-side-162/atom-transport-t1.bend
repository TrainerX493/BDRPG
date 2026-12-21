import Base
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./input.bend as F
import ./admission-a.bend as P
import ./specialization-data-d0.bend as S

# Each goal is one atom of B's guard at the authored tuple, in B order.
# Its only proof is the corresponding A leaf transported as written,
# using each D0 premise once under the actual checked A accessor.
# The motive hole marks the RHS of the indicated data equality.

def ramp_r6_t1_atom01_source() ->
  {A.tile_equal(F.tile(27n), F.tile(27n)) == True{} : Bool}:
  %S.ramp_r6_d0_request_args() : {A.tile_equal(P.adm_a_request_source(_), F.tile(27n)) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {A.tile_equal(P.adm_a_request_source(F.request()), P.adm_a_row_id(_)) == True{} : Bool}
  P.ramp_r6_admission_a01_source()

def ramp_r6_t1_atom02_destination() ->
  {A.tile_equal(F.tile(61n), F.tile(61n)) == True{} : Bool}:
  %S.ramp_r6_d0_request_args() : {A.tile_equal(P.adm_a_request_destination(_), F.tile(61n)) == True{} : Bool}
  %S.ramp_r6_d0_landing_data() : {A.tile_equal(P.adm_a_request_destination(F.request()), P.adm_a_row_id(_)) == True{} : Bool}
  P.ramp_r6_admission_a02_destination()

def ramp_r6_t1_atom03_toe_turn_x() ->
  {Nat.is_eq(1n+0n, 1n) == True{} : Bool}:
  %S.ramp_r6_d0_toe_data() : {Nat.is_eq(1n+P.adm_a_row_x(_), 1n) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(1n+P.adm_a_row_x(F.toe()), P.adm_a_row_x(_)) == True{} : Bool}
  P.ramp_r6_admission_a03_toe_turn_x()

def ramp_r6_t1_atom04_turn_crest_x() ->
  {Nat.is_eq(1n+1n, 2n) == True{} : Bool}:
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(1n+P.adm_a_row_x(_), 2n) == True{} : Bool}
  %S.ramp_r6_d0_crest_data() : {Nat.is_eq(1n+P.adm_a_row_x(F.turn()), P.adm_a_row_x(_)) == True{} : Bool}
  P.ramp_r6_admission_a04_turn_crest_x()

def ramp_r6_t1_atom05_toe_turn_z() ->
  {Nat.is_eq(0n, 0n) == True{} : Bool}:
  %S.ramp_r6_d0_toe_data() : {Nat.is_eq(P.adm_a_row_z(_), 0n) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(P.adm_a_row_z(F.toe()), P.adm_a_row_z(_)) == True{} : Bool}
  P.ramp_r6_admission_a05_toe_turn_z()

def ramp_r6_t1_atom06_crest_turn_z() ->
  {Nat.is_eq(0n, 0n) == True{} : Bool}:
  %S.ramp_r6_d0_crest_data() : {Nat.is_eq(P.adm_a_row_z(_), 0n) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(P.adm_a_row_z(F.crest()), P.adm_a_row_z(_)) == True{} : Bool}
  P.ramp_r6_admission_a06_crest_turn_z()

def ramp_r6_t1_atom07_landing_turn_x() ->
  {Nat.is_eq(1n, 1n) == True{} : Bool}:
  %S.ramp_r6_d0_landing_data() : {Nat.is_eq(P.adm_a_row_x(_), 1n) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(P.adm_a_row_x(F.landing()), P.adm_a_row_x(_)) == True{} : Bool}
  P.ramp_r6_admission_a07_landing_turn_x()

def ramp_r6_t1_atom08_turn_landing_z() ->
  {Nat.is_eq(1n+0n, 1n) == True{} : Bool}:
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(1n+P.adm_a_row_z(_), 1n) == True{} : Bool}
  %S.ramp_r6_d0_landing_data() : {Nat.is_eq(1n+P.adm_a_row_z(F.turn()), P.adm_a_row_z(_)) == True{} : Bool}
  P.ramp_r6_admission_a08_turn_landing_z()

def ramp_r6_t1_atom09_toe_turn_level() ->
  {Nat.is_lt(0n, 6n) == True{} : Bool}:
  %S.ramp_r6_d0_toe_data() : {Nat.is_lt(P.adm_a_row_level(_), 6n) == True{} : Bool}
  %S.ramp_r6_d0_turn_data() : {Nat.is_lt(P.adm_a_row_level(F.toe()), P.adm_a_row_level(_)) == True{} : Bool}
  P.ramp_r6_admission_a09_toe_turn_level()

def ramp_r6_t1_atom10_turn_crest_level() ->
  {Nat.is_lt(6n, 10n) == True{} : Bool}:
  %S.ramp_r6_d0_turn_data() : {Nat.is_lt(P.adm_a_row_level(_), 10n) == True{} : Bool}
  %S.ramp_r6_d0_crest_data() : {Nat.is_lt(P.adm_a_row_level(F.turn()), P.adm_a_row_level(_)) == True{} : Bool}
  P.ramp_r6_admission_a10_turn_crest_level()

def ramp_r6_t1_atom11_turn_landing_level() ->
  {Nat.is_eq(6n, 6n) == True{} : Bool}:
  %S.ramp_r6_d0_turn_data() : {Nat.is_eq(P.adm_a_row_level(_), 6n) == True{} : Bool}
  %S.ramp_r6_d0_landing_data() : {Nat.is_eq(P.adm_a_row_level(F.turn()), P.adm_a_row_level(_)) == True{} : Bool}
  P.ramp_r6_admission_a11_turn_landing_level()
