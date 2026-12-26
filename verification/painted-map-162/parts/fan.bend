import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/statements.bend as H
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./at.bend as Q
import ./strip.bend as R

# Why the model's lines are enough for a tile where ramps turn or cross. `a` steps from the
# center, the floor under the body is highest on the center line, on the line to a corner, or
# under the body's side. This is about one quarter of the tile.

# Some piece is at least `y` high at `q`.
def High(+r: S.Patch, +q: Nat, +y: Nat) -> Data:
  F.Both(R.HOn(r, q), F.Le(y, H.surface(r, q)))

def high(+r: S.Patch, +q: Nat, +y: Nat, +z: Nat, on: R.On(r, q, z), +yz: F.Le(y, z)) -> High(r, q, y):
  (+there, +same) = on
  +s = H.surface(r, q)
  (there, A.le([s, y, z], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (yz, (A.down(s, z, same), Unit{})),
    {==}))

# The height of a line after `t` steps.
def after_is(+y: Nat, +up: Nat, +down: Nat, +t: Nat, +above: F.Le(Nat.mul(t, down), Nat.add(y, Nat.mul(t, up)))) -> R.After(y, up, down, t, M.after_steps(y, t, up, down)):
  +z = M.after_steps(y, t, up, down)
  A.same([y, t, up, z, down], [A.Even{G.L{1n}, G.L{0n}, G.A{G.M{G.V{1n}, G.V{4n}}, G.V{3n}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}}], G.A{G.V{3n}, G.M{G.V{1n}, G.V{4n}}},
    G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, (R.end_is(y, t, up, down, above), Unit{}), {==})

# A line that is above the ground at both ends of it, for each of the four pieces.
def level_is(+half: Nat, +h: Nat) -> F.Same(M.level(half, h), Nat.mul(h, Nat.add(half, half))):
  R.same_self(M.level(half, h))

# Under the body's side: the height next to the center, and the height where the line to the corner is.
def inner(+half: Nat, +body: Nat, +h: Nat, +beside: Nat) -> Nat:
  Nat.add(Nat.mul(h, Nat.sub(Nat.add(half, half), body)), Nat.mul(beside, body))

def outer(+half: Nat, +body: Nat, +h: Nat, +corner: Nat) -> Nat:
  Nat.add(Nat.mul(h, Nat.sub(Nat.add(half, half), Nat.add(body, body))), Nat.mul(corner, body))

def inner_is(+half: Nat, +body: Nat, +h: Nat, +beside: Nat, +fits: F.Le(body, half)) ->
    F.Same(Nat.add(inner(half, body, h, beside), Nat.mul(h, body)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body))):
  +rest = Nat.sub(Nat.add(half, half), body)
  A.same([h, half, beside, body, rest], [A.Even{G.V{0n}, G.L{0n}, G.A{G.V{3n}, G.V{4n}}, G.A{G.V{1n}, G.V{1n}}}],
    G.A{G.A{G.M{G.V{0n}, G.V{4n}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{0n}, G.V{3n}}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n,
    (Q.gap(body, Nat.add(half, half), A.le([half, body], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.V{0n}, (fits, Unit{}), {==})),
    Unit{}), {==})

def outer_is(+half: Nat, +body: Nat, +h: Nat, +corner: Nat, +fits: F.Le(body, half)) ->
    F.Same(Nat.add(outer(half, body, h, corner), Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body))):
  +rest = Nat.sub(Nat.add(half, half), Nat.add(body, body))
  A.same([h, half, corner, body, rest], [A.Even{G.V{0n}, G.L{0n}, G.A{G.A{G.V{3n}, G.V{3n}}, G.V{4n}}, G.A{G.V{1n}, G.V{1n}}}],
    G.A{G.A{G.M{G.V{0n}, G.V{4n}}, G.M{G.V{2n}, G.V{3n}}}, G.M{G.V{0n}, G.A{G.V{3n}, G.V{3n}}}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n,
    (Q.gap(Nat.add(body, body), Nat.add(half, half), A.le([half, body], [A.Hint{G.L{2n}, G.V{1n}, G.V{0n}}], G.A{G.V{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (fits, Unit{}), {==})), Unit{}), {==})

# The four pieces at a place, `a` steps from the center.
def on_middle(+ahead: Bool, +center: Nat, +half: Nat, +h: Nat, +end: Nat, +a: Nat, +q: Nat, +room: F.Le(half, center), +as: F.Le(a, half), +off: R.Off(ahead, center, a, q)) ->
    R.On(M.middle(ahead, center, half, h, end), q, M.after_steps(M.level(half, h), a, end, h)):
  +y = M.level(half, h)
  R.strip_at(ahead, center, 0n, half, y, end, h, a, q, M.after_steps(y, a, end, h), room,
    A.le([h, half, end], Nil{}, G.M{G.V{1n}, G.V{0n}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{1n}, G.V{2n}}}, 0n,
      G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{1n}, G.V{2n}}}, Unit{}, {==}), off, as,
    after_is(y, end, h, a, A.le([h, half, a, end], [A.Hint{G.V{0n}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.V{0n}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, (as, Unit{}), {==})))

def on_corner(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +corner: Nat, +a: Nat, +q: Nat, +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, body),
    +off: R.Off(ahead, center, a, q)) -> R.On(M.piece(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h)), q, M.after_steps(M.level(half, h), a, corner, Nat.add(h, h))):
  +y = M.level(half, h)
  R.strip_at(ahead, center, 0n, body, y, corner, Nat.add(h, h), a, q, M.after_steps(y, a, corner, Nat.add(h, h)),
    A.le([center, body, half], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (fits, (room, Unit{})), {==}),
    A.le([h, half, body, corner], [A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.M{G.V{2n}, G.V{3n}}, (fits, Unit{}), {==}), off, as,
    after_is(y, corner, Nat.add(h, h), a, A.le([h, half, a, corner, body], [A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{2n}, G.V{4n}},
      A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{4n}, G.V{1n}}], G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n,
      G.M{G.V{2n}, G.V{3n}}, (as, (fits, Unit{})), {==})))

def on_inner(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +beside: Nat, +corner: Nat, +a: Nat, +q: Nat, +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, body),
    +off: R.Off(ahead, center, a, q)) ->
    R.On(M.piece(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside)), q, M.after_steps(inner(half, body, h, beside), a, corner, Nat.add(h, beside))):
  +y = inner(half, body, h, beside)
  +eq = inner_is(half, body, h, beside, fits)
  R.strip_at(ahead, center, 0n, body, y, corner, Nat.add(h, beside), a, q, M.after_steps(y, a, corner, Nat.add(h, beside)),
    A.le([center, body, half], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (fits, (room, Unit{})), {==}),
    A.le([y, body, corner, h, beside, half], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{4n}, G.V{1n}}}, G.A{G.V{0n}, G.M{G.V{3n}, G.V{1n}}}},
      A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{1n}, G.V{5n}}], G.M{G.V{1n}, G.A{G.V{3n}, G.V{4n}}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.M{G.V{1n}, G.V{2n}},
      (A.down(Nat.add(y, Nat.mul(h, body)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body)), eq), (fits, Unit{})), {==}), off, as,
    after_is(y, corner, Nat.add(h, beside), a, A.le([y, a, corner, h, beside, body, half],
      [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{4n}, G.V{5n}}}, G.A{G.V{0n}, G.M{G.V{3n}, G.V{5n}}}},
      A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{5n}, G.V{6n}}, A.Hint{G.A{G.V{3n}, G.V{4n}}, G.V{1n}, G.V{5n}}], G.M{G.V{1n}, G.A{G.V{3n}, G.V{4n}}},
      G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.M{G.V{1n}, G.V{2n}}, (A.down(Nat.add(y, Nat.mul(h, body)),
      Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body)), eq), (fits, (as, Unit{}))), {==})))

def on_outer(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +corner: Nat, +t: Nat, +q: Nat, +room: F.Le(half, center), +fits: F.Le(body, half), +ts: F.Le(t, Nat.sub(half, body)),
    +off: R.Off(ahead, center, Nat.add(body, t), q)) ->
    R.On(M.piece(ahead, center, body, Nat.sub(half, body), outer(half, body, h, corner), end, h), q, M.after_steps(outer(half, body, h, corner), t, end, h)):
  +y = outer(half, body, h, corner)
  +eq = outer_is(half, body, h, corner, fits)
  +rest = Nat.sub(half, body)
  +sum = Q.gap(body, half, fits)
  R.strip_at(ahead, center, body, rest, y, end, h, t, q, M.after_steps(y, t, end, h), A.le([center, body, rest, half],
    [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
    (A.up(Nat.add(body, rest), half, sum), (room, Unit{})), {==}),
    A.le([y, rest, end, h, body, half, corner], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{4n}}},
      G.A{G.V{0n}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.A{G.V{4n}, G.V{1n}}, G.V{5n}}], G.M{G.V{1n}, G.V{3n}},
      G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.M{G.V{1n}, G.V{3n}}}, G.M{G.V{4n}, G.V{6n}}},
      (A.down(Nat.add(y, Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body)), eq),
      (A.up(Nat.add(body, rest), half, sum), Unit{})), {==}), off, ts,
    after_is(y, end, h, t, A.le([y, t, end, h, body, half, corner, rest], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{4n}}},
      G.A{G.V{0n}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.A{G.V{4n}, G.V{7n}}, G.V{5n}}, A.Hint{G.V{3n}, G.V{1n}, G.V{7n}}],
      G.M{G.V{1n}, G.V{3n}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.M{G.V{3n}, G.V{7n}}}, G.M{G.V{4n}, G.V{6n}}},
      (A.down(Nat.add(y, Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body)), eq),
      (A.up(Nat.add(body, rest), half, sum), (ts, Unit{}))), {==})))

# ---------------- Some line is at least as high as the floor ----------------

def Four(-a: Data, -b: Data, -c: Data, -d: Data) -> Data:
  F.One(a, F.One(b, F.One(c, d)))

# One of the four pieces of this quarter carries the place.
def Lines(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat, +y: Nat) -> Data:
  Four(High(M.middle(ahead, center, half, h, end), q, y),
    High(M.piece(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h)), q, y),
    High(M.piece(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside)), q, y),
    High(M.piece(ahead, center, body, Nat.sub(half, body), outer(half, body, h, corner), end, h), q, y))

def by_middle(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat, +y: Nat,
    +room: F.Le(half, center), +as: F.Le(a, half), +off: R.Off(ahead, center, a, q), +ba: F.Le(b, a), +low: F.Le(corner, Nat.add(h, end)),
    +out: F.Same(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)))) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, y):
  +top = M.level(half, h)
  +z = M.after_steps(top, a, end, h)
  +above = A.le([h, half, a, end], [A.Hint{G.V{0n}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.V{0n}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n,
    G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, (as, Unit{}), {==})
  Inl{high(M.middle(ahead, center, half, h, end), q, y, z, on_middle(ahead, center, half, h, end, a, q, room, as, off),
    A.le([z, y, a, h, half, end, corner, b], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{2n}, G.V{5n}}}, G.A{G.M{G.V{2n}, G.V{3n}}, G.V{0n}}},
      A.Hint{G.V{7n}, G.V{6n}, G.A{G.V{3n}, G.V{5n}}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.M{G.V{3n}, G.A{G.V{2n}, G.V{7n}}}, G.M{G.V{5n}, G.V{7n}}}},
      G.A{G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{5n}, G.V{2n}}}, G.M{G.V{6n}, G.V{7n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(Nat.add(Nat.mul(a, h), z), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, end)), R.end_is(top, a, end, h, above)),
      (low, (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)),
      out), Unit{}))), {==}))}

def by_corner(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +q: Nat, +y: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, body), +off: R.Off(ahead, center, a, q),
    +low: F.Le(Nat.add(y, Nat.mul(a, Nat.add(h, h))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, corner)))) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, y):
  +top = M.level(half, h)
  +z = M.after_steps(top, a, corner, Nat.add(h, h))
  +above = A.le([h, half, a, corner, body], [A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{2n}, G.V{4n}}, A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{4n}, G.V{1n}}],
    G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.M{G.V{2n}, G.V{3n}}, (as, (fits, Unit{})), {==})
  Inr{Inl{high(M.piece(ahead, center, 0n, body, top, corner, Nat.add(h, h)), q, y, z, on_corner(ahead, center, half, body, h, corner, a, q, room, fits, as, off),
    A.le([z, y, a, h, half, corner], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{2n}, G.V{5n}}}, G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}, G.V{0n}}},
      A.Hint{G.L{1n}, G.A{G.V{1n}, G.M{G.V{2n}, G.A{G.V{3n}, G.V{3n}}}}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.M{G.V{2n}, G.V{5n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(Nat.add(Nat.mul(a, Nat.add(h, h)), z), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(a, corner)), R.end_is(top, a, corner, Nat.add(h, h), above)),
      (low, Unit{})), {==}))}}

def by_inner(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat, +y: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, body), +bs: F.Le(b, body), +off: R.Off(ahead, center, a, q), +rise: F.Le(h, beside),
    +out: F.Same(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(b, a)), Nat.mul(beside, a))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, b)), Nat.mul(corner, a)))) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, y):
  +top = inner(half, body, h, beside)
  +eq = inner_is(half, body, h, beside, fits)
  +z = M.after_steps(top, a, corner, Nat.add(h, beside))
  +above = A.le([top, a, corner, h, beside, body, half], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{4n}, G.V{5n}}},
    G.A{G.V{0n}, G.M{G.V{3n}, G.V{5n}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{5n}, G.V{6n}}, A.Hint{G.A{G.V{3n}, G.V{4n}}, G.V{1n}, G.V{5n}}],
    G.M{G.V{1n}, G.A{G.V{3n}, G.V{4n}}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.M{G.V{1n}, G.V{2n}},
    (A.down(Nat.add(top, Nat.mul(h, body)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body)), eq), (fits, (as, Unit{}))), {==})
  Inr{Inr{Inl{high(M.piece(ahead, center, 0n, body, top, corner, Nat.add(h, beside)), q, y, z, on_inner(ahead, center, half, body, h, beside, corner, a, q, room, fits, as, off),
    A.le([z, y, a, h, beside, top, corner, body, half, b, Nat.sub(body, b)], [A.Hint{G.L{1n}, G.A{G.V{5n}, G.M{G.V{2n}, G.V{6n}}},
      G.A{G.M{G.V{2n}, G.A{G.V{3n}, G.V{4n}}}, G.V{0n}}}, A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{8n}, G.V{8n}}}, G.M{G.V{4n}, G.V{7n}}},
      G.A{G.V{5n}, G.M{G.V{3n}, G.V{7n}}}}, A.Hint{G.V{10n}, G.V{3n}, G.V{4n}}, A.Hint{G.V{4n}, G.A{G.V{9n}, G.V{10n}}, G.V{7n}},
      A.Hint{G.V{3n}, G.V{7n}, G.A{G.V{9n}, G.V{10n}}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.M{G.V{3n}, G.A{G.V{9n}, G.V{2n}}}, G.M{G.V{4n}, G.V{2n}}}},
      G.A{G.A{G.M{G.V{3n}, G.A{G.V{8n}, G.V{8n}}}, G.M{G.V{4n}, G.V{9n}}}, G.M{G.V{6n}, G.V{2n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(Nat.add(Nat.mul(a, Nat.add(h, beside)), z), Nat.add(top, Nat.mul(a, corner)), R.end_is(top, a, corner, Nat.add(h, beside), above)),
      (A.down(Nat.add(top, Nat.mul(h, body)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body)), eq),
      (rise, (A.up(Nat.add(b, Nat.sub(body, b)), body, Q.gap(b, body, bs)), (A.down(Nat.add(b, Nat.sub(body, b)), body, Q.gap(b, body, bs)),
      (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(b, a)), Nat.mul(beside, a))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, b)), Nat.mul(corner, a)),
      out), Unit{})))))), {==}))}}}

def by_outer(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat, +y: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, half), +past: F.Le(body, a), +bs: F.Le(b, body), +off: R.Off(ahead, center, a, q), +rise: F.Le(Nat.add(h, end), corner),
    +out: F.Same(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)))) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, y):
  +top = outer(half, body, h, corner)
  +eq = outer_is(half, body, h, corner, fits)
  +rest = Nat.sub(half, body)
  +sum = Q.gap(body, half, fits)
  +t = Nat.sub(a, body)
  +at = Q.gap(body, a, past)
  +z = M.after_steps(top, t, end, h)
  +ts = A.le([rest, t, body, a, half], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{2n}, G.V{0n}}},
    A.Hint{G.L{1n}, G.V{3n}, G.V{4n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (A.up(Nat.add(body, t), a, at), (A.down(Nat.add(body, rest), half, sum), (as, Unit{}))), {==})
  +above = A.le([top, t, end, h, body, half, corner, rest], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{4n}}},
    G.A{G.V{0n}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.A{G.V{4n}, G.V{7n}}, G.V{5n}}, A.Hint{G.V{3n}, G.V{1n}, G.V{7n}}],
    G.M{G.V{1n}, G.V{3n}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.M{G.V{3n}, G.V{7n}}}, G.M{G.V{4n}, G.V{6n}}},
    (A.down(Nat.add(top, Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body)), eq),
    (A.up(Nat.add(body, rest), half, sum), (ts, Unit{}))), {==})
  Inr{Inr{Inr{high(M.piece(ahead, center, body, rest, top, end, h), q, y, z,
    on_outer(ahead, center, half, body, h, end, corner, t, q, room, fits, ts, %Equal.sym(Nat, Nat.add(body, t), a, A.equal(Nat.add(body, t), a, at)) : R.Off(ahead, center, _, q)
      off),
    A.le([z, y, t, h, top, end, body, half, corner, a, b, Nat.sub(body, b)], [A.Hint{G.L{1n}, G.A{G.V{4n}, G.M{G.V{2n}, G.V{5n}}}, G.A{G.M{G.V{2n}, G.V{3n}}, G.V{0n}}},
      A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{7n}, G.V{7n}}}, G.M{G.V{8n}, G.V{6n}}}, G.A{G.V{4n}, G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}}},
      A.Hint{G.V{3n}, G.A{G.V{6n}, G.V{2n}}, G.V{9n}}, A.Hint{G.V{5n}, G.V{9n}, G.A{G.V{6n}, G.V{2n}}}, A.Hint{G.V{11n}, G.A{G.V{3n}, G.V{5n}}, G.V{8n}},
      A.Hint{G.V{8n}, G.A{G.V{10n}, G.V{11n}}, G.V{6n}}, A.Hint{G.A{G.V{3n}, G.V{5n}}, G.V{6n}, G.A{G.V{10n}, G.V{11n}}},
      A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.M{G.V{3n}, G.A{G.V{9n}, G.V{10n}}}, G.M{G.V{5n}, G.V{10n}}}},
      G.A{G.A{G.M{G.V{3n}, G.A{G.V{7n}, G.V{7n}}}, G.M{G.V{5n}, G.V{9n}}}, G.M{G.V{8n}, G.V{10n}}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n},
      (A.down(Nat.add(Nat.mul(t, h), z), Nat.add(top, Nat.mul(t, end)), R.end_is(top, t, end, h, above)),
      (A.down(Nat.add(top, Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body)), eq),
      (A.up(Nat.add(body, t), a, at), (A.down(Nat.add(body, t), a, at), (rise, (A.up(Nat.add(b, Nat.sub(body, b)), body, Q.gap(b, body, bs)),
      (A.down(Nat.add(b, Nat.sub(body, b)), body, Q.gap(b, body, bs)), (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))),
      Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)), out), Unit{})))))))), {==}))}}}

def later(+a: Nat, +b: Nat, no: F.No(Nat.is_le(a, b))) -> F.Le(b, a):
  A.trans(b, 1n+b, a, A.le([b], Nil{}, G.V{0n}, G.A{G.L{1n}, G.V{0n}}, 0n, G.L{1n}, Unit{}, {==}), A.less(a, b, no))

# Closer to the way than to the side of the tile that it's near.
def carry.out(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, half), +bs: F.Le(b, body), +off: R.Off(ahead, center, a, q), +ba: F.Le(b, a)) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, Q.quarter(half, h, end, beside, corner, a, b)):
  +y = Q.quarter(half, h, end, beside, corner, a, b)
  +out = Q.out(half, h, end, beside, corner, a, b, ba, as)
  F.cases(Lines(ahead, center, half, body, h, end, beside, corner, q, y), corner, Nat.add(h, end),
    +low => by_middle(ahead, center, half, body, h, end, beside, corner, a, b, q, y, room, as, off, ba, low, out),
    +no => (F.cases(Lines(ahead, center, half, body, h, end, beside, corner, q, y), a, body,
      +near => by_corner(ahead, center, half, body, h, end, beside, corner, a, q, y, room, fits, near, off,
        A.le([h, half, a, corner, y, b, end, Nat.sub(a, b)], [A.Hint{G.L{1n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{2n}, G.V{5n}}}, G.M{G.V{6n}, G.V{5n}}}},
          G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{6n}, G.V{2n}}}, G.M{G.V{3n}, G.V{5n}}}}, A.Hint{G.V{7n}, G.A{G.V{0n}, G.V{6n}}, G.V{3n}},
          A.Hint{G.V{3n}, G.A{G.V{5n}, G.V{7n}}, G.V{2n}}, A.Hint{G.A{G.V{0n}, G.V{6n}}, G.V{2n}, G.A{G.V{5n}, G.V{7n}}}],
          G.A{G.V{4n}, G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.L{0n},
          (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(a, b)), Nat.mul(end, b))), Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(end, a)), Nat.mul(corner, b)),
          out), (later(corner, Nat.add(h, end), no), (A.up(Nat.add(b, Nat.sub(a, b)), a, Q.gap(b, a, ba)),
          (A.down(Nat.add(b, Nat.sub(a, b)), a, Q.gap(b, a, ba)), Unit{})))), {==})),
      +far => by_outer(ahead, center, half, body, h, end, beside, corner, a, b, q, y, room, fits, as, later(a, body, far), bs, off, later(corner, Nat.add(h, end), no), out))))

def carry.beside(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, half), +bs: F.Le(b, body), +off: R.Off(ahead, center, a, q), +ab: F.Le(a, b)) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, Q.quarter(half, h, end, beside, corner, a, b)):
  +y = Q.quarter(half, h, end, beside, corner, a, b)
  +out = Q.beside(half, h, end, beside, corner, a, b, ab, A.trans(b, body, half, bs, fits))
  +near = A.trans(a, b, body, ab, bs)
  F.cases(Lines(ahead, center, half, body, h, end, beside, corner, q, y), h, beside,
    +rise => by_inner(ahead, center, half, body, h, end, beside, corner, a, b, q, y, room, fits, near, bs, off, rise, out),
    +no => by_corner(ahead, center, half, body, h, end, beside, corner, a, q, y, room, fits, near, off,
      A.le([h, half, a, corner, y, b, beside, Nat.sub(b, a)], [A.Hint{G.L{1n}, G.A{G.V{4n}, G.A{G.M{G.V{0n}, G.A{G.V{5n}, G.V{2n}}}, G.M{G.V{6n}, G.V{2n}}}},
        G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{6n}, G.V{5n}}}, G.M{G.V{3n}, G.V{2n}}}}, A.Hint{G.V{7n}, G.V{6n}, G.V{0n}},
        A.Hint{G.V{0n}, G.A{G.V{2n}, G.V{7n}}, G.V{5n}}, A.Hint{G.V{6n}, G.V{5n}, G.A{G.V{2n}, G.V{7n}}}], G.A{G.V{4n}, G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}}},
        G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.L{0n}, (A.up(Nat.add(y, Nat.add(Nat.mul(h, Nat.add(b, a)), Nat.mul(beside, a))),
        Nat.add(Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, b)), Nat.mul(corner, a)), out),
        (later(h, beside, no), (A.up(Nat.add(a, Nat.sub(b, a)), b, Q.gap(a, b, ab)), (A.down(Nat.add(a, Nat.sub(b, a)), b, Q.gap(a, b, ab)), Unit{})))), {==})))

def carry(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +a: Nat, +b: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), +as: F.Le(a, half), +bs: F.Le(b, body), +off: R.Off(ahead, center, a, q)) ->
    Lines(ahead, center, half, body, h, end, beside, corner, q, Q.quarter(half, h, end, beside, corner, a, b)):
  F.cases(Lines(ahead, center, half, body, h, end, beside, corner, q, Q.quarter(half, h, end, beside, corner, a, b)), b, a,
    +ba => carry.out(ahead, center, half, body, h, end, beside, corner, a, b, q, room, fits, as, bs, off, ba),
    +no => carry.beside(ahead, center, half, body, h, end, beside, corner, a, b, q, room, fits, as, bs, off, later(b, a, no)))

# ---------------- Every place on a line is a place on the floor ----------------

# A place on this quarter under the body, `a` and `b` steps from the center, that is `z` high.
def Spot(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat, +z: Nat) -> Data:
  F.Some(Nat, a => F.Some(Nat, b => F.Both(F.Le(a, half), F.Both(F.Le(b, body),
    F.Both(F.Same(Q.quarter(half, h, end, beside, corner, a, b), z), R.Off(ahead, center, a, q))))))

def same_height(+r: S.Patch, +q: Nat, +z: Nat, on: R.On(r, q, z)) -> F.Same(H.surface(r, q), z):
  (_, same) = on
  same

def spot_middle.on(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), away: R.Away(ahead, center, 0n, half, q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.middle(ahead, center, half, h, end), q)):
  (+a, (+as, +off)) = away
  +r = M.middle(ahead, center, half, h, end)
  +top = M.level(half, h)
  +z = M.after_steps(top, a, end, h)
  +y = Q.quarter(half, h, end, beside, corner, a, 0n)
  (a, (0n, (as, (A.le([body], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), (
    A.same([H.surface(r, q), y, z, a, h, half, end, corner], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.M{G.V{3n}, G.V{4n}}, G.V{2n}}, G.A{G.M{G.V{4n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{3n}, G.V{6n}}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{4n}, G.A{G.V{3n}, G.L{0n}}}, G.M{G.V{6n}, G.L{0n}}}},
      G.A{G.A{G.M{G.V{4n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{3n}}}, G.M{G.V{7n}, G.L{0n}}}}], G.V{1n}, G.V{0n}, 0n,
      (same_height(r, q, z, on_middle(ahead, center, half, h, end, a, q, room, as, off)),
      (R.end_is(top, a, end, h, A.le([h, half, a, end], [A.Hint{G.V{0n}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.V{0n}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.A{G.M{G.V{0n}, G.V{1n}}, G.M{G.V{2n}, G.V{3n}}}, (as, Unit{}), {==})),
      (Q.out(half, h, end, beside, corner, a, 0n, A.le([a], Nil{}, G.L{0n}, G.V{0n}, 0n, G.V{0n}, Unit{}, {==}), as), Unit{}))), {==}), off)))))

def spot_corner.on(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), away: R.Away(ahead, center, 0n, body, q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h)), q)):
  (+a, (+as, +off)) = away
  +top = M.level(half, h)
  +r = M.piece(ahead, center, 0n, body, top, corner, Nat.add(h, h))
  +z = M.after_steps(top, a, corner, Nat.add(h, h))
  +y = Q.quarter(half, h, end, beside, corner, a, a)
  +less = A.trans(a, body, half, as, fits)
  (a, (a, (less, (as, (
    A.same([H.surface(r, q), y, z, a, h, half, corner, end], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}, G.V{2n}}, G.A{G.M{G.V{4n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{3n}, G.V{6n}}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{4n}, G.A{G.V{3n}, G.V{3n}}}, G.M{G.V{7n}, G.V{3n}}}},
      G.A{G.A{G.M{G.V{4n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{7n}, G.V{3n}}}, G.M{G.V{6n}, G.V{3n}}}}], G.V{1n}, G.V{0n}, 0n,
      (same_height(r, q, z, on_corner(ahead, center, half, body, h, corner, a, q, room, fits, as, off)),
      (R.end_is(top, a, corner, Nat.add(h, h), A.le([h, half, a, corner], [A.Hint{G.M{G.L{2n}, G.V{0n}}, G.V{2n}, G.V{1n}}], G.M{G.V{2n}, G.A{G.V{0n}, G.V{0n}}},
      G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.M{G.V{2n}, G.V{3n}}}, 0n, G.M{G.V{2n}, G.V{3n}}, (less, Unit{}), {==})),
      (Q.out(half, h, end, beside, corner, a, a, A.refl(a), less), Unit{}))), {==}), off)))))

def spot_inner.on(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), away: R.Away(ahead, center, 0n, body, q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside)), q)):
  (+a, (+as, +off)) = away
  +top = inner(half, body, h, beside)
  +eq = inner_is(half, body, h, beside, fits)
  +r = M.piece(ahead, center, 0n, body, top, corner, Nat.add(h, beside))
  +z = M.after_steps(top, a, corner, Nat.add(h, beside))
  +y = Q.quarter(half, h, end, beside, corner, a, body)
  +above = A.le([top, a, corner, h, beside, body, half], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{6n}, G.V{6n}}}, G.M{G.V{4n}, G.V{5n}}},
    G.A{G.V{0n}, G.M{G.V{3n}, G.V{5n}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.V{5n}, G.V{6n}}, A.Hint{G.A{G.V{3n}, G.V{4n}}, G.V{1n}, G.V{5n}}],
    G.M{G.V{1n}, G.A{G.V{3n}, G.V{4n}}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.M{G.V{1n}, G.V{2n}},
    (A.down(Nat.add(top, Nat.mul(h, body)), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(beside, body)), eq), (fits, (as, Unit{}))), {==})
  (a, (body, (A.trans(a, body, half, as, fits), (A.refl(body), (
    A.same([H.surface(r, q), y, z, a, h, beside, top, corner, body, half], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{4n}, G.V{5n}}}, G.V{2n}}, G.A{G.V{6n}, G.M{G.V{3n}, G.V{7n}}}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.V{6n}, G.M{G.V{4n}, G.V{8n}}}, G.A{G.M{G.V{4n}, G.A{G.V{9n}, G.V{9n}}}, G.M{G.V{5n}, G.V{8n}}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{4n}, G.A{G.V{8n}, G.V{3n}}}, G.M{G.V{5n}, G.V{3n}}}},
      G.A{G.A{G.M{G.V{4n}, G.A{G.V{9n}, G.V{9n}}}, G.M{G.V{5n}, G.V{8n}}}, G.M{G.V{7n}, G.V{3n}}}}], G.V{1n}, G.V{0n}, 0n,
      (same_height(r, q, z, on_inner(ahead, center, half, body, h, beside, corner, a, q, room, fits, as, off)),
      (R.end_is(top, a, corner, Nat.add(h, beside), above), (eq, (Q.beside(half, h, end, beside, corner, a, body, as, fits), Unit{})))), {==}), off)))))

def spot_outer.on(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), away: R.Away(ahead, center, body, Nat.sub(half, body), q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, body, Nat.sub(half, body), outer(half, body, h, corner), end, h), q)):
  (+t, (+ts, +off)) = away
  +a = Nat.add(body, t)
  +rest = Nat.sub(half, body)
  +sum = Q.gap(body, half, fits)
  +top = outer(half, body, h, corner)
  +eq = outer_is(half, body, h, corner, fits)
  +r = M.piece(ahead, center, body, rest, top, end, h)
  +z = M.after_steps(top, t, end, h)
  +y = Q.quarter(half, h, end, beside, corner, a, body)
  +as = A.le([half, body, t, rest], [A.Hint{G.L{1n}, G.V{2n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{3n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
    (ts, (A.up(Nat.add(body, rest), half, sum), Unit{})), {==})
  +above = A.le([top, t, end, h, body, half, corner, rest], [A.Hint{G.L{1n}, G.A{G.M{G.V{3n}, G.A{G.V{5n}, G.V{5n}}}, G.M{G.V{6n}, G.V{4n}}},
    G.A{G.V{0n}, G.M{G.V{3n}, G.A{G.V{4n}, G.V{4n}}}}}, A.Hint{G.M{G.L{2n}, G.V{3n}}, G.A{G.V{4n}, G.V{7n}}, G.V{5n}}, A.Hint{G.V{3n}, G.V{1n}, G.V{7n}}],
    G.M{G.V{1n}, G.V{3n}}, G.A{G.V{0n}, G.M{G.V{1n}, G.V{2n}}}, 0n, G.A{G.A{G.M{G.V{1n}, G.V{2n}}, G.M{G.V{3n}, G.V{7n}}}, G.M{G.V{4n}, G.V{6n}}},
    (A.down(Nat.add(top, Nat.mul(h, Nat.add(body, body))), Nat.add(Nat.mul(h, Nat.add(half, half)), Nat.mul(corner, body)), eq),
    (A.up(Nat.add(body, rest), half, sum), (ts, Unit{}))), {==})
  (a, (body, (as, (A.refl(body), (
    A.same([H.surface(r, q), y, z, t, h, top, end, body, half, corner], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.M{G.V{3n}, G.V{4n}}, G.V{2n}}, G.A{G.V{5n}, G.M{G.V{3n}, G.V{6n}}}},
      A.Even{G.L{0n}, G.L{1n}, G.A{G.V{5n}, G.M{G.V{4n}, G.A{G.V{7n}, G.V{7n}}}}, G.A{G.M{G.V{4n}, G.A{G.V{8n}, G.V{8n}}}, G.M{G.V{9n}, G.V{7n}}}},
      A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.A{G.M{G.V{4n}, G.A{G.A{G.V{7n}, G.V{3n}}, G.V{7n}}}, G.M{G.V{6n}, G.V{7n}}}},
      G.A{G.A{G.M{G.V{4n}, G.A{G.V{8n}, G.V{8n}}}, G.M{G.V{6n}, G.A{G.V{7n}, G.V{3n}}}}, G.M{G.V{9n}, G.V{7n}}}}], G.V{1n}, G.V{0n}, 0n,
      (same_height(r, q, z, on_outer(ahead, center, half, body, h, end, corner, t, q, room, fits, ts, off)),
      (R.end_is(top, t, end, h, above), (eq, (Q.out(half, h, end, beside, corner, a, body, A.more(body, t), as), Unit{})))), {==}), off)))))

def spot_middle(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), on: R.HOn(M.middle(ahead, center, half, h, end), q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.middle(ahead, center, half, h, end), q)):
  spot_middle.on(ahead, center, half, body, h, end, beside, corner, q, room, R.strip_on(ahead, center, 0n, half, M.level(half, h), end, h, q, room, on))

# The same for the three pieces of `M.quarter`, one after the other.
def spot_quarter.first(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), on: R.HOn(M.piece(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h)), q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h)), q)):
  spot_corner.on(ahead, center, half, body, h, end, beside, corner, q, room, fits,
    R.strip_on(ahead, center, 0n, body, M.level(half, h), corner, Nat.add(h, h), q, A.trans(body, half, center, fits, room), on))

def spot_quarter.second(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), on: R.HOn(M.piece(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside)), q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside)), q)):
  spot_inner.on(ahead, center, half, body, h, end, beside, corner, q, room, fits,
    R.strip_on(ahead, center, 0n, body, inner(half, body, h, beside), corner, Nat.add(h, beside), q, A.trans(body, half, center, fits, room), on))

def spot_quarter.third(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat, +q: Nat,
    +room: F.Le(half, center), +fits: F.Le(body, half), on: R.HOn(M.piece(ahead, center, body, Nat.sub(half, body), outer(half, body, h, corner), end, h), q)) ->
    Spot(ahead, center, half, body, h, end, beside, corner, q, H.surface(M.piece(ahead, center, body, Nat.sub(half, body), outer(half, body, h, corner), end, h), q)):
  +rest = Nat.sub(half, body)
  spot_outer.on(ahead, center, half, body, h, end, beside, corner, q, room, fits,
    R.strip_on(ahead, center, body, rest, outer(half, body, h, corner), end, h, q,
      A.le([center, body, rest, half], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (A.up(Nat.add(body, rest), half, Q.gap(body, half, fits)), (room, Unit{})), {==}), on))
