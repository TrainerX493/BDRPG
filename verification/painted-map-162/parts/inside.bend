import Base
import ../map.bend as P
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G

# A place inside the body's square, not only at its edge, is also under the body.

# Less than `body` steps apart.
def Strict(+a: Nat, +b: Nat, +body: Nat) -> Data:
  F.Both(F.Le(1n+a, Nat.add(b, body)), F.Le(1n+b, Nat.add(a, body)))

def near(+a: Nat, +b: Nat, +body: Nat, within: Strict(a, b, body)) -> L.Near(a, b, body):
  (+one, +other) = within
  (F.true(Nat.is_le(a, Nat.add(b, body)), A.le([b, body, a], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n},
    (one, Unit{}), {==})), F.true(Nat.is_le(b, Nat.add(a, body)), A.le([a, body, b], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n},
    G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (other, Unit{}), {==})))

# The place `p`, `q` of the tile at column `x` and row `z` is painted and inside the body.
def In(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat) -> Data:
  +w = Nat.add(half, half)
  F.Both(F.Yes(P.painted(plan, P.Spot{x, z})), F.Both(F.Le(p, w), F.Both(F.Le(q, w), F.Both(Strict(Nat.add(Nat.mul(x, w), p), cx, body), Strict(Nat.add(Nat.mul(z, w), q), cz, body)))))

def under(+plan: P.Plan, +half: Nat, +body: Nat, +cx: Nat, +cz: Nat, +x: Nat, +z: Nat, +p: Nat, +q: Nat, in: In(plan, half, body, cx, cz, x, z, p, q)) ->
    L.Under(plan, half, body, P.Spot{cx, cz}, P.Spot{x, z}, p, q):
  (+painted, (+px, (+qz, (+one, +other)))) = in
  +w = Nat.add(half, half)
  (F.true(P.painted(plan, P.Spot{x, z}), painted), ((F.true(Nat.is_le(p, w), px), F.true(Nat.is_le(q, w), qz)), (near(Nat.add(Nat.mul(x, w), p), cx, body, one), near(Nat.add(Nat.mul(z, w), q), cz, body, other))))
