import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/declaration.bend as Q
import ./proof_episode.bend as E

# Exact approved M4 D2 type with its original independent admission.
law mixed_typed_two_map_history:
  for profile: K.Profile
  for initial: K.MapKey
  for inputs: List<&2, K.Request>
  for admitted: {D.admitted(profile, initial, inputs) == True{} : Bool}
  Q.MixedTypedTwoMapHistory(profile, initial, inputs, admitted)

def mixed_typed_two_map_history(profile, initial, inputs, admitted):
  E.prove(profile, initial, inputs, admitted)
