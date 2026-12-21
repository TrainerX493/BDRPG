import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ../coplanar-162/statements/coplanar_exact.bend as A
import ./api.bend as D
import ./input.bend as F

# Read the frozen authored data. Neither the model nor an emitted trace
# is needed to check these fixture admission atoms.
def adm_a_row_id(row: D.Floor) -> T.TileId:
  D.Floor{id, _, _, _, _} = row
  id

def adm_a_row_x(row: D.Floor) -> Nat:
  D.Floor{_, x, _, _, _} = row
  x

def adm_a_row_z(row: D.Floor) -> Nat:
  D.Floor{_, _, z, _, _} = row
  z

def adm_a_row_level(row: D.Floor) -> Nat:
  D.Floor{_, _, _, level, _} = row
  level

def adm_a_request_source(request: D.Request) -> T.TileId:
  D.Neighbor{source, _} = request
  source

def adm_a_request_destination(request: D.Request) -> T.TileId:
  D.Neighbor{_, destination} = request
  destination

def adm_a_cell(scene: D.Scene) -> Nat:
  D.Scene{cell, _, _, _, _} = scene
  cell

def adm_a_unit(scene: D.Scene) -> Nat:
  D.Scene{_, unit, _, _, _} = scene
  unit

def adm_a_body(scene: D.Scene) -> Nat:
  D.Scene{_, _, body, _, _} = scene
  body

# 61 = bits 1,0,1,1,1,1 from the least significant end. The other
# 58 bits are zero. This expectation does not call F.tile or F.small_bits.
def adm_a_expected_landing_61() -> T.TileId:
  T.TileId{WCon{True{},
    WCon{False{},
    WCon{True{},
    WCon{True{},
    WCon{True{},
    WCon{True{}, Word.zero(58n)}}}}}}}

# The leaves appear in the atom order of the frozen rows gate. Proving
# these equations does not prove that M.rows passes their conjunction.
def ramp_r6_admission_a01_source() ->
  {A.tile_equal(adm_a_request_source(F.request()), adm_a_row_id(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a02_destination() ->
  {A.tile_equal(adm_a_request_destination(F.request()), adm_a_row_id(F.landing())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a03_toe_turn_x() ->
  {Nat.is_eq(1n+adm_a_row_x(F.toe()), adm_a_row_x(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a04_turn_crest_x() ->
  {Nat.is_eq(1n+adm_a_row_x(F.turn()), adm_a_row_x(F.crest())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a05_toe_turn_z() ->
  {Nat.is_eq(adm_a_row_z(F.toe()), adm_a_row_z(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a06_crest_turn_z() ->
  {Nat.is_eq(adm_a_row_z(F.crest()), adm_a_row_z(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a07_landing_turn_x() ->
  {Nat.is_eq(adm_a_row_x(F.landing()), adm_a_row_x(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a08_turn_landing_z() ->
  {Nat.is_eq(1n+adm_a_row_z(F.turn()), adm_a_row_z(F.landing())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a09_toe_turn_level() ->
  {Nat.is_lt(adm_a_row_level(F.toe()), adm_a_row_level(F.turn())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a10_turn_crest_level() ->
  {Nat.is_lt(adm_a_row_level(F.turn()), adm_a_row_level(F.crest())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a11_turn_landing_level() ->
  {Nat.is_eq(adm_a_row_level(F.turn()), adm_a_row_level(F.landing())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a12_unit_positive() ->
  {Nat.is_lt(0n, adm_a_unit(F.scene())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a13_body_positive() ->
  {Nat.is_lt(0n, adm_a_body(F.scene())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a14_body_fits() ->
  {Nat.is_lt(adm_a_body(F.scene()), adm_a_cell(F.scene())) == True{} : Bool}:
  {==}

def ramp_r6_admission_a15_actual_landing_row_id() ->
  {adm_a_row_id(F.landing()) == adm_a_expected_landing_61() : T.TileId}:
  {==}
