import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Node 1 listed twice cancels out: [1] ++ [1] does not hold 1.

law node_of_append_false:
  for f: @ns: List<&2, Nat> -> @ms: List<&2, Nat> -> @ls: List<&2, L.Link> -> @y: Nat ->
    {L.node_of(L.Graph{List.append(&2, Nat, ns, ms), ls}, y)
      == Bool.or(L.node_of(L.Graph{ns, ls}, y), L.node_of(L.Graph{ms, ls}, y)) : Bool}
  Empty

def node_of_append_false(f):
  C.clash(f([1n], [1n], [], 1n))
