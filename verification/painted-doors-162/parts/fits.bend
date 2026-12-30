import Base
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/under.bend as U
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/at.bend as Q
import ../../painted-map-162/parts/top.bend as T
import ../../painted-map-162/parts/corner.bend as X
import ../../painted-map-162/parts/near.bend as N
import ../../painted-map-162/parts/rise.bend as R
import ../map.bend as W
import ../statements.bend as Z
import ./bits.bend as B
import ./lines.bend as E
import ./moves.bend as S
import ./frame.bend as J
import ./level.bend as H
import ./chain.bend as C
import ./feet.bend as V
import ./onway.bend as Y

# One door on the way: the body gets past its frame exactly when the player fits through it.

# ---------------- Places on the way, counted from either end ----------------

def past.in(forward: Bool, +half: Nat, +r: Nat, +gone: Nat, +on: F.Le(gone, Nat.add(half, half)), +up: F.Le(gone, Nat.add(half, r)), +down: F.Le(half, Nat.add(gone, r))) ->
    F.Both(F.Le(half, Nat.add(Bool.pick(Nat, forward, gone, Nat.sub(Nat.add(half, half), gone)), r)), F.Le(Bool.pick(Nat, forward, gone, Nat.sub(Nat.add(half, half), gone)), Nat.add(half, r))):
  match forward:
    case True{}:
      (down, up)
    case False{}:
      +w = Nat.sub(Nat.add(half, half), gone)
      +gap = Q.gap(gone, Nat.add(half, half), on)
      (A.le([w, r, half, gone], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{2n}}, G.A{G.V{3n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.V{1n}}}], G.V{2n},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.down(Nat.add(gone, w), Nat.add(half, half), gap), (up, Unit{})), {==}),
        A.le([half, r, w, gone], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.A{G.V{0n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{0n}, G.A{G.V{3n}, G.V{1n}}}], G.V{2n},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.up(Nat.add(gone, w), Nat.add(half, half), gap), (down, Unit{})), {==}))

def past.back(forward: Bool, +half: Nat, +h: Nat, +on: F.Le(h, Nat.add(half, half))) ->
    {Bool.pick(Nat, forward, Bool.pick(Nat, forward, h, Nat.sub(Nat.add(half, half), h)), Nat.sub(Nat.add(half, half), Bool.pick(Nat, forward, h, Nat.sub(Nat.add(half, half), h)))) == h : Nat}:
  match forward:
    case True{}:
      {==}
    case False{}:
      +w = Nat.sub(Nat.add(half, half), h)
      +v = Nat.sub(Nat.add(half, half), w)
      +gap = Q.gap(h, Nat.add(half, half), on)
      +gap2 = Q.gap(w, Nat.add(half, half), A.le([half, w, h], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n,
        G.V{2n}, (A.up(Nat.add(h, w), Nat.add(half, half), gap), Unit{}), {==}))
      A.equal(v, h, A.same([h, v, w, half], [A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.V{2n}}, G.A{G.V{3n}, G.V{3n}}},
        A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{3n}, G.V{3n}}}], G.V{1n}, G.V{0n}, 0n, (gap, (gap2, Unit{})), {==}))

def on_way(ahead: P.Side, +half: Nat, +gone: Nat, +on: F.Le(gone, Nat.add(half, half))) -> F.Le(K.past(ahead, half, gone), Nat.add(half, half)):
  F.yes(Nat.is_le(K.past(ahead, half, gone), Nat.add(half, half)), K.past_on(ahead, half, gone, F.true(Nat.is_le(gone, Nat.add(half, half)), on)))

def near_two(+gone: Nat, +half: Nat, +r: Nat, near: L.Near(gone, half, r)) -> F.Both(F.Le(gone, Nat.add(half, r)), F.Le(half, Nat.add(gone, r))):
  (up, down) = near
  (F.yes(Nat.is_le(gone, Nat.add(half, r)), up), F.yes(Nat.is_le(half, Nat.add(gone, r)), down))

def from_near(+gone: Nat, +half: Nat, +r: Nat, +up: F.Le(gone, Nat.add(half, r)), +down: F.Le(half, Nat.add(gone, r))) -> L.Near(gone, half, r):
  (F.true(Nat.is_le(gone, Nat.add(half, r)), up), F.true(Nat.is_le(half, Nat.add(gone, r)), down))

# ---------------- From the sweep to the statement ----------------

def Facts(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Data:
  F.Both(F.Yes(P.inside(s, ahead)), R.PaintsOf(plan, s, ahead))

# The feet at any place in the frame are between the heights just before and after it.
def feet_at(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +gone: Nat, +y: Nat, +fits: F.Le(1n+body, half), +on: F.Le(gone, Nat.add(half, half)), facts: Facts(plan, s, ahead),
    feet: Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)) -> V.Between(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, K.past(ahead, half, gone), y):
  (+inside, +paints) = facts
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +g = K.past(ahead, half, gone)
  V.feet_between(plan, x, a, b, half, body, g, y, on_way(ahead, half, gone, on), fits, paints,
    %Equal.sym(P.Spot, U.center(x, a, b, half, Nat.add(half, g)), L.center(s, half, P.Walking{ahead, gone}), K.center_is(s, ahead, half, gone, F.true(P.inside(s, ahead), inside), F.true(Nat.is_le(gone, Nat.add(half, half)), on))) :
      Z.Feet(plan, half, body, _, y)
    feet)

# A place on the way with the feet at `y`, in the frame.
def At(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +r: Nat, +y: Nat) -> Data:
  F.Some(Nat, h => F.Both(F.Le(h, Nat.add(half, half)), F.Both(F.Both(F.Le(half, Nat.add(h, r)), F.Le(h, Nat.add(half, r))), V.Between(plan, x_axis, a, b, half, body, h, y))))

def use_at.on(-good: Nat -> Type, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +body: Nat, +gone: Nat, +half: Nat, +r: Nat, +y: Nat, near: F.Both(F.Le(half, Nat.add(gone, r)), F.Le(gone, Nat.add(half, r))),
    all: @gone: Nat -> L.Near(gone, half, r) -> @y: Nat -> Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y) -> good(y),
    feet: Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)) -> good(y):
  (down, up) = near
  all(gone, from_near(gone, half, r, up, down), y, feet)

# So whatever the statement says of all heights in the frame, it says of this one.
def use_at(-good: Nat -> Type, +plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +r: Nat, +y: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead),
    at: At(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, r, y),
    all: @gone: Nat -> L.Near(gone, half, r) -> @y: Nat -> Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y) -> good(y)) -> good(y):
  (+inside, +paints) = facts
  (+h, (+on, ((+from, +to), +between))) = at
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +gone = K.past(ahead, half, h)
  +on2 = on_way(ahead, half, h, on)
  use_at.on(good, plan, s, ahead, body, gone, half, r, y, past.in(M.forward(ahead), half, r, h, on, to, from), all,
    %K.center_is(s, ahead, half, gone, F.true(P.inside(s, ahead), inside), F.true(Nat.is_le(gone, Nat.add(half, half)), on2)) : Z.Feet(plan, half, body, _, y)
    %Equal.sym(Nat, K.past(ahead, half, gone), h, past.back(M.forward(ahead), half, h, on)) : Z.Feet(plan, half, body, U.center(x, a, b, half, Nat.add(half, _)), y)
      V.between_feet(plan, x, a, b, half, body, h, y, on, fits, paints, between))

# ---------------- The heights of one move ----------------

def early_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +r: Nat, long: Bool, +g: Nat, +on: F.Le(S.last(long, g), Nat.add(half, half)), in: E.InFrame(half, r, g, S.last(long, g))) ->
    At(plan, x_axis, a, b, half, body, r, H.early(plan, x_axis, a, b, half, body, long, g)):
  match long:
    case True{}:
      (+one, +two) = in
      +y = H.before(plan, x_axis, a, b, half, body, g)
      +z = H.after(plan, x_axis, a, b, half, body, g)
      (g, (A.le([half, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (on, Unit{}), {==}),
        ((A.le([g, r, half], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.A{G.L{1n}, G.V{0n}}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (one, Unit{}),
        {==}), A.le([half, r, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (two, Unit{}), {==})),
        (X.low_right(y, z), T.right_max(y, z)))))
    case False{}:
      (+one, +two) = in
      +y = H.before(plan, x_axis, a, b, half, body, g)
      +z = H.after(plan, x_axis, a, b, half, body, g)
      (g, (on, ((A.le([g, r, half], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (one, Unit{}), {==}),
        A.le([half, r, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (two, Unit{}), {==})),
        (X.low_left(y, z), T.left_max(y, z)))))

def late_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +r: Nat, long: Bool, +g: Nat, +on: F.Le(S.last(long, g), Nat.add(half, half)), in: E.InFrame(half, r, g, S.last(long, g))) ->
    At(plan, x_axis, a, b, half, body, r, H.late(plan, x_axis, a, b, half, body, long, g)):
  match long:
    case True{}:
      (+one, +two) = in
      +y = H.before(plan, x_axis, a, b, half, body, 1n+g)
      +z = H.after(plan, x_axis, a, b, half, body, 1n+g)
      (1n+g, (on, ((A.le([g, r, half], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.A{G.L{1n}, G.V{0n}}, G.V{1n}}}], G.V{2n}, G.A{G.A{G.L{1n}, G.V{0n}}, G.V{1n}}, 0n,
        G.L{1n}, (one, Unit{}), {==}), two), (X.low_left(y, z), T.left_max(y, z)))))
    case False{}:
      (+one, +two) = in
      +y = H.before(plan, x_axis, a, b, half, body, g)
      +z = H.after(plan, x_axis, a, b, half, body, g)
      (g, (on, ((A.le([g, r, half], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (one, Unit{}), {==}),
        A.le([half, r, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{1n}, (two, Unit{}), {==})),
        (X.low_right(y, z), T.right_max(y, z)))))

def one_of(-good: Nat -> Type, -m: Nat, -y: Nat, -z: Nat, c: Or({m == y : Nat}, {m == z : Nat}), one: good(y), other: good(z)) -> good(m):
  match c:
    case Inl{same}:
      %Equal.sym(Nat, m, y, same) : good(_)
      one
    case Inr{same}:
      %Equal.sym(Nat, m, z, same) : good(_)
      other

def high_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +r: Nat, +long: Bool, +g: Nat, +on: F.Le(S.last(long, g), Nat.add(half, half)), +in: E.InFrame(half, r, g, S.last(long, g))) ->
    At(plan, x_axis, a, b, half, body, r, Nat.max(H.early(plan, x_axis, a, b, half, body, long, g), H.late(plan, x_axis, a, b, half, body, long, g))):
  +y = H.early(plan, x_axis, a, b, half, body, long, g)
  +z = H.late(plan, x_axis, a, b, half, body, long, g)
  one_of(h => At(plan, x_axis, a, b, half, body, r, h), Nat.max(y, z), y, z, O.max_pick(y, z), early_at(plan, x_axis, a, b, half, body, r, long, g, on, in), late_at(plan, x_axis, a, b, half, body, r, long, g, on, in))

def low_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +r: Nat, +long: Bool, +g: Nat, +on: F.Le(S.last(long, g), Nat.add(half, half)), +in: E.InFrame(half, r, g, S.last(long, g))) ->
    At(plan, x_axis, a, b, half, body, r, Nat.min(H.early(plan, x_axis, a, b, half, body, long, g), H.late(plan, x_axis, a, b, half, body, long, g))):
  +y = H.early(plan, x_axis, a, b, half, body, long, g)
  +z = H.late(plan, x_axis, a, b, half, body, long, g)
  one_of(h => At(plan, x_axis, a, b, half, body, r, h), Nat.min(y, z), y, z, N.min_pick(y, z), early_at(plan, x_axis, a, b, half, body, r, long, g, on, in), late_at(plan, x_axis, a, b, half, body, r, long, g, on, in))

# ---------------- One door ----------------

def gate(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +wide: Nat, +thick: Nat, +at: P.Spot, +room: Nat, +top: Nat) -> C.Gate:
  C.Gate{wide, thick, P.height(plan, at), Z.higher(plan, s, ahead), room, top}

def Past(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gate: C.Gate, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  C.Passed(gate, plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, M.level(half, tall))

def side_between(under: Bool, +tall: Nat, +low: Nat, +high: Nat, +y: Nat, +z: Nat, +h: Nat, both: F.Both(C.Side(under, tall, low, high, y), C.Side(under, tall, low, high, z)), between: F.Both(F.Le(Nat.min(y, z), h), F.Le(h, Nat.max(y, z)))) ->
    C.Side(under, tall, low, high, h):
  match under:
    case True{}:
      (+one, +two) = both
      (_, +up) = between
      one_of(m => F.Le(h, m) -> F.Le(Nat.add(h, tall), low), Nat.max(y, z), y, z, O.max_pick(y, z),
        +hy => A.le([low, h, tall, y], [A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
          (hy, (one, Unit{})), {==}), +hz => A.le([low, h, tall, z], [A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}],
          G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n}, (hz, (two, Unit{})), {==}))(up)
    case False{}:
      (+one, +two) = both
      (+down, _) = between
      one_of(m => F.Le(m, h) -> F.Le(high, h), Nat.min(y, z), y, z, N.min_pick(y, z),
        +yh => A.le([h, high, y], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (yh, (one, Unit{})), {==}),
          +zh => A.le([h, high, z], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (zh, (two, Unit{})),
          {==}))(down)

# In the frame the feet are on the side that the body chose where it came to it.
def side_here(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gate: C.Gate, +half: Nat, +body: Nat, +tall: Nat, +gone: Nat, +y: Nat, +fits: F.Le(1n+body, half), +space: F.Le(C.reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, C.thick(gate)),
    +less: B.Lt(C.low(gate, half, body), C.high(gate, half)), +facts: Facts(plan, s, ahead), +all: Past(plan, s, ahead, gate, half, body, tall), near: F.Both(F.Le(gone, Nat.add(half, C.reach(gate, body))), F.Le(half, Nat.add(gone, C.reach(gate, body)))),
    feet: Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)) ->
    C.Side(C.goes_under(gate, plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, M.level(half, tall)), M.level(half, tall), C.low(gate, half, body), C.high(gate, half), y):
  (+up, +down) = near
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +t = M.level(half, tall)
  +r = C.reach(gate, body)
  +g = K.past(ahead, half, gone)
  +on = A.le([half, gone, r], [A.Hint{G.L{1n}, G.V{1n}, G.A{G.V{0n}, G.V{2n}}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (up, (space, Unit{})), {==})
  +in = past.in(M.forward(ahead), half, r, gone, on, up, down)
  side_between(C.goes_under(gate, plan, x, a, b, half, body, t), t, C.low(gate, half, body), C.high(gate, half), H.before(plan, x, a, b, half, body, g), H.after(plan, x, a, b, half, body, g), y,
    C.through(gate, plan, x, a, b, half, body, t, g, fits, space, thin, solid, less, all, B.first(F.Le(half, Nat.add(g, r)), F.Le(g, Nat.add(half, r)), in), B.second(F.Le(half, Nat.add(g, r)), F.Le(g, Nat.add(half, r)), in)),
    feet_at(plan, s, ahead, half, body, gone, y, fits, on, facts, feet))

def as_under(under: Bool, +tall: Nat, +low: Nat, +high: Nat, +y: Nat, yes: F.Yes(under), side: C.Side(under, tall, low, high, y)) -> F.Le(Nat.add(y, tall), low):
  match under:
    case True{}:
      side
    case False{}:
      Empty.absurd(F.Le(Nat.add(y, tall), low), yes)

def as_over(under: Bool, +tall: Nat, +low: Nat, +high: Nat, +y: Nat, no: F.No(under), side: C.Side(under, tall, low, high, y)) -> F.Le(high, y):
  match under:
    case True{}:
      Empty.absurd(F.Le(high, y), no)
    case False{}:
      side

def Fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Type:
  Z.Fits(plan, s, ahead, W.Size{half, body, tall, wide, thick}, W.Door{at, side, room, top})

def fits.side(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick),
    +less: B.Lt(C.low(gate(plan, s, ahead, wide, thick, at, room, top), half, body), C.high(gate(plan, s, ahead, wide, thick, at, room, top), half)), +facts: Facts(plan, s, ahead), +all: Past(plan, s, ahead, gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall),
    c: F.One(F.Yes(C.goes_under(gate(plan, s, ahead, wide, thick, at, room, top), plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, M.level(half, tall))),
      F.No(C.goes_under(gate(plan, s, ahead, wide, thick, at, room, top), plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, M.level(half, tall))))) -> Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top):
  match c:
    case Inl{+yes}:
      +door = gate(plan, s, ahead, wide, thick, at, room, top)
      +t = M.level(half, tall)
      +low = C.low(door, half, body)
      Inr{Inl{+gone => near => +y => feet => F.true(Nat.is_le(Nat.add(y, t), low),
        as_under(C.goes_under(door, plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, t), t, low, C.high(door, half), y, yes,
          side_here(plan, s, ahead, door, half, body, tall, gone, y, fits, space, thin, solid, less, facts, all, near_two(gone, half, Nat.add(body, thick), near), feet)))}}
    case Inr{+no}:
      +door = gate(plan, s, ahead, wide, thick, at, room, top)
      +t = M.level(half, tall)
      +high = C.high(door, half)
      Inr{Inr{+gone => near => +y => feet => F.true(Nat.is_le(high, y),
        as_over(C.goes_under(door, plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, t), t, C.low(door, half, body), high, y, no,
          side_here(plan, s, ahead, door, half, body, tall, gone, y, fits, space, thin, solid, less, facts, all, near_two(gone, half, Nat.add(body, thick), near), feet)))}}

def scaled(+low: Nat, +high: Nat, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), +less: B.Lt(low, high)) -> B.Lt(Nat.mul(low, Nat.add(half, half)), Nat.mul(high, Nat.add(half, half))):
  A.le([high, half, low, body], [A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.V{1n}}],
    G.A{G.L{1n}, G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.A{G.V{1n}, G.V{3n}}, (less, (fits, Unit{})), {==})

def fits.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick),
    +facts: Facts(plan, s, ahead), +all: Past(plan, s, ahead, gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall),
    c: F.One(F.Le(Nat.add(P.height(plan, at), top), J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at))), F.No(Nat.is_le(Nat.add(P.height(plan, at), top), J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at)))))) ->
    Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top):
  match c:
    case Inl{yes}:
      Inl{F.true(Nat.is_le(Nat.add(P.height(plan, at), top), J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at))), yes)}
    case Inr{+no}:
      +end = Nat.add(P.height(plan, at), top)
      +start = J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at))
      fits.side(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, thin, solid, scaled(start, end, half, body, fits, B.more(end, start, no)), facts, all,
        F.either(C.goes_under(gate(plan, s, ahead, wide, thick, at, room, top), plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, M.level(half, tall))))

# If the body gets past the frame, the player fits.
def fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick),
    +facts: Facts(plan, s, ahead), +all: Past(plan, s, ahead, gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall)) -> Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top):
  fits.on(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, thin, solid, facts, all,
    F.order(Nat.add(P.height(plan, at), top), J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at))))

# ---------------- And from the statement to the sweep ----------------

def flat_no(+low: Nat, +high: Nat, +half: Nat, +le: F.Le(high, low), +less: B.Lt(Nat.mul(low, Nat.add(half, half)), Nat.mul(high, Nat.add(half, half)))) -> Empty:
  A.le([low, half, high], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}}, G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}},
    A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{2n}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (less, (le, Unit{})), {==})

# A move that hits the frame of a door that the player fits through.
def hit_no(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), facts: Facts(plan, s, ahead), +long: Bool, +g: Nat, +on: F.Le(S.last(long, g), Nat.add(half, half)),
    all: Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top),
    struck: J.Struck(half, Nat.add(body, thick), g, S.last(long, g), C.low(gate(plan, s, ahead, wide, thick, at, room, top), half, body), C.high(gate(plan, s, ahead, wide, thick, at, room, top), half),
      Nat.min(H.early(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, long, g), H.late(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, long, g)),
      Nat.add(Nat.max(H.early(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, long, g), H.late(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, long, g)), M.level(half, tall)))) -> Empty:
  match all:
    case Inl{none}:
      (_, (+less, _)) = struck
      +end = Nat.add(P.height(plan, at), top)
      +start = J.start(Nat.is_le(body, wide), Z.higher(plan, s, ahead), room, P.height(plan, at))
      flat_no(start, end, half, F.yes(Nat.is_le(end, start), none), less)
    case Inr{Inl{under}}:
      (+in, (_, (_, +over))) = struck
      +x = M.along_x(ahead)
      +a = K.count(s, ahead)
      +b = K.line_of(s, ahead)
      +t = M.level(half, tall)
      +low = C.low(gate(plan, s, ahead, wide, thick, at, room, top), half, body)
      +m = Nat.max(H.early(plan, x, a, b, half, body, long, g), H.late(plan, x, a, b, half, body, long, g))
      B.never(low, Nat.add(m, t), over, F.yes(Nat.is_le(Nat.add(m, t), low),
        use_at(h => L.AtMost(Nat.add(h, t), low), plan, s, ahead, half, body, Nat.add(body, thick), m, fits, facts, high_at(plan, x, a, b, half, body, Nat.add(body, thick), long, g, on, in), under)))
    case Inr{Inr{over}}:
      (+in, (_, (+under, _))) = struck
      +x = M.along_x(ahead)
      +a = K.count(s, ahead)
      +b = K.line_of(s, ahead)
      +high = C.high(gate(plan, s, ahead, wide, thick, at, room, top), half)
      +m = Nat.min(H.early(plan, x, a, b, half, body, long, g), H.late(plan, x, a, b, half, body, long, g))
      B.never(m, high, under, F.yes(Nat.is_le(high, m),
        use_at(h => L.AtMost(high, h), plan, s, ahead, half, body, Nat.add(body, thick), m, fits, facts, low_at(plan, x, a, b, half, body, Nat.add(body, thick), long, g, on, in), over)))

def past.no(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +low: F.Le(P.height(plan, at), Z.higher(plan, s, ahead)), facts: Facts(plan, s, ahead),
    hits: Y.Hits(plan, s, ahead, C.blocks(gate(plan, s, ahead, wide, thick, at, room, top), M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half), half, body, M.level(half, tall)),
    all: Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top)) -> Empty:
  (+g, (+long, (+on, +no))) = hits
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +y = H.early(plan, x, a, b, half, body, long, g)
  +z = H.late(plan, x, a, b, half, body, long, g)
  hit_no(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, facts, long, g, on, all,
    J.strikes(x, a, b, half, body, wide, thick, P.height(plan, at), Z.higher(plan, s, ahead), room, top, g, S.last(long, g), Nat.min(y, z), Nat.add(Nat.max(y, z), M.level(half, tall)), space, low, no))

# If the player fits, the body gets past the frame.
def past(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +low: F.Le(P.height(plan, at), Z.higher(plan, s, ahead)), +facts: Facts(plan, s, ahead),
    all: Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top)) -> Past(plan, s, ahead, gate(plan, s, ahead, wide, thick, at, room, top), half, body, tall):
  Y.passes(plan, s, ahead, C.blocks(gate(plan, s, ahead, wide, thick, at, room, top), M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half), half, body, M.level(half, tall), fits,
    hits => past.no(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top, fits, space, low, facts, hits, all))
