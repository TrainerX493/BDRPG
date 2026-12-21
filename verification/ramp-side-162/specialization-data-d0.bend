import Base
import ../coplanar-162/statements/coplanar_types.bend as T
import ./api.bend as D
import ./input.bend as F

# The exact data constructors on the real open B endpoint, with the
# authored dimensions and request IDs substituted. No result is run.
def ramp_r6_d0_scene_args() ->
  {F.scene() == D.Scene{2000n, 250n, 500n, 250n,
    [F.toe(), F.turn(), F.crest(), F.landing()]} : D.Scene}:
  {==}

def ramp_r6_d0_request_args() ->
  {F.request() == D.Neighbor{F.tile(27n), F.tile(61n)} : D.Request}:
  {==}

# Explicit data descriptors for the same four row calls above.
def ramp_r6_d0_toe_data() ->
  {F.toe() == D.Floor{F.tile(11n), 0n, 0n, 0n, True{}} : D.Floor}:
  {==}

def ramp_r6_d0_turn_data() ->
  {F.turn() == D.Floor{F.tile(27n), 1n, 0n, 6n, True{}} : D.Floor}:
  {==}

def ramp_r6_d0_crest_data() ->
  {F.crest() == D.Floor{F.tile(43n), 2n, 0n, 10n, False{}} : D.Floor}:
  {==}

def ramp_r6_d0_landing_data() ->
  {F.landing() == D.Floor{F.tile(61n), 1n, 1n, 6n, False{}} : D.Floor}:
  {==}

# Same typed field extraction as the preserved A15 accessor, without
# importing the already-checked A proof. No use of the request's ID.
def ramp_r6_d0_row_id(row: D.Floor) -> T.TileId:
  D.Floor{id, _, _, _, _} = row
  id

def ramp_r6_d0_landing_raw_id() ->
  {ramp_r6_d0_row_id(F.landing()) == F.tile(61n) : T.TileId}:
  {==}
