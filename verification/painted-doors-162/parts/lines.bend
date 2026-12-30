import Base
import ../../highest-support-162/order.bend as O
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/numbers.bend as N
import ../../painted-map-162/parts/at.bend as Q
import ./bits.bend as B

# Where the edge of a door is, seen from a body on its way from tile `a` of row `b` to the next
# one. The way runs along the row. `line` and `row` count tiles too, and a tile is `half + half`.

def by_no.on(+a: Nat, +b: Nat, c: F.One(F.Le(a, b), F.No(Nat.is_le(a, b))), f: B.Lt(b, a) -> Empty) -> F.Le(a, b):
  match c:
    case Inl{yes}:
      yes
    case Inr{+no}:
      Empty.absurd(F.Le(a, b), f(B.more(a, b, no)))

# It's at most that when more is impossible.
def by_no(+a: Nat, +b: Nat, f: B.Lt(b, a) -> Empty) -> F.Le(a, b):
  by_no.on(a, b, F.order(a, b), f)

def along(+a: Nat, +half: Nat, +g: Nat) -> Nat:
  Nat.add(Nat.mul(a, Nat.add(half, half)), Nat.add(half, g))

def middle(+b: Nat, +half: Nat) -> Nat:
  Nat.add(Nat.mul(b, Nat.add(half, half)), half)

# The body meets a frame across the way at this line, on a move from `g` to `h`.
def Meets(+line: Nat, +a: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +h: Nat) -> Data:
  F.Both(B.Lt(Nat.sub(Nat.mul(line, Nat.add(half, half)), thick), Nat.add(along(a, half, h), body)),
    B.Lt(along(a, half, g), Nat.add(Nat.add(Nat.mul(line, Nat.add(half, half)), thick), body)))

# The part of it from `from` to `to` in this row is beside the middle of the way.
def Beside(+row: Nat, +b: Nat, +half: Nat, +body: Nat, +from: Nat, +to: Nat) -> Data:
  F.Both(B.Lt(Nat.add(Nat.mul(row, Nat.add(half, half)), from), Nat.add(middle(b, half), body)),
    B.Lt(middle(b, half), Nat.add(Nat.add(Nat.mul(row, Nat.add(half, half)), to), body)))

# A frame along the way is met.
def Crosses(+line: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat) -> Data:
  F.Both(B.Lt(Nat.sub(Nat.mul(line, Nat.add(half, half)), thick), Nat.add(middle(b, half), body)),
    B.Lt(middle(b, half), Nat.add(Nat.add(Nat.mul(line, Nat.add(half, half)), thick), body)))

def held(+x: Nat, +thick: Nat) -> F.Le(x, Nat.add(thick, Nat.sub(x, thick))):
  F.yes(Nat.is_le(x, Nat.add(thick, Nat.sub(x, thick))), N.refill(x, thick))

# ---------------- Which line, and which row ----------------

def line_low(+line: Nat, +a: Nat, +half: Nat, +body: Nat, +thick: Nat, +h: Nat, +room: F.Le(Nat.add(body, thick), half), +on: F.Le(h, Nat.add(half, half)),
    +one: B.Lt(Nat.sub(Nat.mul(line, Nat.add(half, half)), thick), Nat.add(along(a, half, h), body))) -> F.Le(line, 1n+a):
  +x = Nat.mul(line, Nat.add(half, half))
  +low = Nat.sub(x, thick)
  by_no(line, 1n+a, +more => A.le([line, half, thick, low, a, h, body], [A.Hint{G.L{1n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{2n}, G.V{3n}}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.A{G.A{G.M{G.V{4n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{1n}, G.V{5n}}}, G.V{6n}}},
    A.Hint{G.L{1n}, G.A{G.V{6n}, G.V{2n}}, G.V{1n}}, A.Hint{G.L{1n}, G.V{5n}, G.A{G.V{1n}, G.V{1n}}},
    A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.A{G.L{1n}, G.V{4n}}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (held(x, thick), (one, (room, (on, (more, Unit{}))))),
    {==}))

def line_high(+line: Nat, +a: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +room: F.Le(Nat.add(body, thick), half),
    +other: B.Lt(along(a, half, g), Nat.add(Nat.add(Nat.mul(line, Nat.add(half, half)), thick), body))) -> F.Le(1n+a, line):
  by_no(1n+a, line, +more => A.le([a, half, g, line, thick, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{1n}, G.V{2n}}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}, G.V{4n}}, G.V{5n}}}, A.Hint{G.L{1n}, G.A{G.V{5n}, G.V{4n}}, G.V{1n}},
    A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{3n}}, G.A{G.L{1n}, G.V{0n}}}], G.L{1n}, G.L{0n}, 0n, G.V{2n}, (other, (room, (more, Unit{}))), {==}))

def same_line(+line: Nat, +a: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +h: Nat, +room: F.Le(Nat.add(body, thick), half), +on: F.Le(h, Nat.add(half, half)),
    meets: Meets(line, a, half, body, thick, g, h)) -> F.Same(line, 1n+a):
  (+one, +other) = meets
  A.both(line, 1n+a, line_low(line, a, half, body, thick, h, room, on, one), line_high(line, a, half, body, thick, g, room, other))

def same_row(+row: Nat, +b: Nat, +half: Nat, +body: Nat, +from: Nat, +to: Nat, +fits: F.Le(body, half), +short: F.Le(to, Nat.add(half, half)), beside: Beside(row, b, half, body, from, to)) -> F.Same(row, b):
  (+one, +other) = beside
  A.both(row, b, by_no(row, b, +more => A.le([row, half, from, b, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}},
    G.A{G.A{G.M{G.V{3n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{1n}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{3n}}, G.V{0n}}],
    G.L{1n}, G.L{0n}, 0n, G.V{2n}, (one, (fits, (more, Unit{}))), {==})),
    by_no(b, row, +more => A.le([b, half, row, to, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}},
      G.A{G.A{G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}, G.V{3n}}, G.V{4n}}}, A.Hint{G.L{1n}, G.V{4n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{1n}, G.V{1n}}},
      A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (other, (fits, (short, (more, Unit{})))), {==})))

# No body on the middle of its row meets a frame that stands along the way.
def no_cross(+line: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +room: F.Le(Nat.add(body, thick), half), crosses: Crosses(line, b, half, body, thick)) -> Empty:
  (+one, +other) = crosses
  +x = Nat.mul(line, Nat.add(half, half))
  +low = Nat.sub(x, thick)
  +up = by_no(line, b, +more => A.le([line, half, thick, low, b, body], [A.Hint{G.L{1n}, G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{2n}, G.V{3n}}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.A{G.A{G.M{G.V{4n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, G.V{5n}}}, A.Hint{G.L{1n}, G.A{G.V{5n}, G.V{2n}}, G.V{1n}},
    A.Hint{G.M{G.L{2n}, G.V{1n}}, G.A{G.L{1n}, G.V{4n}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (held(x, thick), (one, (room, (more, Unit{})))), {==}))
  A.le([b, half, line, thick, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}},
    G.A{G.A{G.M{G.V{2n}, G.A{G.V{1n}, G.V{1n}}}, G.V{3n}}, G.V{4n}}}, A.Hint{G.L{1n}, G.A{G.V{4n}, G.V{3n}}, G.V{1n}}, A.Hint{G.M{G.L{2n}, G.V{1n}}, G.V{2n}, G.V{0n}}],
    G.L{1n}, G.L{0n}, 0n, G.L{0n}, (other, (room, (up, Unit{}))), {==})

# ---------------- In the frame ----------------

# On a move from `g` to `h` the body gets into the frame. A frame and a body reach `r` together.
def InFrame(+half: Nat, +r: Nat, +g: Nat, +h: Nat) -> Data:
  F.Both(B.Lt(half, Nat.add(h, r)), B.Lt(g, Nat.add(half, r)))

def in_frame(+a: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +h: Nat, meets: Meets(1n+a, a, half, body, thick, g, h)) -> InFrame(half, Nat.add(body, thick), g, h):
  (+one, +other) = meets
  +x = Nat.mul(1n+a, Nat.add(half, half))
  +low = Nat.sub(x, thick)
  (A.le([h, body, thick, half, a, low], [A.Hint{G.L{1n}, G.M{G.A{G.L{1n}, G.V{4n}}, G.A{G.V{3n}, G.V{3n}}}, G.A{G.V{2n}, G.V{5n}}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{5n}}, G.A{G.A{G.M{G.V{4n}, G.A{G.V{3n}, G.V{3n}}}, G.A{G.V{3n}, G.V{0n}}}, G.V{1n}}}], G.A{G.L{1n}, G.V{3n}},
    G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.L{0n}, (held(x, thick), (one, Unit{})), {==}),
    A.le([half, body, thick, g, a], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{4n}, G.A{G.V{0n}, G.V{0n}}}, G.A{G.V{0n}, G.V{3n}}}},
      G.A{G.A{G.M{G.A{G.L{1n}, G.V{4n}}, G.A{G.V{0n}, G.V{0n}}}, G.V{2n}}, G.V{1n}}}], G.A{G.L{1n}, G.V{3n}}, G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.L{0n},
      (other, Unit{}), {==}))

def meets(+a: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +h: Nat, +room: F.Le(Nat.add(body, thick), half), in: InFrame(half, Nat.add(body, thick), g, h)) -> Meets(1n+a, a, half, body, thick, g, h):
  (+one, +other) = in
  +x = Nat.mul(1n+a, Nat.add(half, half))
  +low = Nat.sub(x, thick)
  +gap = Q.gap(thick, x, A.le([a, half, thick, body], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{1n}}], G.V{2n}, G.M{G.A{G.L{1n}, G.V{0n}}, G.A{G.V{1n}, G.V{1n}}}, 0n,
    G.A{G.A{G.V{1n}, G.V{3n}}, G.M{G.M{G.L{2n}, G.V{0n}}, G.V{1n}}}, (room, Unit{}), {==}))
  (A.le([a, half, h, body, low, thick], [A.Hint{G.L{1n}, G.A{G.V{5n}, G.V{4n}}, G.M{G.A{G.L{1n}, G.V{0n}}, G.A{G.V{1n}, G.V{1n}}}},
    A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{2n}, G.A{G.V{3n}, G.V{5n}}}}], G.A{G.L{1n}, G.V{4n}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{1n}, G.V{2n}}}, G.V{3n}}, 0n, G.L{0n},
    (A.up(Nat.add(thick, low), Nat.mul(Nat.add(1n, a), Nat.add(half, half)), gap), (one, Unit{})), {==}),
    A.le([a, half, thick, body, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{4n}}, G.A{G.V{1n}, G.A{G.V{3n}, G.V{2n}}}}],
      G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.V{1n}, G.V{4n}}}}, G.A{G.A{G.M{G.A{G.L{1n}, G.V{0n}}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}, G.V{3n}}, 0n,
      G.L{0n}, (other, Unit{}), {==}))

# ---------------- Posts and the opening between them ----------------

def post(+half: Nat, +wide: Nat) -> Nat:
  Nat.sub(half, wide)

def post_short(+half: Nat, +wide: Nat) -> F.Le(post(half, wide), half):
  F.yes(Nat.is_le(post(half, wide), half), O.sub_le(half, wide))

def far_end(+half: Nat, +wide: Nat) -> F.Same(Nat.add(post(half, wide), Nat.sub(Nat.add(half, half), post(half, wide))), Nat.add(half, half)):
  +p = post(half, wide)
  Q.gap(p, Nat.add(half, half), A.le([half, p], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.V{0n}, (post_short(half, wide), Unit{}), {==}))

def post_room.on(+half: Nat, +body: Nat, +wide: Nat, +fits: F.Le(body, half), +narrow: F.Le(body, wide), c: Or({Nat.sub(half, wide) == 0n : Nat}, {Nat.add(wide, Nat.sub(half, wide)) == half : Nat})) -> F.Le(Nat.add(post(half, wide), body), half):
  match c:
    case Inl{none}:
      %Equal.sym(Nat, Nat.sub(half, wide), 0n, none) : F.Le(Nat.add(_, body), half)
      fits
    case Inr{rest}:
      +p = post(half, wide)
      +same = A.is_same(Nat.add(wide, p), half, rest)
      A.le([half, p, body, wide], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{1n}}, G.V{0n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{3n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (A.up(Nat.add(wide, p), half, same), (narrow, Unit{})), {==})

# A body no wider than the doorway has room between the posts.
def post_room(+half: Nat, +body: Nat, +wide: Nat, +fits: F.Le(body, half), +narrow: F.Le(body, wide)) -> F.Le(Nat.add(post(half, wide), body), half):
  post_room.on(half, body, wide, fits, narrow, N.rest_or_none(half, wide))

def west_post(+b: Nat, +half: Nat, +body: Nat, +wide: Nat, +fits: F.Le(body, half), +narrow: F.Le(body, wide), beside: Beside(b, b, half, body, 0n, post(half, wide))) -> Empty:
  (_, +other) = beside
  +p = post(half, wide)
  A.le([b, half, p, body], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}, G.V{3n}}}, A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.V{1n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
    (other, (post_room(half, body, wide, fits, narrow), Unit{})), {==})

def east_post(+b: Nat, +half: Nat, +body: Nat, +wide: Nat, +fits: F.Le(body, half), +narrow: F.Le(body, wide), beside: Beside(b, b, half, body, Nat.sub(Nat.add(half, half), post(half, wide)), Nat.add(half, half))) -> Empty:
  (+one, _) = beside
  +p = post(half, wide)
  +far = Nat.sub(Nat.add(half, half), p)
  A.le([b, half, far, body, p], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, G.V{3n}}}, A.Hint{G.L{1n}, G.A{G.V{4n}, G.V{3n}}, G.V{1n}},
    A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{1n}}, G.A{G.V{4n}, G.V{2n}}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
    (one, (post_room(half, body, wide, fits, narrow), (A.down(Nat.add(p, far), Nat.add(half, half), far_end(half, wide)), Unit{}))), {==})

# A wider one meets a post, and every body the part between them.
def meets_post(+b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thin: F.Le(1n, body), +wider: B.Lt(wide, body)) -> Beside(b, b, half, body, 0n, post(half, wide)):
  +p = post(half, wide)
  +back = F.yes(Nat.is_le(half, Nat.add(wide, p)), N.refill(half, wide))
  (A.le([b, half, body], [A.Hint{G.L{1n}, G.L{1n}, G.V{2n}}], G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.L{0n}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, G.V{2n}}, 0n, G.V{1n}, (thin, Unit{}), {==}),
    A.le([b, half, p, body, wide], [A.Hint{G.L{1n}, G.V{1n}, G.A{G.V{4n}, G.V{2n}}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{4n}}, G.V{3n}}],
      G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}, G.V{3n}}, 0n, G.L{0n},
      (back, (wider, Unit{})), {==}))

def meets_bar(+b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thin: F.Le(1n, body)) -> Beside(b, b, half, body, post(half, wide), Nat.sub(Nat.add(half, half), post(half, wide))):
  +p = post(half, wide)
  +far = Nat.sub(Nat.add(half, half), p)
  (A.le([b, half, body, p], [A.Hint{G.L{1n}, G.L{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{1n}}], G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{3n}}},
    G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}, G.V{2n}}, 0n, G.L{0n}, (thin, (post_short(half, wide), Unit{})), {==}),
    A.le([b, half, far, body, p], [A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}, A.Hint{G.L{1n}, G.V{4n}, G.V{1n}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{1n}}, G.A{G.V{4n}, G.V{2n}}}],
      G.A{G.L{1n}, G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{1n}}}, G.A{G.A{G.M{G.V{0n}, G.A{G.V{1n}, G.V{1n}}}, G.V{2n}}, G.V{3n}}, 0n, G.L{0n},
      (thin, (post_short(half, wide), (A.down(Nat.add(p, far), Nat.add(half, half), far_end(half, wide)), Unit{}))), {==}))

def far_short(+half: Nat, +wide: Nat) -> F.Le(Nat.sub(Nat.add(half, half), post(half, wide)), Nat.add(half, half)):
  F.yes(Nat.is_le(Nat.sub(Nat.add(half, half), post(half, wide)), Nat.add(half, half)), O.sub_le(Nat.add(half, half), post(half, wide)))
