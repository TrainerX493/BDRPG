import Base
import ./LAWS.bend as L
import ./clash.bend as C

# Erasing 1 from nodes 1, 2 and link 1 -> 2 keeps the link out of 1.

law link_effect_false:
  for f: @g: L.Graph -> @x: Nat -> @a: Nat -> @b: Nat ->
    {L.link_of(L.erase(g, x), a, b)
      == Bool.and(Bool.not(L.same(a, x)), Bool.and(Bool.not(L.same(b, x)), L.link_of(g, a, b))) : Bool}
  Empty

def link_effect_false(f):
  C.clash(Equal.sym(Bool, True{}, False{}, f(L.Graph{[1n, 2n], [L.Link{1n, 2n}]}, 1n, 1n, 2n)))

law reference_integrity_false:
  for f: @g: L.Graph -> @x: Nat -> @ok: {L.wellformed(g) == True{} : Bool} ->
    {L.wellformed(L.erase(g, x)) == True{} : Bool}
  Empty

def reference_integrity_false(f):
  C.clash(f(L.Graph{[1n, 2n], [L.Link{1n, 2n}]}, 1n, {==}))
