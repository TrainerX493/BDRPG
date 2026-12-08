import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Node 1 with link 0 -> 1 counts as well formed although 0 is not a node.

law wellformed_one_link_false:
  for f: @ns: List<&2, Nat> -> @a: Nat -> @b: Nat ->
    {L.wellformed(L.Graph{ns, [L.Link{a, b}]})
      == Bool.and(L.node_of(L.Graph{ns, [L.Link{a, b}]}, a), L.node_of(L.Graph{ns, [L.Link{a, b}]}, b)) : Bool}
  Empty

def wellformed_one_link_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f([1n], 0n, 1n)))
