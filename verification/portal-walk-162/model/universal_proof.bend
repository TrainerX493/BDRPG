import Base
import ./statements.bend as L
import ./proof_apply.bend as A

# The physical premises are written scope restrictions, not established
# by this proof. All state transitions here are in the mathematical model.
def L.ordinary_portal_walk_handoff(m, given):
  ready => stipulated => A.handoff(m, ready)

def L.absent_full_width_portal(m, given, id):
  ready => stipulated => absent => A.missing(m, id, absent)

