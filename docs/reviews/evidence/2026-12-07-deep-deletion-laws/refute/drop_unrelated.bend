import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Erasing 1 from nodes 0, 1 and link 0 -> 0 drops the unrelated self-link.

law link_effect_false:
  for f: @g: L.Graph -> @x: Nat -> @a: Nat -> @b: Nat ->
    {L.link_of(L.erase(g, x), a, b)
      == Bool.and(Bool.not(L.same(a, x)), Bool.and(Bool.not(L.same(b, x)), L.link_of(g, a, b))) : Bool}
  Empty

def link_effect_false(f):
  C.clash(f(L.Graph{[0n, 1n], [L.Link{0n, 0n}]}, 1n, 0n, 0n))
