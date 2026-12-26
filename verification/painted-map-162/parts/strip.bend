import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../../highest-support-162/order.bend as O
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./numbers.bend as N
import ./at.bend as Q

# One straight piece of the model's floor, by the distance from the center of the tile.

# `q` is the place `d` steps ahead of the center, or else behind it.
def Off(ahead: Bool, +center: Nat, +d: Nat, +q: Nat) -> Data:
  match ahead:
    case True{}:
      F.Same(q, Nat.add(center, d))
    case False{}:
      F.Same(Nat.add(q, d), center)

# `z` is the height after `t` steps, from `y` up by `up` and down by `down` with each.
def After(+y: Nat, +up: Nat, +down: Nat, +t: Nat, +z: Nat) -> Data:
  F.Same(Nat.add(z, Nat.mul(t, down)), Nat.add(y, Nat.mul(t, up)))

# The place is on this piece, `t` steps from its near end, and that high there.
def On(+r: S.Patch, +q: Nat, +z: Nat) -> Data:
  F.Both(HOn(r, q), F.Same(H.surface(r, q), z))

def HOn(patch: S.Patch, +q: Nat) -> Data:
  match patch:
    case S.Rising{+low, length, _, _}:
      F.Both(F.Le(low, q), F.Le(q, Nat.add(low, length)))
    case S.Falling{+low, length, _, _}:
      F.Both(F.Le(low, q), F.Le(q, Nat.add(low, length)))

def pick_on(c: Bool, -one: S.Patch, -other: S.Patch, -q: Nat, -z: Nat, yes: F.Yes(c) -> On(one, q, z), no: F.No(c) -> On(other, q, z)) ->
    On(Bool.pick(S.Patch, c, one, other), q, z):
  match c:
    case True{}:
      yes(Unit{})
    case False{}:
      no(Unit{})

def pick_off(-goal: Type, c: Bool, -one: S.Patch, -other: S.Patch, -q: Nat, on: HOn(Bool.pick(S.Patch, c, one, other), q), yes: HOn(one, q) -> goal, no: HOn(other, q) -> goal) -> goal:
  match c:
    case True{}:
      yes(on)
    case False{}:
      no(on)

def same_self(+a: Nat) -> F.Same(a, a):
  A.is_same(a, a, {==})

# What is left of a line after `length` steps, when it stays above the ground.
def end_is(+y: Nat, +length: Nat, +up: Nat, +down: Nat, +above: F.Le(Nat.mul(length, down), Nat.add(y, Nat.mul(length, up)))) ->
    F.Same(Nat.add(Nat.mul(length, down), M.after_steps(y, length, up, down)), Nat.add(y, Nat.mul(length, up))):
  Q.gap(Nat.mul(length, down), Nat.add(y, Nat.mul(length, up)), above)

# The place `from + t` steps away is on the piece, `y + t up - t down` high.
def strip_at(ahead: Bool, +center: Nat, +from: Nat, +length: Nat, +y: Nat, +up: Nat, +down: Nat, +t: Nat, +q: Nat, +z: Nat,
    +room: F.Le(Nat.add(from, length), center), +above: F.Le(Nat.mul(length, down), Nat.add(y, Nat.mul(length, up))),
    +off: Off(ahead, center, Nat.add(from, t), q), +on: F.Le(t, length), +high: After(y, up, down, t, z)) ->
    On(M.piece(ahead, center, from, length, y, up, down), q, z):
  match ahead:
    case True{}:
      +start = Nat.add(center, from)
      +end = M.after_steps(y, length, up, down)
      +low = A.le([q, center, from, t], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.V{3n},
        (A.down(q, Nat.add(center, Nat.add(from, t)), off), Unit{}), {==})
      +far = A.le([center, from, length, q, t], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{4n}}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{2n}}], G.V{3n},
        G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, 0n, G.L{0n}, (A.up(q, Nat.add(center, Nat.add(from, t)), off), (on, Unit{})), {==})
      pick_on(Nat.is_le(down, up), S.Rising{start, length, y, Nat.sub(up, down)}, S.Falling{start, length, end, Nat.sub(down, up)}, q, z,
        +yes => ((low, far),
          A.same([z, y, Nat.sub(q, start), Nat.sub(up, down), center, from, q, down, up, t],
            [A.Even{G.V{3n}, G.L{0n}, G.A{G.A{G.V{4n}, G.V{5n}}, G.V{2n}}, G.V{6n}}, A.Even{G.V{9n}, G.L{0n}, G.A{G.V{7n}, G.V{3n}}, G.V{8n}},
            A.Even{G.V{3n}, G.L{0n}, G.V{6n}, G.A{G.V{4n}, G.A{G.V{5n}, G.V{9n}}}}, A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.M{G.V{9n}, G.V{7n}}},
            G.A{G.V{1n}, G.M{G.V{9n}, G.V{8n}}}}], G.A{G.V{1n}, G.M{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
            (Q.gap(start, q, low), (Q.gap(down, up, yes), (off, (high, Unit{})))), {==})),
        +no => ((low, far),
          A.same([z, end, Nat.sub(Nat.add(start, length), q), Nat.sub(down, up), q, center, from, length, up, down, t, y],
            [A.Even{G.V{3n}, G.L{0n}, G.A{G.V{4n}, G.V{2n}}, G.A{G.A{G.V{5n}, G.V{6n}}, G.V{7n}}}, A.Even{G.V{7n}, G.V{10n}, G.A{G.V{8n}, G.V{3n}}, G.V{9n}},
            A.Even{G.L{0n}, G.V{3n}, G.V{4n}, G.A{G.V{5n}, G.A{G.V{6n}, G.V{10n}}}}, A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.M{G.V{10n}, G.V{9n}}},
            G.A{G.V{11n}, G.M{G.V{10n}, G.V{8n}}}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.M{G.V{7n}, G.V{9n}}, G.V{1n}}, G.A{G.V{11n}, G.M{G.V{7n}, G.V{8n}}}}],
            G.A{G.V{1n}, G.M{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n, (Q.gap(q, Nat.add(start, length), far),
            (Q.gap(up, down, A.trans(up, 1n+up, down, A.le([up], Nil{}, G.V{0n}, G.A{G.L{1n}, G.V{0n}}, 0n, G.L{1n}, Unit{}, {==}), A.less(down, up, no))),
            (off, (high, (end_is(y, length, up, down, above), Unit{}))))), {==})))
    case False{}:
      +start = Nat.sub(center, Nat.add(from, length))
      +end = M.after_steps(y, length, up, down)
      +begin = Q.gap(Nat.add(from, length), center, room)
      +low = A.le([q, start, from, t, center, length], [A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.A{G.V{2n}, G.V{3n}}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{5n}},
        A.Hint{G.L{1n}, G.A{G.A{G.V{2n}, G.V{5n}}, G.V{1n}}, G.V{4n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
        (A.down(Nat.add(q, Nat.add(from, t)), center, off), (on, (A.up(Nat.add(Nat.add(from, length), start), center, begin), Unit{}))), {==})
      +far = A.le([start, length, q, from, t, center], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.A{G.V{3n}, G.V{4n}}}, G.V{5n}},
        A.Hint{G.L{1n}, G.V{5n}, G.A{G.A{G.V{3n}, G.V{1n}}, G.V{0n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{4n},
        (A.up(Nat.add(q, Nat.add(from, t)), center, off), (A.down(Nat.add(Nat.add(from, length), start), center, begin), Unit{})), {==})
      pick_on(Nat.is_le(down, up), S.Falling{start, length, y, Nat.sub(up, down)}, S.Rising{start, length, end, Nat.sub(down, up)}, q, z,
        +yes => ((low, far),
          A.same([z, y, Nat.sub(Nat.add(start, length), q), Nat.sub(up, down), q, start, length, down, up, from, center, t],
            [A.Even{G.V{3n}, G.L{0n}, G.A{G.V{4n}, G.V{2n}}, G.A{G.V{5n}, G.V{6n}}}, A.Even{G.V{11n}, G.L{0n}, G.A{G.V{7n}, G.V{3n}}, G.V{8n}},
            A.Even{G.V{3n}, G.L{0n}, G.A{G.A{G.V{9n}, G.V{6n}}, G.V{5n}}, G.V{10n}}, A.Even{G.L{0n}, G.V{3n}, G.A{G.V{4n}, G.A{G.V{9n}, G.V{11n}}}, G.V{10n}},
            A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.M{G.V{11n}, G.V{7n}}}, G.A{G.V{1n}, G.M{G.V{11n}, G.V{8n}}}}], G.A{G.V{1n}, G.M{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
            (Q.gap(q, Nat.add(start, length), far), (Q.gap(down, up, yes), (begin, (off, (high, Unit{}))))), {==})),
        +no => ((low, far),
          A.same([z, end, Nat.sub(q, start), Nat.sub(down, up), start, q, from, length, center, up, down, t, y],
            [A.Even{G.V{3n}, G.L{0n}, G.A{G.V{4n}, G.V{2n}}, G.V{5n}}, A.Even{G.L{0n}, G.V{3n}, G.A{G.A{G.V{6n}, G.V{7n}}, G.V{4n}}, G.V{8n}},
            A.Even{G.V{7n}, G.V{11n}, G.A{G.V{9n}, G.V{3n}}, G.V{10n}}, A.Even{G.V{3n}, G.L{0n}, G.A{G.V{5n}, G.A{G.V{6n}, G.V{11n}}}, G.V{8n}},
            A.Even{G.L{0n}, G.L{1n}, G.A{G.V{0n}, G.M{G.V{11n}, G.V{10n}}}, G.A{G.V{12n}, G.M{G.V{11n}, G.V{9n}}}},
            A.Even{G.L{1n}, G.L{0n}, G.A{G.M{G.V{7n}, G.V{10n}}, G.V{1n}}, G.A{G.V{12n}, G.M{G.V{7n}, G.V{9n}}}}], G.A{G.V{1n}, G.M{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
            (Q.gap(start, q, low), (begin, (Q.gap(up, down, A.trans(up, 1n+up, down, A.le([up], Nil{}, G.V{0n}, G.A{G.L{1n}, G.V{0n}}, 0n, G.L{1n}, Unit{}, {==}),
            A.less(down, up, no))), (off, (high, (end_is(y, length, up, down, above), Unit{})))))), {==})))

# And every place on the piece is such a place.
def Away(+ahead: Bool, +center: Nat, +from: Nat, +length: Nat, +q: Nat) -> Data:
  F.Some(Nat, t => F.Both(F.Le(t, length), Off(ahead, center, Nat.add(from, t), q)))

def strip_on.ahead(+center: Nat, +from: Nat, +length: Nat, +q: Nat, on: HOn(S.Rising{Nat.add(center, from), length, 0n, 0n}, q)) -> Away(True{}, center, from, length, q):
  (+low, +far) = on
  +start = Nat.add(center, from)
  +t = Nat.sub(q, start)
  (t, (A.le([length, t, center, from, q], [A.Hint{G.L{1n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{1n}}, G.V{4n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{0n}}}],
    G.V{1n}, G.V{0n}, 0n, G.L{0n}, (A.up(Nat.add(Nat.add(center, from), t), q, Q.gap(start, q, low)), (far, Unit{})), {==}),
    A.same([center, from, t, q], [A.Even{G.L{0n}, G.L{1n}, G.A{G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, G.V{3n}}], G.V{3n}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n,
      (Q.gap(start, q, low), Unit{}), {==})))

def strip_on.behind(+center: Nat, +from: Nat, +length: Nat, +q: Nat, +room: F.Le(Nat.add(from, length), center),
    on: HOn(S.Rising{Nat.sub(center, Nat.add(from, length)), length, 0n, 0n}, q)) -> Away(False{}, center, from, length, q):
  (+low, +far) = on
  +start = Nat.sub(center, Nat.add(from, length))
  +begin = Q.gap(Nat.add(from, length), center, room)
  +t = Nat.sub(Nat.add(start, length), q)
  (t, (A.le([length, t, q, start], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.A{G.V{3n}, G.V{0n}}}, A.Hint{G.L{1n}, G.V{3n}, G.V{2n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
    (A.up(Nat.add(q, t), Nat.add(start, length), Q.gap(q, Nat.add(start, length), far)), (low, Unit{})), {==}),
    A.same([center, q, from, t, start, length], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{3n}}, G.A{G.V{4n}, G.V{5n}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.A{G.V{2n}, G.V{5n}}, G.V{4n}}, G.V{0n}}], G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
      (Q.gap(q, Nat.add(start, length), far), (begin, Unit{})), {==})))

def strip_on(ahead: Bool, +center: Nat, +from: Nat, +length: Nat, +y: Nat, +up: Nat, +down: Nat, +q: Nat,
    +room: F.Le(Nat.add(from, length), center), on: HOn(M.piece(ahead, center, from, length, y, up, down), q)) -> Away(ahead, center, from, length, q):
  match ahead:
    case True{}:
      +start = Nat.add(center, from)
      +end = M.after_steps(y, length, up, down)
      strip_on.ahead(center, from, length, q, pick_off(HOn(S.Rising{start, length, 0n, 0n}, q), Nat.is_le(down, up),
        S.Rising{start, length, y, Nat.sub(up, down)}, S.Falling{start, length, end, Nat.sub(down, up)}, q, on, yes => yes, no => no))
    case False{}:
      +start = Nat.sub(center, Nat.add(from, length))
      +end = M.after_steps(y, length, up, down)
      strip_on.behind(center, from, length, q, room, pick_off(HOn(S.Rising{start, length, 0n, 0n}, q), Nat.is_le(down, up),
        S.Falling{start, length, y, Nat.sub(up, down)}, S.Rising{start, length, end, Nat.sub(down, up)}, q, on, yes => yes, no => no))
