import Base
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/statements.bend as L
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/logic.bend as U
import ../../painted-map-162/parts/walk.bend as K
import ../../painted-map-162/parts/at.bend as Q
import ../../painted-map-162/parts/top.bend as T
import ../../painted-map-162/parts/corner.bend as X
import ../../painted-map-162/parts/edge.bend as E
import ../../painted-map-162/parts/low.bend as N
import ../map.bend as W
import ../statements.bend as Z
import ./bits.bend as B
import ./lines.bend as D
import ./frame.bend as J
import ./level.bend as H
import ./climb.bend as C
import ./limit.bend as I
import ./fits.bend as S

# One door on the way, in the words of the rules for painting. Where the feet stay low, a door
# that passes the rule is one that the player fits through. On level tiles it's the other way
# around too.

# ---------------- The heights of the two tiles ----------------

def tall_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool) -> Nat:
  E.tall(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead))

def These(+s: P.Spot, +ahead: P.Side) -> Type:
  N.These(s, ahead, N.tile_of(s, ahead, False{}), N.tile_of(s, ahead, True{}))

def tall_low.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, -t: P.Spot, -u: P.Spot, these: N.These(s, ahead, t, u)) -> F.Le(P.height(plan, t), Z.higher(plan, s, ahead)):
  match these:
    case Inl{(st, _)}:
      %st : F.Le(P.height(plan, _), Z.higher(plan, s, ahead))
      T.left_max(P.height(plan, s), P.height(plan, P.next(s, ahead)))
    case Inr{(nt, _)}:
      %nt : F.Le(P.height(plan, _), Z.higher(plan, s, ahead))
      T.right_max(P.height(plan, s), P.height(plan, P.next(s, ahead)))

def tall_low(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +inside: F.Yes(P.inside(s, ahead))) -> F.Le(tall_of(plan, s, ahead, second), Z.higher(plan, s, ahead)):
  tall_low.on(plan, s, ahead, N.tile_of(s, ahead, second), N.tile_of(s, ahead, Bool.not(second)), N.these(s, ahead, second, inside))

def as_high(+plan: P.Plan, -s: P.Spot, -t: P.Spot, +w: Nat, +v: Nat, same: {s == t : P.Spot}, one: F.Le(Nat.mul(P.height(plan, t), w), v)) -> F.Le(Nat.mul(P.height(plan, s), w), v):
  %Equal.sym(P.Spot, s, t, same) : F.Le(Nat.mul(P.height(plan, _), w), v)
  one

# What is at least as high as both tiles is at least as high as the higher one.
def higher_low.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, -t: P.Spot, -u: P.Spot, +w: Nat, +v: Nat, one: F.Le(Nat.mul(P.height(plan, t), w), v), other: F.Le(Nat.mul(P.height(plan, u), w), v), these: N.These(s, ahead, t, u)) ->
    F.Le(Nat.mul(Z.higher(plan, s, ahead), w), v):
  match these:
    case Inl{(st, nu)}:
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, ahead))
      S.one_of(m => F.Le(Nat.mul(m, w), v), Nat.max(h, k), h, k, O.max_pick(h, k), as_high(plan, s, t, w, v, st, one), as_high(plan, P.next(s, ahead), u, w, v, nu, other))
    case Inr{(nt, su)}:
      +h = P.height(plan, s)
      +k = P.height(plan, P.next(s, ahead))
      S.one_of(m => F.Le(Nat.mul(m, w), v), Nat.max(h, k), h, k, O.max_pick(h, k), as_high(plan, s, u, w, v, su, other), as_high(plan, P.next(s, ahead), t, w, v, nt, one))

# The door's own tile is one of the two.
def OneOf(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +at: P.Spot) -> Data:
  F.Some(Bool, second => F.Same(P.height(plan, at), tall_of(plan, s, ahead, second)))

def same_high(+plan: P.Plan, +at: P.Spot, +s: P.Spot, +t: P.Spot, +one: F.Yes(P.same_spot(at, s)), other: {s == t : P.Spot}) -> F.Same(P.height(plan, at), P.height(plan, t)):
  %other : F.Same(P.height(plan, at), P.height(plan, _))
  %U.same_spot(at, s, F.true(P.same_spot(at, s), one)) : F.Same(P.height(plan, at), P.height(plan, _))
  A.is_same(P.height(plan, at), P.height(plan, at), {==})

def one_of(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +at: P.Spot, +side: P.Side,
    c: F.One(F.Both(F.Yes(P.same_spot(at, s)), F.Yes(Z.same_side(side, ahead))), F.Both(F.Yes(P.same_spot(at, P.next(s, ahead))), F.Yes(Z.same_side(side, P.opposite(ahead))))), these: These(s, ahead)) -> OneOf(plan, s, ahead, at):
  match c these:
    case Inl{(+here, _)} Inl{(st, _)}:
      (False{}, same_high(plan, at, s, N.tile_of(s, ahead, False{}), here, st))
    case Inl{(+here, _)} Inr{(_, su)}:
      (True{}, same_high(plan, at, s, N.tile_of(s, ahead, True{}), here, su))
    case Inr{(+there, _)} Inl{(_, nu)}:
      (True{}, same_high(plan, at, P.next(s, ahead), N.tile_of(s, ahead, True{}), there, nu))
    case Inr{(+there, _)} Inr{(nt, _)}:
      (False{}, same_high(plan, at, P.next(s, ahead), N.tile_of(s, ahead, False{}), there, nt))

# ---------------- From the rule to the statement ----------------

def Why(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +thick: Nat, +climb: Nat) -> Data:
  I.Why(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, thick, Z.higher(plan, s, ahead), climb)

# In the frame the feet are nowhere above the limit.
def feet_low(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +thick: Nat, +climb: Nat, +gone: Nat, +y: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead),
    +why: Why(plan, s, ahead, half, body, thick, climb), near: F.Both(F.Le(gone, Nat.add(half, Nat.add(body, thick))), F.Le(half, Nat.add(gone, Nat.add(body, thick)))), feet: Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y)) ->
    F.Le(y, C.limit(half, body, Z.higher(plan, s, ahead), climb)):
  (+up, +down) = near
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  +g = K.past(ahead, half, gone)
  +low = C.limit(half, body, Z.higher(plan, s, ahead), climb)
  +on = A.le([half, gone, body, thick], [A.Hint{G.L{1n}, G.V{1n}, G.A{G.V{0n}, G.A{G.V{2n}, G.V{3n}}}}, A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.V{0n}}], G.V{1n},
    G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n}, (up, (space, Unit{})), {==})
  +limited = I.limited(plan, x, a, b, half, body, thick, g, Z.higher(plan, s, ahead), climb, fits, S.past.in(M.forward(ahead), half, Nat.add(body, thick), gone, on, up, down),
    tall_low(plan, s, ahead, False{}, inside), tall_low(plan, s, ahead, True{}, inside), why)
  +one = B.first(F.Le(H.before(plan, x, a, b, half, body, g), low), F.Le(H.after(plan, x, a, b, half, body, g), low), limited)
  +other = B.second(F.Le(H.before(plan, x, a, b, half, body, g), low), F.Le(H.after(plan, x, a, b, half, body, g), low), limited)
  +m = Nat.max(H.before(plan, x, a, b, half, body, g), H.after(plan, x, a, b, half, body, g))
  +between = S.feet_at(plan, s, ahead, half, body, gone, y, fits, on, facts, feet)
  A.trans(y, m, low, B.second(F.Le(Nat.min(H.before(plan, x, a, b, half, body, g), H.after(plan, x, a, b, half, body, g)), y), F.Le(y, m), between),
    X.high_both(low, H.before(plan, x, a, b, half, body, g), H.after(plan, x, a, b, half, body, g), one, other))

def start_low(narrow: Bool, +joined: Nat, +room: Nat, +base: Nat, +up: F.Le(base, joined)) -> F.Le(base, J.start(narrow, joined, room, base)):
  match narrow:
    case True{}:
      A.le([joined, room, base], [A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, (up, Unit{}), {==})
    case False{}:
      A.refl(base)

def start_narrow(+body: Nat, +wide: Nat, +joined: Nat, +room: Nat, +base: Nat, +narrow: F.Le(body, wide)) -> F.Same(J.start(Nat.is_le(body, wide), joined, room, base), Nat.add(joined, room)):
  Q.pick_yes(Nat.is_le(body, wide), Nat.add(joined, room), base, narrow)

def start_wide(+body: Nat, +wide: Nat, +joined: Nat, +room: Nat, +base: Nat, +no: F.No(Nat.is_le(body, wide))) -> F.Same(J.start(Nat.is_le(body, wide), joined, room, base), base):
  Q.pick_no(Nat.is_le(body, wide), Nat.add(joined, room), base, no)

def Rule(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +more: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat) -> Type:
  Z.Passes(plan, s, ahead, W.Size{half, body, tall, wide, thick}, more, W.Door{at, side, room, top})

# A door that passes the rule, with room for the limit, is one that the player fits through.
def rule_fits(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +climb: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half),
    +low: F.Le(P.height(plan, at), Z.higher(plan, s, ahead)), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead), +why: Why(plan, s, ahead, half, body, thick, climb), rule: Rule(plan, s, ahead, half, body, tall, wide, thick, Nat.mul(climb, body), at, side, room, top)) ->
    S.Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top):
  match rule:
    case Inl{none}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +flat = F.yes(Nat.is_le(top, 0n), none)
      Inl{F.true(Nat.is_le(Nat.add(base, top), start), A.le([start, base, top], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}, A.Hint{G.L{1n}, G.V{2n}, G.L{0n}}],
        G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n}, (start_low(Nat.is_le(body, wide), up, room, base, low), (flat, Unit{})), {==}))}
    case Inr{(slim, Inl{bare})}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +none = F.yes(Nat.is_le(Nat.add(base, top), Nat.add(up, room)), bare)
      +begins = start_narrow(body, wide, up, room, base, F.yes(Nat.is_le(body, wide), slim))
      Inl{F.true(Nat.is_le(Nat.add(base, top), start), A.le([start, base, top, up, room],
        [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.A{G.V{3n}, G.V{4n}}}, A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{4n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (none, (A.down(start, Nat.add(up, room), begins), Unit{})), {==}))}
    case Inr{(slim, Inr{short})}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +room2 = F.yes(Nat.is_le(Nat.add(Nat.mul(tall, Nat.add(half, half)), Nat.mul(climb, body)), Nat.mul(room, Nat.add(half, half))), short)
      +begins = start_narrow(body, wide, up, room, base, F.yes(Nat.is_le(body, wide), slim))
      Inr{Inl{+gone => near => +y => feet =>
        +high = feet_low(plan, s, ahead, half, body, thick, climb, gone, y, fits, space, inside, facts, why, S.near_two(gone, half, Nat.add(body, thick), near), feet)
        F.true(Nat.is_le(Nat.add(y, Nat.mul(tall, Nat.add(half, half))), Nat.mul(start, Nat.add(half, half))),
          A.le([start, half, y, tall, up, climb, body, room], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.M{G.V{4n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{5n}, G.V{6n}}}},
            A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{5n}, G.V{6n}}}, G.M{G.V{7n}, G.A{G.V{1n}, G.V{1n}}}},
            A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.V{4n}, G.V{7n}}, G.V{0n}}], G.A{G.V{2n}, G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n,
            G.L{0n}, (high, (room2, (A.down(start, Nat.add(up, room), begins), Unit{}))), {==}))}}

# ---------------- And back, on level tiles ----------------

def Flat(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Data:
  I.Flat(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead))

# The height just before a place is one that the feet have there.
def feet_there(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +r: Nat, +g: Nat, +on: F.Le(g, Nat.add(half, half)), +from: F.Le(half, Nat.add(g, r)), +to: F.Le(g, Nat.add(half, r))) ->
    S.At(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, r, H.before(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, g)):
  +y = H.before(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, g)
  +z = H.after(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, g)
  (g, (on, ((from, to), (X.low_left(y, z), T.left_max(y, z)))))

# At the edge the feet are as high as the higher tile.
def edge_top(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), +thin: F.Le(1n, body), +inside: F.Yes(P.inside(s, ahead)), +flat: Flat(plan, s, ahead)) ->
    F.Le(Nat.mul(Z.higher(plan, s, ahead), Nat.add(half, half)), H.before(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, half)):
  +x = M.along_x(ahead)
  +a = K.count(s, ahead)
  +b = K.line_of(s, ahead)
  higher_low.on(plan, s, ahead, N.tile_of(s, ahead, False{}), N.tile_of(s, ahead, True{}), Nat.add(half, half), H.before(plan, x, a, b, half, body, half),
    I.edge_high(plan, x, False{}, a, b, half, body, fits, thin, flat), I.edge_high(plan, x, True{}, a, b, half, body, fits, thin, flat), N.these(s, ahead, False{}, inside))

# The head's room at the edge.
def under_edge(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +thick: Nat, +t: Nat, +low: Nat, +fits: F.Le(1n+body, half), +thin: F.Le(1n, body), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead), +flat: Flat(plan, s, ahead),
    under: @gone: Nat -> L.Near(gone, half, Nat.add(body, thick)) -> @y: Nat -> Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y) -> L.AtMost(Nat.add(y, t), low)) ->
    F.Le(Nat.add(Nat.mul(Z.higher(plan, s, ahead), Nat.add(half, half)), t), low):
  +y = H.before(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, half)
  +r = Nat.add(body, thick)
  +up = Z.higher(plan, s, ahead)
  +head = F.yes(Nat.is_le(Nat.add(y, t), low), S.use_at(h => L.AtMost(Nat.add(h, t), low), plan, s, ahead, half, body, r, y, fits, facts,
    feet_there(plan, s, ahead, half, body, r, half, A.le([half], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.V{0n}, Unit{}, {==}),
      A.le([half, r], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==}),
      A.le([half, r], Nil{}, G.V{0n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{1n}, Unit{}, {==})), under))
  A.le([low, up, half, t, y], [A.Hint{G.L{1n}, G.A{G.V{4n}, G.V{3n}}, G.V{0n}}, A.Hint{G.L{1n}, G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}, G.V{4n}}],
    G.A{G.M{G.V{1n}, G.A{G.V{2n}, G.V{2n}}}, G.V{3n}}, G.V{0n}, 0n, G.L{0n}, (head, (edge_top(plan, s, ahead, half, body, fits, thin, inside, flat), Unit{})), {==})

# The place at the end of the frame that is on this tile.
def rim(second: Bool, +half: Nat, +r: Nat) -> Nat:
  match second:
    case False{}:
      Nat.sub(half, r)
    case True{}:
      Nat.add(half, r)

def At(+second: Bool, +half: Nat, +body: Nat, +thick: Nat, +g: Nat) -> Data:
  F.Both(I.Rim(second, half, body, thick, g), F.Both(F.Le(g, Nat.add(half, half)), F.Both(F.Le(half, Nat.add(g, Nat.add(body, thick))), F.Le(g, Nat.add(half, Nat.add(body, thick))))))

def rim_at(second: Bool, +half: Nat, +body: Nat, +thick: Nat, +space: F.Le(Nat.add(body, thick), half)) -> At(second, half, body, thick, rim(second, half, Nat.add(body, thick))):
  match second:
    case False{}:
      +g = Nat.sub(half, Nat.add(body, thick))
      +gap = Q.gap(Nat.add(body, thick), half, space)
      (A.same([half, g, body, thick], [A.Even{G.L{1n}, G.L{0n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{1n}}, G.V{0n}}], G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
        (gap, Unit{}), {==}), (A.le([half, g, body, thick], [A.Hint{G.L{2n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{1n}}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n,
        G.A{G.A{G.V{1n}, G.M{G.L{2n}, G.V{2n}}}, G.M{G.L{2n}, G.V{3n}}}, (A.up(Nat.add(Nat.add(body, thick), g), half, gap), Unit{}), {==}),
        (A.le([g, body, thick, half], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.A{G.V{1n}, G.V{2n}}, G.V{0n}}}], G.V{3n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.L{0n},
          (A.down(Nat.add(Nat.add(body, thick), g), half, gap), Unit{}), {==}), A.le([half, body, thick, g],
          [A.Hint{G.L{1n}, G.A{G.A{G.V{1n}, G.V{2n}}, G.V{3n}}, G.V{0n}}], G.V{3n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n,
          G.A{G.M{G.L{2n}, G.V{1n}}, G.M{G.L{2n}, G.V{2n}}}, (A.up(Nat.add(Nat.add(body, thick), g), half, gap), Unit{}), {==}))))
    case True{}:
      (A.same([half, body, thick], Nil{}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, Unit{}, {==}),
        (A.le([half, body, thick], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
        (space, Unit{}), {==}),
        (A.le([half, body, thick], Nil{}, G.V{0n}, G.A{G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.A{G.M{G.L{2n}, G.V{1n}}, G.M{G.L{2n}, G.V{2n}}},
          Unit{}, {==}), A.le([half, body, thick], Nil{}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.L{0n}, Unit{}, {==}))))

# Over the frame at the end that is on the door's own tile.
def over_rim(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +second: Bool, +half: Nat, +body: Nat, +thick: Nat, +high: Nat, +fits: F.Le(1n+body, half), +solid: F.Le(1n, thick), +facts: S.Facts(plan, s, ahead), +flat: Flat(plan, s, ahead),
    at: At(second, half, body, thick, rim(second, half, Nat.add(body, thick))),
    over: @gone: Nat -> L.Near(gone, half, Nat.add(body, thick)) -> @y: Nat -> Z.Feet(plan, half, body, L.center(s, half, P.Walking{ahead, gone}), y) -> L.AtMost(high, y)) ->
    F.Le(high, Nat.mul(tall_of(plan, s, ahead, second), Nat.add(half, half))):
  (+end, (+on, (+from, +to))) = at
  +r = Nat.add(body, thick)
  +g = rim(second, half, r)
  +y = H.before(plan, M.along_x(ahead), K.count(s, ahead), K.line_of(s, ahead), half, body, g)
  A.trans(high, y, Nat.mul(tall_of(plan, s, ahead, second), Nat.add(half, half)),
    F.yes(Nat.is_le(high, y), S.use_at(h => L.AtMost(high, h), plan, s, ahead, half, body, r, y, fits, facts, feet_there(plan, s, ahead, half, body, r, g, on, from, to), over)),
    I.rim_low(plan, M.along_x(ahead), second, K.count(s, ahead), K.line_of(s, ahead), half, body, thick, g, fits, solid, flat, end))

def no_top(+base: Nat, +top: Nat, +k: Nat, +half: Nat, +body: Nat, +fits: F.Le(1n+body, half), +same: F.Same(base, k), +le: F.Le(Nat.mul(Nat.add(base, top), Nat.add(half, half)), Nat.mul(k, Nat.add(half, half)))) -> F.Le(top, 0n):
  D.by_no(top, 0n, +more => A.le([base, top, half, k, body], [A.Hint{G.L{1n}, G.M{G.A{G.V{0n}, G.V{1n}}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.V{3n}, G.A{G.V{2n}, G.V{2n}}}},
    A.Hint{G.M{G.L{2n}, G.V{2n}}, G.V{3n}, G.V{0n}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{4n}}, G.V{2n}}, A.Hint{G.L{2n}, G.A{G.L{1n}, G.L{0n}}, G.V{1n}}],
    G.L{1n}, G.L{0n}, 1n, G.M{G.M{G.L{2n}, G.V{1n}}, G.V{4n}}, (le, (A.down(base, k, same), (fits, (more, Unit{})))), {==}))

# A door that the player fits through passes the rule.
def fits_rule(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +wide: Nat, +thick: Nat, +at: P.Spot, +side: P.Side, +room: Nat, +top: Nat, +fits: F.Le(1n+body, half), +space: F.Le(Nat.add(body, thick), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick), +high: F.Le(1n, tall),
    +low: F.Le(P.height(plan, at), Z.higher(plan, s, ahead)), +inside: F.Yes(P.inside(s, ahead)), +facts: S.Facts(plan, s, ahead), +flat: Flat(plan, s, ahead), own: OneOf(plan, s, ahead, at), c: F.One(F.Le(body, wide), F.No(Nat.is_le(body, wide))),
    fit: S.Fits(plan, s, ahead, half, body, tall, wide, thick, at, side, room, top)) -> Rule(plan, s, ahead, half, body, tall, wide, thick, 0n, at, side, room, top):
  (+second, +same) = own
  match c fit:
    case Inl{+narrow} Inl{none}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +begins = start_narrow(body, wide, up, room, base, narrow)
      +flat2 = F.yes(Nat.is_le(Nat.add(base, top), start), none)
      Inr{(F.true(Nat.is_le(body, wide), narrow), Inl{F.true(Nat.is_le(Nat.add(base, top), Nat.add(up, room)),
        A.le([up, room, base, top, start], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.V{4n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.V{1n}}}], G.A{G.V{2n}, G.V{3n}},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (flat2, (A.up(start, Nat.add(up, room), begins), Unit{})), {==}))})}
    case Inr{+no} Inl{none}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +begins = start_wide(body, wide, up, room, base, no)
      +flat2 = F.yes(Nat.is_le(Nat.add(base, top), start), none)
      Inl{F.true(Nat.is_le(top, 0n), A.le([top, base, start], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{0n}}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{1n}}], G.V{0n}, G.L{0n}, 0n,
        G.L{0n}, (flat2, (A.up(start, base, begins), Unit{})), {==}))}
    case Inl{+narrow} Inr{Inl{under}}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +begins = start_narrow(body, wide, up, room, base, narrow)
      +head = under_edge(plan, s, ahead, half, body, thick, Nat.mul(tall, Nat.add(half, half)), Nat.mul(start, Nat.add(half, half)), fits, thin, inside, facts, flat, under)
      Inr{(F.true(Nat.is_le(body, wide), narrow), Inr{F.true(Nat.is_le(Nat.add(Nat.mul(tall, Nat.add(half, half)), 0n), Nat.mul(room, Nat.add(half, half))),
        A.le([room, half, tall, up, start], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}},
          G.M{G.V{4n}, G.A{G.V{1n}, G.V{1n}}}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{4n}, G.A{G.V{3n}, G.V{0n}}}], G.A{G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}, G.L{0n}},
          G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, 0n, G.L{0n}, (head, (A.up(start, Nat.add(up, room), begins), Unit{})), {==}))})}
    case Inr{+no} Inr{Inl{under}}:
      +base = P.height(plan, at)
      +up = Z.higher(plan, s, ahead)
      +start = J.start(Nat.is_le(body, wide), up, room, base)
      +begins = start_wide(body, wide, up, room, base, no)
      +head = under_edge(plan, s, ahead, half, body, thick, Nat.mul(tall, Nat.add(half, half)), Nat.mul(start, Nat.add(half, half)), fits, thin, inside, facts, flat, under)
      Empty.absurd(Rule(plan, s, ahead, half, body, tall, wide, thick, 0n, at, side, room, top),
        A.le([up, half, tall, start, base, body], [A.Hint{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}},
          G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{3n}, G.V{4n}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{4n}, G.V{0n}},
          A.Hint{G.M{G.L{2n}, G.V{1n}}, G.L{1n}, G.V{2n}}, A.Hint{G.L{2n}, G.A{G.L{1n}, G.V{5n}}, G.V{1n}}], G.L{1n}, G.L{0n}, 1n, G.M{G.L{2n}, G.V{5n}},
          (head, (A.up(start, base, begins), (low, (high, (fits, Unit{}))))), {==}))
    case c Inr{Inr{over}}:
      +base = P.height(plan, at)
      Inl{F.true(Nat.is_le(top, 0n), no_top(base, top, tall_of(plan, s, ahead, second), half, body, fits, same,
        over_rim(plan, s, ahead, second, half, body, thick, Nat.mul(Nat.add(base, top), Nat.add(half, half)), fits, solid, facts, flat, rim_at(second, half, body, thick, space), over)))}
