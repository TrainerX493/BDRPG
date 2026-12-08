import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Node 1 listed twice cancels out: [1] ++ [1] does not hold 1.

law has_node_append_false:
  for f: @ns: List<&2, Nat> -> @ms: List<&2, Nat> -> @y: Nat ->
    {L.has_node(List.append(&2, Nat, ns, ms), y) == Bool.or(L.has_node(ns, y), L.has_node(ms, y)) : Bool}
  Empty

def has_node_append_false(f):
  C.clash(f([1n], [1n], 1n))
