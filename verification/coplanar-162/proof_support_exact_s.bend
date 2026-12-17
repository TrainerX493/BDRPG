import Base
import ./statements/coplanar_support_law.bend as F
import ./proof_support_root_assembly.bend as G
import ./proof_support_absolute_centres.bend as A
import ./proof_support_exact_edge_touch.bend as E
import ./proof_support_overhang_observations.bend as O
import ./proof_support_overhang_decision.bend as D
import ./proof_support_late_case_symbolic.bend as L

def exact_named_support_witnesses() -> F.SupportWitnesses():
  (A.exact_absolute_centres(), (E.exact_closed_edge_case(),
    ((D.exact_overhang_rejection(), O.exact_overhang_evidence()), L.exact_late_hover_case())))

def exact_support162s() -> F.Support162S():
  G.exact_support_when_witnesses_are_proved(exact_named_support_witnesses())
