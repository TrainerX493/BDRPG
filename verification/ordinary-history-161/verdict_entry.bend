import Base
import ./approved/sources/component_contract.bend as K
import ./approved/sources/component_type.bend as L
import ./proof_component.bend as Proof

# Kernel entry point. The quantified obligation is exactly the approved Type.
law ordinary_no_inspect_component:
  for initial: K.Seed
  for inputs: List<&2, K.Input>
  for admission: {K.admitted(initial, inputs) == True{} : Bool}
  L.OrdinaryNoInspectComponent(initial, inputs, admission)

def ordinary_no_inspect_component(initial, inputs, admission):
  Proof.prove(initial, inputs, admission)
