import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Link 0 -> 1 listed twice cancels out.

law link_of_append_false:
  for f: @ns: List<&2, Nat> -> @ls: List<&2, L.Link> -> @ks: List<&2, L.Link> -> @a: Nat -> @b: Nat ->
    {L.link_of(L.Graph{ns, List.append(&2, L.Link, ls, ks)}, a, b)
      == Bool.or(L.link_of(L.Graph{ns, ls}, a, b), L.link_of(L.Graph{ns, ks}, a, b)) : Bool}
  Empty

def link_of_append_false(f):
  C.clash(f([], [L.Link{0n, 1n}], [L.Link{0n, 1n}], 0n, 1n))
