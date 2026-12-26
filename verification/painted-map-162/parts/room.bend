import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./logic.bend as B
import ./at.bend as Q
import ./fan.bend as Z
import ./tile.bend as T
import ./under.bend as U
import ./way.bend as V
import ./corner.bend as K
import ./top.bend as C
import ./jump.bend as J
import ./ledge.bend as E
import ./group.bend as I
import ./rise.bend as R

# At every place on a way the model finds the height just before and just after it, and none of
# the tiles that the body is over is higher than the lower one of the two.

# ---------------- A tile that the body reaches has a highest floor ----------------

def IsSome(y: Maybe<&2, Nat>) -> Data:
  match y:
    case Some{_}:
      Unit
    case None{}:
      Empty

# Some place `u` of this tile is under the body.
def Reached(+second: Bool, +half: Nat, +body: Nat, +g: Nat) -> Data:
  F.Some(Nat, u => F.Both(F.Le(u, Nat.add(half, half)), F.Both(F.Le(Nat.sub(Nat.add(half, g), body), Nat.add(U.start(second, half), u)),
    F.Le(Nat.add(U.start(second, half), u), Nat.add(Nat.sub(Nat.add(half, g), body), Nat.add(body, body))))))

def reached.first(+half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(g, Nat.add(half, body)), c: F.One(F.Le(g, half), F.No(Nat.is_le(g, half)))) -> Reached(False{}, half, body, g):
  match c:
    case Inl{+gh}:
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      (Nat.add(half, g), (A.le([half, g], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.A{G.V{0n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n}, (gh, Unit{}), {==}),
        (A.le([half, g, back, body], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.L{0n}, G.A{G.V{0n}, G.V{1n}}}, 0n, G.V{3n},
        (A.up(Nat.add(body, back), Nat.add(half, g), gap), Unit{}), {==}), A.le([back, body, half, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.A{G.V{1n}, G.V{0n}}}],
        G.A{G.L{0n}, G.A{G.V{2n}, G.V{3n}}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n}, (A.down(Nat.add(body, back), Nat.add(half, g), gap), Unit{}), {==}))))
    case Inr{+no}:
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      +hg = Z.later(g, half, no)
      (Nat.add(half, half), (A.refl(Nat.add(half, half)), (A.le([half, back, body, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{3n}}},
        A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{0n}, G.V{2n}}}], G.V{1n}, G.A{G.L{0n}, G.A{G.V{0n}, G.V{0n}}}, 0n, G.L{0n},
        (A.up(Nat.add(body, back), Nat.add(half, g), gap), (on, Unit{})), {==}), A.le([back, body, half, g],
        [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.A{G.V{1n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{2n}, G.V{3n}}], G.A{G.L{0n}, G.A{G.V{2n}, G.V{2n}}},
        G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n}, (A.down(Nat.add(body, back), Nat.add(half, g), gap), (hg, Unit{})), {==}))))

def reached.second(+half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +end: F.Le(g, Nat.add(half, half)), +on: F.Le(half, Nat.add(g, body)), c: F.One(F.Le(g, half), F.No(Nat.is_le(g, half)))) -> Reached(True{}, half, body, g):
  match c:
    case Inl{+gh}:
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      (0n, (A.le([half], Nil{}, G.L{0n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.M{G.L{2n}, G.V{0n}}, Unit{}, {==}),
        (A.le([half, back, body, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{3n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.V{1n},
        G.A{G.A{G.V{0n}, G.V{0n}}, G.L{0n}}, 0n, G.V{2n}, (A.up(Nat.add(body, back), Nat.add(half, g), gap), (gh, Unit{})), {==}),
        A.le([back, body, half, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.A{G.V{1n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{3n}, G.V{1n}}}],
        G.A{G.A{G.V{2n}, G.V{2n}}, G.L{0n}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (A.down(Nat.add(body, back), Nat.add(half, g), gap), (on, Unit{})),
        {==}))))
    case Inr{+no}:
      +back = Nat.sub(Nat.add(half, g), body)
      +gap = Q.gap(body, Nat.add(half, g), A.le([half, g, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n,
        G.A{G.L{1n}, G.V{1n}}, (fits, Unit{}), {==}))
      +hg = Z.later(g, half, no)
      +u = Nat.sub(g, half)
      +gap2 = Q.gap(half, g, hg)
      (u, (A.le([half, u, g], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n,
        G.V{0n}, (A.up(Nat.add(half, u), g, gap2), (end, Unit{})), {==}), (A.le([half, u, back, body, g],
        [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{0n}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.A{G.V{0n}, G.V{0n}}, G.V{1n}},
        0n, G.V{3n}, (A.up(Nat.add(body, back), Nat.add(half, g), gap), (A.down(Nat.add(half, u), g, gap2), Unit{})), {==}),
        A.le([back, body, half, u, g], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{4n}}, G.A{G.V{1n}, G.V{0n}}}, A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.V{4n}}],
          G.A{G.A{G.V{2n}, G.V{2n}}, G.V{3n}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.V{1n},
          (A.down(Nat.add(body, back), Nat.add(half, g), gap), (A.up(Nat.add(half, u), g, gap2), Unit{})), {==}))))

def has_top.on(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, y: Maybe<&2, Nat>, reached: Reached(second, half, body, g),
    tops: V.Tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), y)) -> IsSome(y):
  match y:
    case Some{_}:
      Unit{}
    case None{}:
      (+u, (+on, (+from, +to))) = reached
      +back = Nat.sub(Nat.add(half, g), body)
      +w = Nat.add(U.start(second, half), u)
      tops(u, half, (F.true(Nat.is_le(u, Nat.add(half, half)), on), (F.true(Nat.is_le(back, w), from), F.true(Nat.is_le(w, Nat.add(back, Nat.add(body, body))), to))), (O.le_add(half, body), O.le_add(half, body)))

def top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Maybe<&2, Nat>:
  V.top_height(plan, x_axis, second, a, b, half, body, Nat.add(half, g))

def has_top(+plan: P.Plan, +x_axis: Bool, +second: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), reached: Reached(second, half, body, g)) ->
    IsSome(top(plan, x_axis, second, a, b, half, body, g)):
  has_top.on(plan, x_axis, second, a, b, half, body, g, top(plan, x_axis, second, a, b, half, body, g), reached,
    V.tops(plan, x_axis, second, a, b, half, body, Nat.add(half, g), V.narrow(half, body, F.true(Nat.is_le(1n+body, half), fits))))

# ---------------- The lower of the two heights ----------------

# This tile isn't higher than `low`, if it counts.
def Below(y: Maybe<&2, Nat>, +low: Nat) -> Data:
  match y:
    case Some{y}:
      F.Le(y, low)
    case None{}:
      Unit

# There are two heights, and no tile that counts for both is higher than the lower one.
def Covered(lift: Maybe<&2, P.Lift>, +one: Bool, +two: Bool, +y0: Maybe<&2, Nat>, +y1: Maybe<&2, Nat>) -> Data:
  match lift:
    case Some{P.Lift{+low, _}}:
      F.Both(I.If(one, Below(y0, low)), I.If(two, Below(y1, low)))
    case None{}:
      Empty

def both(+p: Nat, +a: Nat, +b: Nat, +pa: F.Le(p, a), +pb: F.Le(p, b)) -> F.Le(p, Nat.min(a, b)):
  K.low_both(p, a, b, pa, pb)

def covered(a: Bool, a2: Bool, b: Bool, b2: Bool, y0: Maybe<&2, Nat>, y1: Maybe<&2, Nat>, has0: I.If(a, IsSome(y0)), has1: I.If(b2, IsSome(y1)),
    some: F.Yes(a || b), some2: F.Yes(a2 || b2), a2a: I.If(a2, F.Yes(a)), bb2: I.If(b, F.Yes(b2))) -> Covered(M.heights(J.early(a, b, y0, y1), J.early(a2, b2, y0, y1)), a2, b, y0, y1):
  match a a2 b b2 y0 y1:
    case True{} True{} True{} True{} None{} y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, None{}, y1), J.early(True{}, True{}, None{}, y1)), True{}, True{}, None{}, y1), has0)
    case True{} True{} True{} True{} Some{p} None{}:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, Some{p}, None{}), J.early(True{}, True{}, Some{p}, None{})), True{}, True{}, Some{p}, None{}), has1)
    case True{} True{} True{} True{} Some{+p} Some{+q}:
      (both(p, Nat.max(p, q), Nat.max(p, q), C.left_max(p, q), C.left_max(p, q)), both(q, Nat.max(p, q), Nat.max(p, q), C.right_max(p, q), C.right_max(p, q)))
    case True{} True{} True{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, y0, y1), J.early(True{}, False{}, y0, y1)), True{}, True{}, y0, y1), bb2)
    case True{} True{} False{} True{} None{} y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, None{}, y1), J.early(True{}, True{}, None{}, y1)), True{}, False{}, None{}, y1), has0)
    case True{} True{} False{} True{} Some{p} None{}:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, Some{p}, None{}), J.early(True{}, True{}, Some{p}, None{})), True{}, False{}, Some{p}, None{}), has1)
    case True{} True{} False{} True{} Some{+p} Some{+q}:
      (both(p, p, Nat.max(p, q), A.refl(p), C.left_max(p, q)), Unit{})
    case True{} True{} False{} False{} None{} y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, None{}, y1), J.early(True{}, False{}, None{}, y1)), True{}, False{}, None{}, y1), has0)
    case True{} True{} False{} False{} Some{+p} Some{+q}:
      (both(p, p, p, A.refl(p), A.refl(p)), Unit{})
    case True{} True{} False{} False{} Some{+p} None{}:
      (both(p, p, p, A.refl(p), A.refl(p)), Unit{})
    case True{} False{} True{} True{} None{} y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, None{}, y1), J.early(False{}, True{}, None{}, y1)), False{}, True{}, None{}, y1), has0)
    case True{} False{} True{} True{} Some{p} None{}:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, Some{p}, None{}), J.early(False{}, True{}, Some{p}, None{})), False{}, True{}, Some{p}, None{}), has1)
    case True{} False{} True{} True{} Some{+p} Some{+q}:
      (Unit{}, both(q, Nat.max(p, q), q, C.right_max(p, q), A.refl(q)))
    case True{} False{} True{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, True{}, y0, y1), J.early(False{}, False{}, y0, y1)), False{}, True{}, y0, y1), bb2)
    case True{} False{} False{} True{} None{} y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, None{}, y1), J.early(False{}, True{}, None{}, y1)), False{}, False{}, None{}, y1), has0)
    case True{} False{} False{} True{} Some{p} None{}:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, Some{p}, None{}), J.early(False{}, True{}, Some{p}, None{})), False{}, False{}, Some{p}, None{}), has1)
    case True{} False{} False{} True{} Some{+p} Some{+q}:
      (Unit{}, Unit{})
    case True{} False{} False{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(True{}, False{}, y0, y1), J.early(False{}, False{}, y0, y1)), False{}, False{}, y0, y1), some2)
    case False{} True{} True{} True{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, True{}, y0, y1), J.early(True{}, True{}, y0, y1)), True{}, True{}, y0, y1), a2a)
    case False{} True{} True{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, True{}, y0, y1), J.early(True{}, False{}, y0, y1)), True{}, True{}, y0, y1), a2a)
    case False{} True{} False{} True{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, False{}, y0, y1), J.early(True{}, True{}, y0, y1)), True{}, False{}, y0, y1), a2a)
    case False{} True{} False{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, False{}, y0, y1), J.early(True{}, False{}, y0, y1)), True{}, False{}, y0, y1), a2a)
    case False{} False{} True{} True{} Some{p} None{}:
      Empty.absurd(Covered(M.heights(J.early(False{}, True{}, Some{p}, None{}), J.early(False{}, True{}, Some{p}, None{})), False{}, True{}, Some{p}, None{}), has1)
    case False{} False{} True{} True{} None{} None{}:
      Empty.absurd(Covered(M.heights(J.early(False{}, True{}, None{}, None{}), J.early(False{}, True{}, None{}, None{})), False{}, True{}, None{}, None{}), has1)
    case False{} False{} True{} True{} Some{+p} Some{+q}:
      (Unit{}, both(q, q, q, A.refl(q), A.refl(q)))
    case False{} False{} True{} True{} None{} Some{+q}:
      (Unit{}, both(q, q, q, A.refl(q), A.refl(q)))
    case False{} False{} True{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, True{}, y0, y1), J.early(False{}, False{}, y0, y1)), False{}, True{}, y0, y1), bb2)
    case False{} False{} False{} True{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, False{}, y0, y1), J.early(False{}, True{}, y0, y1)), False{}, False{}, y0, y1), some)
    case False{} False{} False{} False{} y0 y1:
      Empty.absurd(Covered(M.heights(J.early(False{}, False{}, y0, y1), J.early(False{}, False{}, y0, y1)), False{}, False{}, y0, y1), some)

def or_yes(a: Bool, -b: Bool, yes: F.One(F.Yes(a), F.Yes(b))) -> F.Yes(a || b):
  match a yes:
    case True{} _:
      Unit{}
    case False{} Inl{no}:
      Empty.absurd(F.Yes(b), no)
    case False{} Inr{yes}:
      yes

def some_tile(+half: Nat, +body: Nat, +g: Nat) -> F.Yes(Nat.is_le(g, Nat.add(half, body)) || Nat.is_lt(half, Nat.add(g, body))):
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  or_yes(Nat.is_le(g, far), Nat.is_lt(half, front), F.cases(F.One(F.Le(g, far), F.Yes(Nat.is_lt(half, front))), g, far, +yes => Inl{yes},
    +no => Inr{J.to_lt(half, front, A.le([g, body, half], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{2n}, G.V{1n}}}, G.V{0n}}], G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}},
      0n, G.M{G.L{2n}, G.V{1n}}, (F.yes(Nat.is_le(1n+far, g), N.above(g, far, F.false(Nat.is_le(g, far), no))), Unit{}), {==}))}))

def some_tile2(+half: Nat, +body: Nat, +g: Nat) -> F.Yes(Nat.is_lt(g, Nat.add(half, body)) || Nat.is_le(half, Nat.add(g, body))):
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  or_yes(Nat.is_lt(g, far), Nat.is_le(half, front), F.cases(F.One(F.Yes(Nat.is_lt(g, far)), F.Le(half, front)), half, front, +yes => Inr{yes},
    +no => Inl{J.to_lt(g, far, A.le([half, body, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{2n}, G.V{1n}}}, G.V{0n}}], G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n,
      G.M{G.L{2n}, G.V{1n}}, (F.yes(Nat.is_le(1n+front, half), N.above(half, front, F.false(Nat.is_le(half, front), no))), Unit{}), {==}))}))

def less_le(+a: Nat, +b: Nat, +less: F.Yes(Nat.is_lt(a, b))) -> F.Le(a, b):
  +strict = J.lt(a, b, less)
  A.le([b, a], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{1n}, (strict, Unit{}), {==})

def first_top(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half)) -> I.If(Nat.is_le(g, Nat.add(half, body)), IsSome(top(plan, x_axis, False{}, a, b, half, body, g))):
  I.if_yes(Nat.is_le(g, Nat.add(half, body)), IsSome(top(plan, x_axis, False{}, a, b, half, body, g)),
    +yes => has_top(plan, x_axis, False{}, a, b, half, body, g, fits, reached.first(half, body, g, fits, yes, F.order(g, half))))

def second_top(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(g, Nat.add(half, half))) -> I.If(Nat.is_le(half, Nat.add(g, body)), IsSome(top(plan, x_axis, True{}, a, b, half, body, g))):
  I.if_yes(Nat.is_le(half, Nat.add(g, body)), IsSome(top(plan, x_axis, True{}, a, b, half, body, g)),
    +yes => has_top(plan, x_axis, True{}, a, b, half, body, g, fits, reached.second(half, body, g, fits, on, yes, F.order(g, half))))

def Covers(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, lift: Maybe<&2, P.Lift>) -> Data:
  Covered(lift, Nat.is_lt(g, Nat.add(half, body)), Nat.is_lt(half, Nat.add(g, body)), top(plan, x_axis, False{}, a, b, half, body, g), top(plan, x_axis, True{}, a, b, half, body, g))

def covers(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(g, Nat.add(half, half))) ->
    Covers(plan, x_axis, a, b, half, body, g, M.heights_at(V.floors(plan, x_axis, False{}, a, b, half, body), V.floors(plan, x_axis, True{}, a, b, half, body), half, body, g)):
  +one = V.floors(plan, x_axis, False{}, a, b, half, body)
  +two = V.floors(plan, x_axis, True{}, a, b, half, body)
  +y0 = top(plan, x_axis, False{}, a, b, half, body, g)
  +y1 = top(plan, x_axis, True{}, a, b, half, body, g)
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  %Equal.sym(Maybe<&2, P.Lift>, M.heights_at(one, two, half, body, g), M.heights(J.before(half, body, g, y0, y1), J.after(half, body, g, y0, y1)), R.heights_are(one, two, half, body, g)) :
    Covers(plan, x_axis, a, b, half, body, g, _)
  covered(Nat.is_le(g, far), Nat.is_lt(g, far), Nat.is_lt(half, front), Nat.is_le(half, front), y0, y1,
    first_top(plan, x_axis, a, b, half, body, g, fits), second_top(plan, x_axis, a, b, half, body, g, fits, on), some_tile(half, body, g), some_tile2(half, body, g),
    I.if_yes(Nat.is_lt(g, far), F.Le(g, far), +yes => less_le(g, far, yes)), I.if_yes(Nat.is_lt(half, front), F.Le(half, front), +yes => less_le(half, front, yes)))
