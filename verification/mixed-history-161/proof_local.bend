import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./proof_carrier.bend as P
import ./proof_moves.bend as M
import ./proof_edit_values.bend as E

def local(+profile: K.Profile, history: P.History, +key: K.MapKey, ordinal: Nat,
    op: K.Operation, permitted: {D.typed_arguments(profile, key, op) == True{} : Bool}) ->
    P.Witness(P.payload(profile, key), history, key, ordinal, op):
  match op:
    case K.Height{height}:
      E.height_witness(P.payload(profile, key), history, key, ordinal, height, permitted)
    case K.SetStart{tile}:
      E.assignment_witness(profile, history, key, ordinal, tile, permitted)
    case K.SetFacing{tile, facing}:
      E.facing_witness(profile, history, key, ordinal, tile, facing, permitted)
    case K.Undo{}:
      M.undo_witness(P.payload(profile, key), history, key, ordinal)
    case K.Redo{}:
      M.redo_witness(P.payload(profile, key), history, key, ordinal)
