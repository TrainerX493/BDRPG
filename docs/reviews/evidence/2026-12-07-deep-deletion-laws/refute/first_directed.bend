import Base
import ./LAWS.bend as L
import ./clash.bend as C

# [2 -> 2] ++ [1 -> 0] holds 0 -> 1.

law link_of_append_false:
  for f: @ns: List<&2, Nat> -> @ls: List<&2, L.Link> -> @ks: List<&2, L.Link> -> @a: Nat -> @b: Nat ->
    {L.link_of(L.Graph{ns, List.append(&2, L.Link, ls, ks)}, a, b)
      == Bool.or(L.link_of(L.Graph{ns, ls}, a, b), L.link_of(L.Graph{ns, ks}, a, b)) : Bool}
  Empty

def link_of_append_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f([], [L.Link{2n, 2n}], [L.Link{1n, 0n}], 0n, 1n)))
