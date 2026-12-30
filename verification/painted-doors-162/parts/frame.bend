import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/under.bend as U
import ../../painted-map-162/parts/at.bend as Q
import ../../painted-map-162/parts/jump.bend as J
import ../subject.bend as D
import ./bits.bend as B
import ./lines.bend as E
import ./blocks.bend as K
import ./moves.bend as S

# One frame against one move of the body on the way from tile `a` of row `b` to the next one.

# ---------------- A frame as its three sections ----------------

# The heights are those of the door's own tile, of the highest floor joined, of the doorway and
# of the frame.
def frame(+south: Bool, +corner: P.Spot, +half: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +top: Nat) -> List<&2, D.Block>:
  +tile = Nat.add(half, half)
  +post = Nat.sub(half, wide)
  +low = Nat.mul(base, tile)
  +high = Nat.mul(Nat.add(base, top), tile)
  D.join(D.section(south, corner, thick, 0n, post, low, high), D.join(D.section(south, corner, thick, Nat.sub(tile, post), tile, low, high),
    D.section(south, corner, thick, post, Nat.sub(tile, post), Nat.mul(Nat.add(joined, room), tile), high)))

def two_no(+a: Bool, +b: Bool, both: F.Yes(a) -> F.Yes(b) -> Empty, c: F.One(F.Yes(a), F.No(a)), d: F.One(F.Yes(b), F.No(b))) -> F.One(F.No(a), F.No(b)):
  match c d:
    case Inr{no} _:
      Inl{no}
    case Inl{_} Inr{no}:
      Inr{no}
    case Inl{one} Inl{other}:
      Empty.absurd(F.One(F.No(a), F.No(b)), both(one, other))

# If two lists together aren't missed, one of them isn't.
def one_hit(+xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat, +no: F.No(D.misses_all(D.join(xs, ys), from, to, body, feet, head))) ->
    F.One(F.No(D.misses_all(xs, from, to, body, feet, head)), F.No(D.misses_all(ys, from, to, body, feet, head))):
  +one = D.misses_all(xs, from, to, body, feet, head)
  +other = D.misses_all(ys, from, to, body, feet, head)
  two_no(one, other, a => b => B.clash(D.misses_all(D.join(xs, ys), from, to, body, feet, head), S.missed_both(xs, ys, from, to, body, feet, head, a, b), no), F.either(one), F.either(other))

# Goes on with the section that is hit.
def three_hit(-goal: Data, +xs: List<&2, D.Block>, +ys: List<&2, D.Block>, +zs: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat,
    c: F.One(F.No(D.misses_all(xs, from, to, body, feet, head)), F.No(D.misses_all(D.join(ys, zs), from, to, body, feet, head))),
    f: F.No(D.misses_all(xs, from, to, body, feet, head)) -> goal, g: F.No(D.misses_all(ys, from, to, body, feet, head)) -> goal, h: F.No(D.misses_all(zs, from, to, body, feet, head)) -> goal) -> goal:
  match c:
    case Inl{no}:
      f(no)
    case Inr{+no}:
      F.by(F.No(D.misses_all(ys, from, to, body, feet, head)), F.No(D.misses_all(zs, from, to, body, feet, head)), goal, one_hit(ys, zs, from, to, body, feet, head, no), g, h)

def by_section(-goal: Data, +south: Bool, +corner: P.Spot, +half: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +top: Nat, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat,
    +no: F.No(D.misses_all(frame(south, corner, half, wide, thick, base, joined, room, top), from, to, body, feet, head)),
    f: F.No(D.misses_all(D.section(south, corner, thick, 0n, E.post(half, wide), Nat.mul(base, Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half))), from, to, body, feet, head)) -> goal,
    g: F.No(D.misses_all(D.section(south, corner, thick, Nat.sub(Nat.add(half, half), E.post(half, wide)), Nat.add(half, half), Nat.mul(base, Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half))), from, to, body, feet, head)) -> goal,
    h: F.No(D.misses_all(D.section(south, corner, thick, E.post(half, wide), Nat.sub(Nat.add(half, half), E.post(half, wide)), Nat.mul(Nat.add(joined, room), Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half))), from, to, body, feet, head)) -> goal) -> goal:
  +tile = Nat.add(half, half)
  +post = Nat.sub(half, wide)
  +low = Nat.mul(base, tile)
  +high = Nat.mul(Nat.add(base, top), tile)
  +xs = D.section(south, corner, thick, 0n, post, low, high)
  +ys = D.section(south, corner, thick, Nat.sub(tile, post), tile, low, high)
  +zs = D.section(south, corner, thick, post, Nat.sub(tile, post), Nat.mul(Nat.add(joined, room), tile), high)
  three_hit(goal, xs, ys, zs, from, to, body, feet, head, one_hit(xs, D.join(ys, zs), from, to, body, feet, head, no), f, g, h)

# ---------------- Which doors can be hit ----------------

# The door is on the edge between the two tiles, on either side of it.
def On(x_axis: Bool, +a: Nat, +b: Nat, at: P.Spot, side: P.Side) -> Data:
  match x_axis at side:
    case True{} P.Spot{+u, +v} P.East{}:
      F.Both(F.Same(u, a), F.Same(v, b))
    case True{} P.Spot{+u, +v} P.West{}:
      F.Both(F.Same(u, 1n+a), F.Same(v, b))
    case False{} P.Spot{+u, +v} P.South{}:
      F.Both(F.Same(v, a), F.Same(u, b))
    case False{} P.Spot{+u, +v} P.North{}:
      F.Both(F.Same(v, 1n+a), F.Same(u, b))
    case _ _ _:
      Empty

def Flat(x_axis: Bool, south: Bool, corner: P.Spot, +thick: Nat, +from: Nat, +to: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat) -> Data:
  P.Spot{+x, +z} = corner
  K.Flat(x_axis, south, x, z, thick, from, to, c, d, m, body)

def on_line(+line: Nat, +row: Nat, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat, +room: F.Le(Nat.add(body, thick), half), +on: F.Le(h, Nat.add(half, half)), +short: F.Le(to, Nat.add(half, half)),
    both: F.Both(E.Meets(line, a, half, body, thick, g, h), E.Beside(row, b, half, body, from, to))) -> F.Both(F.Same(line, 1n+a), F.Same(row, b)):
  (one, other) = both
  (E.same_line(line, a, half, body, thick, g, h, room, on, one), E.same_row(row, b, half, body, from, to, B.left_le(body, thick, half, room), short, other))

def off_line(-goal: Data, +line: Nat, -x: Data, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +room: F.Le(Nat.add(body, thick), half), both: F.Both(x, E.Crosses(line, b, half, body, thick))) -> goal:
  (_, crosses) = both
  Empty.absurd(goal, E.no_cross(line, b, half, body, thick, room, crosses))

def flat_on(x_axis: Bool, +a: Nat, +b: Nat, at: P.Spot, side: P.Side, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat, +room: F.Le(Nat.add(body, thick), half), +on: F.Le(h, Nat.add(half, half)), +short: F.Le(to, Nat.add(half, half)),
    flat: Flat(x_axis, M.along_x(side), D.corner(at, side, Nat.add(half, half)), thick, from, to, E.along(a, half, g), E.along(a, half, h), E.middle(b, half), body)) -> On(x_axis, a, b, at, side):
  match x_axis at side:
    case True{} P.Spot{+u, +v} P.East{}:
      on_line(1n+u, v, a, b, half, body, thick, from, to, g, h, room, on, short, flat)
    case True{} P.Spot{+u, +v} P.West{}:
      on_line(u, v, a, b, half, body, thick, from, to, g, h, room, on, short, flat)
    case False{} P.Spot{+u, +v} P.South{}:
      on_line(1n+v, u, a, b, half, body, thick, from, to, g, h, room, on, short, flat)
    case False{} P.Spot{+u, +v} P.North{}:
      on_line(v, u, a, b, half, body, thick, from, to, g, h, room, on, short, flat)
    case True{} P.Spot{+u, +v} P.South{}:
      off_line(Empty, 1n+v, K.Share(Nat.add(Nat.mul(u, Nat.add(half, half)), from), Nat.add(Nat.mul(u, Nat.add(half, half)), to), E.along(a, half, g), E.along(a, half, h), body), b, half, body, thick, room, flat)
    case True{} P.Spot{+u, +v} P.North{}:
      off_line(Empty, v, K.Share(Nat.add(Nat.mul(u, Nat.add(half, half)), from), Nat.add(Nat.mul(u, Nat.add(half, half)), to), E.along(a, half, g), E.along(a, half, h), body), b, half, body, thick, room, flat)
    case False{} P.Spot{+u, +v} P.East{}:
      off_line(Empty, 1n+u, K.Share(Nat.add(Nat.mul(v, Nat.add(half, half)), from), Nat.add(Nat.mul(v, Nat.add(half, half)), to), E.along(a, half, g), E.along(a, half, h), body), b, half, body, thick, room, flat)
    case False{} P.Spot{+u, +v} P.West{}:
      off_line(Empty, u, K.Share(Nat.add(Nat.mul(v, Nat.add(half, half)), from), Nat.add(Nat.mul(v, Nat.add(half, half)), to), E.along(a, half, g), E.along(a, half, h), body), b, half, body, thick, room, flat)

def Hit(+x_axis: Bool, +south: Bool, +corner: P.Spot, +thick: Nat, +from: Nat, +to: Nat, +low: Nat, +top: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat, +feet: Nat, +head: Nat) -> Data:
  F.Both(B.Lt(low, top), F.Both(Flat(x_axis, south, corner, thick, from, to, c, d, m, body), K.Level(feet, head, low, top)))

def section_hit(+x_axis: Bool, +south: Bool, corner: P.Spot, +thick: Nat, +from: Nat, +to: Nat, +low: Nat, +top: Nat, +c: Nat, +d: Nat, +m: Nat, +body: Nat, +feet: Nat, +head: Nat,
    no: F.No(D.misses_all(D.section(south, corner, thick, from, to, low, top), U.spot(x_axis, c, m), U.spot(x_axis, d, m), body, feet, head))) ->
    Hit(x_axis, south, corner, thick, from, to, low, top, c, d, m, body, feet, head):
  match corner:
    case P.Spot{+x, +z}:
      K.section_hit(x_axis, south, x, z, thick, from, to, low, top, c, d, m, body, feet, head, no)

def flat_of(-less: Data, -flat: Data, -level: Data, hit: F.Both(less, F.Both(flat, level))) -> flat:
  (_, (one, _)) = hit
  one

# A frame that isn't missed stands between the two tiles.
def hit_on(+x_axis: Bool, +a: Nat, +b: Nat, +at: P.Spot, +side: P.Side, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +top: Nat, +g: Nat, +h: Nat, +feet: Nat, +head: Nat,
    +space: F.Le(Nat.add(body, thick), half), +on: F.Le(h, Nat.add(half, half)),
    +no: F.No(D.misses_all(frame(M.along_x(side), D.corner(at, side, Nat.add(half, half)), half, wide, thick, base, joined, room, top), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head))) ->
    On(x_axis, a, b, at, side):
  +w = Nat.add(half, half)
  +south = M.along_x(side)
  +corner = D.corner(at, side, w)
  +c = E.along(a, half, g)
  +d = E.along(a, half, h)
  +m = E.middle(b, half)
  +post = E.post(half, wide)
  +far = Nat.sub(w, post)
  +low = Nat.mul(base, w)
  +high = Nat.mul(Nat.add(base, top), w)
  +bar = Nat.mul(Nat.add(joined, room), w)
  by_section(On(x_axis, a, b, at, side), south, corner, half, wide, thick, base, joined, room, top, U.spot(x_axis, c, m), U.spot(x_axis, d, m), body, feet, head, no,
    no => flat_on(x_axis, a, b, at, side, half, body, thick, 0n, post, g, h, space, on,
      A.le([half, post], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.V{0n}, (E.post_short(half, wide), Unit{}), {==}),
      flat_of(B.Lt(low, high), Flat(x_axis, south, corner, thick, 0n, post, c, d, m, body), K.Level(feet, head, low, high), section_hit(x_axis, south, corner, thick, 0n, post, low, high, c, d, m, body, feet, head, no))),
    no => flat_on(x_axis, a, b, at, side, half, body, thick, far, w, g, h, space, on, A.refl(w),
      flat_of(B.Lt(low, high), Flat(x_axis, south, corner, thick, far, w, c, d, m, body), K.Level(feet, head, low, high), section_hit(x_axis, south, corner, thick, far, w, low, high, c, d, m, body, feet, head, no))),
    no => flat_on(x_axis, a, b, at, side, half, body, thick, post, far, g, h, space, on, E.far_short(half, wide),
      flat_of(B.Lt(bar, high), Flat(x_axis, south, corner, thick, post, far, c, d, m, body), K.Level(feet, head, bar, high), section_hit(x_axis, south, corner, thick, post, far, bar, high, c, d, m, body, feet, head, no))))

# ---------------- The frame between the two tiles ----------------

# From here up this body meets the frame.
def start(+narrow: Bool, +joined: Nat, +room: Nat, +base: Nat) -> Nat:
  Bool.pick(Nat, narrow, Nat.add(joined, room), base)

def edge(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat) -> P.Spot:
  U.spot(x_axis, Nat.mul(1n+a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)))

def flat_meets(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat,
    flat: Flat(x_axis, x_axis, edge(x_axis, a, b, half), thick, from, to, E.along(a, half, g), E.along(a, half, h), E.middle(b, half), body)) ->
    F.Both(E.Meets(1n+a, a, half, body, thick, g, h), E.Beside(b, b, half, body, from, to)):
  match x_axis:
    case True{}:
      flat
    case False{}:
      flat

# The body is in the frame, and some of the frame from `low` up to `high` is between its feet and
# its head.
def Struck(+half: Nat, +r: Nat, +g: Nat, +h: Nat, +low: Nat, +high: Nat, +feet: Nat, +head: Nat) -> Data:
  F.Both(E.InFrame(half, r, g, h), F.Both(B.Lt(low, high), K.Level(feet, head, low, high)))

def edge_hit.on(+a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat, +low: Nat, +high: Nat, +feet: Nat, +head: Nat, less: B.Lt(low, high), level: K.Level(feet, head, low, high),
    both: F.Both(E.Meets(1n+a, a, half, body, thick, g, h), E.Beside(b, b, half, body, from, to))) ->
    F.Both(Struck(half, Nat.add(body, thick), g, h, low, high, feet, head), E.Beside(b, b, half, body, from, to)):
  (meets, beside) = both
  ((E.in_frame(a, half, body, thick, g, h, meets), (less, level)), beside)

def edge_hit(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat, +low: Nat, +high: Nat, +feet: Nat, +head: Nat,
    hit: Hit(x_axis, x_axis, edge(x_axis, a, b, half), thick, from, to, low, high, E.along(a, half, g), E.along(a, half, h), E.middle(b, half), body, feet, head)) ->
    F.Both(Struck(half, Nat.add(body, thick), g, h, low, high, feet, head), E.Beside(b, b, half, body, from, to)):
  (less, (flat, level)) = hit
  edge_hit.on(a, b, half, body, thick, from, to, g, h, low, high, feet, head, less, level, flat_meets(x_axis, a, b, half, body, thick, from, to, g, h, flat))

# A post is only hit by a body that is wider than the doorway.
def post_struck(+b: Nat, +half: Nat, +body: Nat, +wide: Nat, +from: Nat, +to: Nat, +r: Nat, +g: Nat, +h: Nat, +base: Nat, +joined: Nat, +room: Nat, +high: Nat, +feet: Nat, +head: Nat,
    never: F.Le(body, wide) -> E.Beside(b, b, half, body, from, to) -> Empty, c: F.One(F.Le(body, wide), F.No(Nat.is_le(body, wide))),
    hit: F.Both(Struck(half, r, g, h, Nat.mul(base, Nat.add(half, half)), high, feet, head), E.Beside(b, b, half, body, from, to))) ->
    Struck(half, r, g, h, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high, feet, head):
  match c:
    case Inl{narrow}:
      (_, beside) = hit
      Empty.absurd(Struck(half, r, g, h, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high, feet, head), never(narrow, beside))
    case Inr{+no}:
      (struck, _) = hit
      %A.equal(base, start(Nat.is_le(body, wide), joined, room, base), J.back(start(Nat.is_le(body, wide), joined, room, base), base, Q.pick_no(Nat.is_le(body, wide), Nat.add(joined, room), base, no))) :
        Struck(half, r, g, h, Nat.mul(_, Nat.add(half, half)), high, feet, head)
      struck

def lower(+half: Nat, +r: Nat, +g: Nat, +h: Nat, +low: Nat, +bar: Nat, +high: Nat, +feet: Nat, +head: Nat, +le: F.Le(low, bar), struck: Struck(half, r, g, h, bar, high, feet, head)) -> Struck(half, r, g, h, low, high, feet, head):
  (in, (+less, (+under, +over))) = struck
  (in, (A.le([high, low, bar], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n},
    (le, (less, Unit{})), {==}), (under, A.le([head, low, bar], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{0n}}],
    G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n}, (le, (over, Unit{})), {==}))))

def bar_struck(+half: Nat, +body: Nat, +wide: Nat, +r: Nat, +g: Nat, +h: Nat, +base: Nat, +joined: Nat, +room: Nat, +high: Nat, +feet: Nat, +head: Nat, +up: F.Le(base, joined), c: F.One(F.Le(body, wide), F.No(Nat.is_le(body, wide))),
    struck: Struck(half, r, g, h, Nat.mul(Nat.add(joined, room), Nat.add(half, half)), high, feet, head)) ->
    Struck(half, r, g, h, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high, feet, head):
  match c:
    case Inl{+narrow}:
      +s = start(Nat.is_le(body, wide), joined, room, base)
      %A.equal(Nat.add(joined, room), s, J.back(s, Nat.add(joined, room), Q.pick_yes(Nat.is_le(body, wide), Nat.add(joined, room), base, narrow))) :
        Struck(half, r, g, h, Nat.mul(_, Nat.add(half, half)), high, feet, head)
      struck
    case Inr{+no}:
      +s = start(Nat.is_le(body, wide), joined, room, base)
      lower(half, r, g, h, Nat.mul(s, Nat.add(half, half)), Nat.mul(Nat.add(joined, room), Nat.add(half, half)), high, feet, head,
        A.le([joined, room, half, s, base], [A.Hint{G.M{G.L{2n}, G.V{2n}}, G.V{3n}, G.V{4n}}, A.Hint{G.M{G.L{2n}, G.V{2n}}, G.V{4n}, G.V{0n}}],
          G.M{G.V{3n}, G.A{G.V{2n}, G.V{2n}}}, G.M{G.A{G.V{0n}, G.V{1n}}, G.A{G.V{2n}, G.V{2n}}}, 0n, G.M{G.M{G.L{2n}, G.V{1n}}, G.V{2n}},
          (A.up(s, base, Q.pick_no(Nat.is_le(body, wide), Nat.add(joined, room), base, no)), (up, Unit{})), {==}), struck)

def first_of(-a: Data, -b: Data, both: F.Both(a, b)) -> a:
  (one, _) = both
  one

def strikes(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +top: Nat, +g: Nat, +h: Nat, +feet: Nat, +head: Nat, +space: F.Le(Nat.add(body, thick), half), +up: F.Le(base, joined),
    +no: F.No(D.misses_all(frame(x_axis, edge(x_axis, a, b, half), half, wide, thick, base, joined, room, top), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head))) ->
    Struck(half, Nat.add(body, thick), g, h, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half)), feet, head):
  +w = Nat.add(half, half)
  +corner = edge(x_axis, a, b, half)
  +c = E.along(a, half, g)
  +d = E.along(a, half, h)
  +m = E.middle(b, half)
  +post = E.post(half, wide)
  +far = Nat.sub(w, post)
  +low = Nat.mul(base, w)
  +high = Nat.mul(Nat.add(base, top), w)
  +bar = Nat.mul(Nat.add(joined, room), w)
  +r = Nat.add(body, thick)
  +fits = B.left_le(body, thick, half, space)
  +c1 = F.order(body, wide)
  by_section(Struck(half, r, g, h, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), w), high, feet, head), x_axis, corner, half, wide, thick, base, joined, room, top, U.spot(x_axis, c, m), U.spot(x_axis, d, m), body, feet, head, no,
    no => post_struck(b, half, body, wide, 0n, post, r, g, h, base, joined, room, high, feet, head, narrow => beside => E.west_post(b, half, body, wide, fits, narrow, beside), c1,
      edge_hit(x_axis, a, b, half, body, thick, 0n, post, g, h, low, high, feet, head, section_hit(x_axis, x_axis, corner, thick, 0n, post, low, high, c, d, m, body, feet, head, no))),
    no => post_struck(b, half, body, wide, far, w, r, g, h, base, joined, room, high, feet, head, narrow => beside => E.east_post(b, half, body, wide, fits, narrow, beside), c1,
      edge_hit(x_axis, a, b, half, body, thick, far, w, g, h, low, high, feet, head, section_hit(x_axis, x_axis, corner, thick, far, w, low, high, c, d, m, body, feet, head, no))),
    no => bar_struck(half, body, wide, r, g, h, base, joined, room, high, feet, head, up, c1,
      first_of(Struck(half, r, g, h, bar, high, feet, head), E.Beside(b, b, half, body, post, far),
        edge_hit(x_axis, a, b, half, body, thick, post, far, g, h, bar, high, feet, head, section_hit(x_axis, x_axis, corner, thick, post, far, bar, high, c, d, m, body, feet, head, no)))))

# ---------------- And the other way around ----------------

def edge_met(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +from: Nat, +to: Nat, +g: Nat, +h: Nat, +low: Nat, +high: Nat, +feet: Nat, +head: Nat, +less: B.Lt(low, high),
    yes: F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, from, to, low, high), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head)),
    level: K.Level(feet, head, low, high), both: F.Both(E.Meets(1n+a, a, half, body, thick, g, h), E.Beside(b, b, half, body, from, to))) -> Empty:
  match x_axis:
    case True{}:
      K.section_met(True{}, Nat.mul(1n+a, Nat.add(half, half)), Nat.mul(b, Nat.add(half, half)), thick, from, to, low, high, E.along(a, half, g), E.along(a, half, h), E.middle(b, half), body, feet, head, less, yes, (both, level))
    case False{}:
      K.section_met(False{}, Nat.mul(b, Nat.add(half, half)), Nat.mul(1n+a, Nat.add(half, half)), thick, from, to, low, high, E.along(a, half, g), E.along(a, half, h), E.middle(b, half), body, feet, head, less, yes, (both, level))

def missed_three.on(-a: Data, +ys: List<&2, D.Block>, +zs: List<&2, D.Block>, +from: P.Spot, +to: P.Spot, +body: Nat, +feet: Nat, +head: Nat, both: F.Both(a, F.Yes(D.misses_all(D.join(ys, zs), from, to, body, feet, head)))) ->
    F.Both(a, F.Both(F.Yes(D.misses_all(ys, from, to, body, feet, head)), F.Yes(D.misses_all(zs, from, to, body, feet, head)))):
  (one, more) = both
  (one, S.missed_two(ys, zs, from, to, body, feet, head, more))

def met.on(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +high: Nat, +g: Nat, +h: Nat, +feet: Nat, +head: Nat, +thin: F.Le(1n, body), +meets: E.Meets(1n+a, a, half, body, thick, g, h),
    c: F.One(F.Le(body, wide), F.No(Nat.is_le(body, wide))),
    +less: B.Lt(Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high), +level: K.Level(feet, head, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high),
    post: F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, 0n, E.post(half, wide), Nat.mul(base, Nat.add(half, half)), high), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head)),
    bar: F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, E.post(half, wide), Nat.sub(Nat.add(half, half), E.post(half, wide)), Nat.mul(Nat.add(joined, room), Nat.add(half, half)), high),
      U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head))) -> Empty:
  match c:
    case Inl{+narrow}:
      +w = Nat.add(half, half)
      +s = start(Nat.is_le(body, wide), joined, room, base)
      +same = Q.pick_yes(Nat.is_le(body, wide), Nat.add(joined, room), base, narrow)
      edge_met(x_axis, a, b, half, body, thick, E.post(half, wide), Nat.sub(w, E.post(half, wide)), g, h, Nat.mul(Nat.add(joined, room), w), high, feet, head,
        {%A.equal(s, Nat.add(joined, room), same) : B.Lt(Nat.mul(_, w), high)
          less : B.Lt(Nat.mul(Nat.add(joined, room), w), high)}, bar,
        {%A.equal(s, Nat.add(joined, room), same) : K.Level(feet, head, Nat.mul(_, w), high)
          level : K.Level(feet, head, Nat.mul(Nat.add(joined, room), w), high)}, (meets, E.meets_bar(b, half, body, wide, thin)))
    case Inr{+no}:
      +w = Nat.add(half, half)
      +s = start(Nat.is_le(body, wide), joined, room, base)
      +same = Q.pick_no(Nat.is_le(body, wide), Nat.add(joined, room), base, no)
      edge_met(x_axis, a, b, half, body, thick, 0n, E.post(half, wide), g, h, Nat.mul(base, w), high, feet, head,
        {%A.equal(s, base, same) : B.Lt(Nat.mul(_, w), high)
          less : B.Lt(Nat.mul(base, w), high)}, post,
        {%A.equal(s, base, same) : K.Level(feet, head, Nat.mul(_, w), high)
          level : K.Level(feet, head, Nat.mul(base, w), high)}, (meets, E.meets_post(b, half, body, wide, thin, B.more(body, wide, no))))

def met.three(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +high: Nat, +g: Nat, +h: Nat, +feet: Nat, +head: Nat, +thin: F.Le(1n, body), +meets: E.Meets(1n+a, a, half, body, thick, g, h),
    +less: B.Lt(Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high), +level: K.Level(feet, head, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), high),
    all: F.Both(F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, 0n, E.post(half, wide), Nat.mul(base, Nat.add(half, half)), high), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head)),
      F.Both(F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, Nat.sub(Nat.add(half, half), E.post(half, wide)), Nat.add(half, half), Nat.mul(base, Nat.add(half, half)), high), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head)),
        F.Yes(D.misses_all(D.section(x_axis, edge(x_axis, a, b, half), thick, E.post(half, wide), Nat.sub(Nat.add(half, half), E.post(half, wide)), Nat.mul(Nat.add(joined, room), Nat.add(half, half)), high),
          U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head))))) -> Empty:
  (post, (_, bar)) = all
  met.on(x_axis, a, b, half, body, wide, thick, base, joined, room, high, g, h, feet, head, thin, meets, F.order(body, wide), less, level, post, bar)

# In the frame a missed frame has nothing between the feet and the head.
def met(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +wide: Nat, +thick: Nat, +base: Nat, +joined: Nat, +room: Nat, +top: Nat, +g: Nat, +h: Nat, +feet: Nat, +head: Nat, +space: F.Le(Nat.add(body, thick), half), +thin: F.Le(1n, body),
    +in: E.InFrame(half, Nat.add(body, thick), g, h), +less: B.Lt(Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half))),
    yes: F.Yes(D.misses_all(frame(x_axis, edge(x_axis, a, b, half), half, wide, thick, base, joined, room, top), U.spot(x_axis, E.along(a, half, g), E.middle(b, half)), U.spot(x_axis, E.along(a, half, h), E.middle(b, half)), body, feet, head)),
    +level: K.Level(feet, head, Nat.mul(start(Nat.is_le(body, wide), joined, room, base), Nat.add(half, half)), Nat.mul(Nat.add(base, top), Nat.add(half, half)))) -> Empty:
  +w = Nat.add(half, half)
  +corner = edge(x_axis, a, b, half)
  +from = U.spot(x_axis, E.along(a, half, g), E.middle(b, half))
  +to = U.spot(x_axis, E.along(a, half, h), E.middle(b, half))
  +post = E.post(half, wide)
  +low = Nat.mul(base, w)
  +high = Nat.mul(Nat.add(base, top), w)
  +xs = D.section(x_axis, corner, thick, 0n, post, low, high)
  +ys = D.section(x_axis, corner, thick, Nat.sub(w, post), w, low, high)
  +zs = D.section(x_axis, corner, thick, post, Nat.sub(w, post), Nat.mul(Nat.add(joined, room), w), high)
  met.three(x_axis, a, b, half, body, wide, thick, base, joined, room, high, g, h, feet, head, thin, E.meets(a, half, body, thick, g, h, space, in), less, level,
    missed_three.on(F.Yes(D.misses_all(xs, from, to, body, feet, head)), ys, zs, from, to, body, feet, head, S.missed_two(xs, D.join(ys, zs), from, to, body, feet, head, yes)))
