import Base
import ./wall_height_apply_ui_u2.bend as L
import ./conforms.bend as C
import ./witness_proofs.bend as W

# The literal approved v3 type is imported unchanged. No executable entry.
law wall_height_apply_ui_u2:
  L.WallHeightApplyUiU2()

def wall_height_apply_ui_u2():
  (d => admitted => C.prove(d, admitted), (C.round_trip, W.facts()))
