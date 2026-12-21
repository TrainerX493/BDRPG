import Base
import ./subject.bend as M
import ./approved_contact/contact.bend as C
import ./proof_support_nat.bend as N

# Establish actual same_horizontal for identical open coordinates; never
# reduce a large closed same-value Nat comparison by reflexivity.
def same_horizontal_same_point(+x: Nat, +y: Nat, +z: Nat) ->
    {M.same_horizontal(C.Point{x, y, z}, C.Point{x, y, z}) == True{} : Bool}:
  Equal.trans(Bool,
    M.same_horizontal(C.Point{x, y, z}, C.Point{x, y, z}),
    Bool.and(Nat.is_eq(x, x), Nat.is_eq(z, z)), True{}, {==},
    Equal.trans(Bool,
      Bool.and(Nat.is_eq(x, x), Nat.is_eq(z, z)),
      Bool.and(True{}, Nat.is_eq(z, z)), True{},
      Equal.cong(Bool, Bool, b => Bool.and(b, Nat.is_eq(z, z)),
        Nat.is_eq(x, x), True{}, N.eq_refl(x)),
      N.eq_refl(z)))

def generated_centre_same_horizontal(+id: Nat, +x: Nat, +y: Nat, +z: Nat, +half: Nat) ->
    {M.same_horizontal(M.centre(M.Floor{id, x, y, z}, half),
      M.centre(M.Floor{id, x, y, z}, half)) == True{} : Bool}:
  same_horizontal_same_point(Nat.add(x, half), y, Nat.add(z, half))
