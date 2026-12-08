import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Nodes 1, 2 with links 1 -> 2 and 2 -> 1 count as ill formed although each
# link alone is well formed.

law wellformed_append_false:
  for f: @ns: List<&2, Nat> -> @ls: List<&2, L.Link> -> @ks: List<&2, L.Link> ->
    {L.wellformed(L.Graph{ns, List.append(&2, L.Link, ls, ks)})
      == Bool.and(L.wellformed(L.Graph{ns, ls}), L.wellformed(L.Graph{ns, ks})) : Bool}
  Empty

def wellformed_append_false(f):
  C.clash(f([1n, 2n], [L.Link{1n, 2n}], [L.Link{2n, 1n}]))
