import Base
import ./LAWS.bend as L
import ./clash.bend as C

# The graph with link 0 -> 1 counts as holding 1 -> 0.

law link_of_one_false:
  for f: @ns: List<&2, Nat> -> @a: Nat -> @b: Nat -> @c: Nat -> @d: Nat ->
    {L.link_of(L.Graph{ns, [L.Link{a, b}]}, c, d) == Bool.and(L.same(a, c), L.same(b, d)) : Bool}
  Empty

def link_of_one_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f([], 0n, 1n, 1n, 0n)))
