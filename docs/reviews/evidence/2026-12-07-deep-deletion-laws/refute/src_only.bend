import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Node 0 with link 0 -> 1 counts as well formed although 1 is not a node.

law wellformed_one_src_false:
  for f: @a: Nat -> @b: Nat -> {L.wellformed(L.Graph{[a], [L.Link{a, b}]}) == L.same(a, b) : Bool}
  Empty

def wellformed_one_src_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f(0n, 1n)))
