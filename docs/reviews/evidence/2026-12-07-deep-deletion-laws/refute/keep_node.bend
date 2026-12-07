import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Erasing 1 from node 1 keeps node 1.

law node_effect_false:
  for f: @g: L.Graph -> @x: Nat -> @y: Nat ->
    {L.node_of(L.erase(g, x), y) == Bool.and(Bool.not(L.same(y, x)), L.node_of(g, y)) : Bool}
  Empty

def node_effect_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f(L.Graph{[1n], []}, 1n, 1n)))
