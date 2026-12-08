import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Link 0 -> 1 listed twice cancels out.

law has_link_append_false:
  for f: @ls: List<&2, L.Link> -> @ks: List<&2, L.Link> -> @a: Nat -> @b: Nat ->
    {L.has_link(List.append(&2, L.Link, ls, ks), a, b) == Bool.or(L.has_link(ls, a, b), L.has_link(ks, a, b)) : Bool}
  Empty

def has_link_append_false(f):
  C.clash(f([L.Link{0n, 1n}], [L.Link{0n, 1n}], 0n, 1n))
