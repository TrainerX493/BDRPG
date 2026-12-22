import Base
import ../connections.bend as C

# Authored floor levels are exact saved ticks in this new native-ordinary
# profile, not the historical connection adapter's whole-level input.
# No explicit transition, legacy flight, support or clearance in this graph model.
def ordinary_default_reach() -> Nat:
  70n

def ordinary_checked(p: C.Plan, ok: Bool) -> Maybe<&2, List<&2, C.Connection>>:
  match ok:
    case False{}:
      None{}
    case True{}:
      Some{C.connections(p)}

def ordinary_at(reach: Nat, fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>) -> Maybe<&2, List<&2, C.Connection>>:
  +p : C.Plan = C.Plan{reach, fs, bs, Nil{}}
  ordinary_checked(p, C.valid(p))

def ordinary_default(fs: List<&2, C.Floor>, bs: List<&2, C.Boundary>) -> Maybe<&2, List<&2, C.Connection>>:
  ordinary_at(ordinary_default_reach(), fs, bs)
