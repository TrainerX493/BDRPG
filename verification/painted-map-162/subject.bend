import Base
import ./map.bend as P
import ../highest-support-162/subject.bend as S

# How the game turns a painted map into the height of the body, the lifts on each way and a
# verdict on it, step by step. In the Rust code, src/navigation.rs finds the links,
# src/navigation/grade.rs places the ramps, src/navigation/profile.rs shapes the floors and the
# route, and src/navigation/exact.rs moves the body along it.

# ---------------- Links and ramps ----------------

# The player can try to walk from this tile to the next one on this side.
def link(+plan: P.Plan, +s: P.Spot, +side: P.Side) -> Bool:
  P.Plan{_, _, _, reach, _} = plan
  +h = P.height(plan, s)
  +k = P.height(plan, P.next(s, side))
  P.painted(plan, s) && P.inside(s, side) && P.painted(plan, P.next(s, side))
    && Nat.is_le(Nat.max(Nat.sub(h, k), Nat.sub(k, h)), reach) && Bool.not(P.walled(plan, s, side))

# A ramp starts on tile `low` and goes up to the next tile on the side `up`.
type Ramp is Data:
  Ramp{low: P.Spot, up: P.Side}

def rising.add(+plan: P.Plan, +s: P.Spot, +side: P.Side, +rest: List<&2, Ramp>) -> List<&2, Ramp>:
  Bool.pick(List<&2, Ramp>,
    link(plan, s, side) && Nat.is_lt(P.height(plan, s), P.height(plan, P.next(s, side))),
    Ramp{s, side} <> rest, rest)

# The ways up from a tile, each as the ramp it would be.
def rising(+plan: P.Plan, +s: P.Spot) -> List<&2, Ramp>:
  rising.add(plan, s, P.East{}, rising.add(plan, s, P.South{},
    rising.add(plan, s, P.West{}, rising.add(plan, s, P.North{}, Nil{}))))

def infer.one(+plan: P.Plan, ways: List<&2, Ramp>) -> List<&2, Ramp>:
  P.Plan{_, _, _, _, steep} = plan
  match ways:
    case Con{Ramp{+s, +up}, Nil{}}:
      Bool.pick(List<&2, Ramp>,
        Nat.is_le(Nat.sub(P.height(plan, P.next(s, up)), P.height(plan, s)), steep), [Ramp{s, up}], Nil{})
    case _:
      Nil{}

# Every tile with Smooth uphill gets a ramp if it has one way up that isn't too steep.
# Painted finishes don't matter yet.
def infer(+plan: P.Plan, tiles: List<&2, P.Tile>) -> List<&2, Ramp>:
  match tiles:
    case Nil{}:
      Nil{}
    case Con{P.Tile{+s, _, _}, rest}:
      List.append(&2, Ramp,
        Bool.pick(List<&2, Ramp>, P.smooth(plan, s), infer.one(plan, rising(plan, s)), Nil{}),
        infer(plan, rest))

def along_x(side: P.Side) -> Bool:
  match side:
    case P.East{}:
      True{}
    case P.West{}:
      True{}
    case _:
      False{}

def same(a: Bool, b: Bool) -> Bool:
  Bool.not(Bool.xor(a, b))

# Some ramp along x, or else along z, starts or ends on this tile.
def meets(ramps: List<&2, Ramp>, +s: P.Spot, +x_axis: Bool) -> Bool:
  match ramps:
    case Nil{}:
      False{}
    case Con{Ramp{+low, +up}, rest}:
      (same(along_x(up), x_axis) && (P.same_spot(low, s) || P.same_spot(P.next(low, up), s)))
        || meets(rest, s, x_axis)

def junction(+ramps: List<&2, Ramp>, +s: P.Spot) -> Bool:
  meets(ramps, s, True{}) && meets(ramps, s, False{})

# Drops every ramp that has a junction at one of its ends.
def remove_junctions(+all: List<&2, Ramp>, ramps: List<&2, Ramp>) -> List<&2, Ramp>:
  match ramps:
    case Nil{}:
      Nil{}
    case Con{Ramp{+low, +up}, rest}:
      +kept = remove_junctions(all, rest)
      Bool.pick(List<&2, Ramp>, junction(all, low) || junction(all, P.next(low, up)),
        kept, Ramp{low, up} <> kept)

def smoothed(+plan: P.Plan) -> List<&2, Ramp>:
  P.Plan{tiles, _, _, _, _} = plan
  +all = infer(plan, tiles)
  remove_junctions(all, all)

# The line that this ramp goes across.
def crosses(r: Ramp) -> P.Line:
  Ramp{low, up} = r
  P.line(low, up)

# Takes the ramp across this line off the list.
def without(ramps: List<&2, Ramp>, +at: P.Line) -> List<&2, Ramp>:
  match ramps:
    case Nil{}:
      Nil{}
    case Con{+r, rest}:
      +kept = without(rest, at)
      Bool.pick(List<&2, Ramp>, P.same_line(crosses(r), at), kept, r <> kept)

# The side that a line is on, seen from its own spot.
def across(at: P.Line) -> P.Side:
  P.Line{_, east} = at
  Bool.pick(P.Side, east, P.East{}, P.South{})

# A painted Ramp goes from the lower of its two joined tiles to the higher one, if the rise
# isn't too steep.
def painted_ramp(+plan: P.Plan, +s: P.Spot, +side: P.Side, +rest: List<&2, Ramp>) -> List<&2, Ramp>:
  P.Plan{_, _, _, _, +steep} = plan
  +n = P.next(s, side)
  +h = P.height(plan, s)
  +k = P.height(plan, n)
  Bool.pick(List<&2, Ramp>, link(plan, s, side) && Nat.is_lt(h, k) && Nat.is_le(Nat.sub(k, h), steep), Ramp{s, side} <> rest,
    Bool.pick(List<&2, Ramp>, link(plan, s, side) && Nat.is_lt(k, h) && Nat.is_le(Nat.sub(h, k), steep), Ramp{n, P.opposite(side)} <> rest, rest))

# Every painted finish takes away the ramp on its line, and Ramp puts its own there.
def paint(+plan: P.Plan, finishes: List<&2, P.Finish>, ramps: List<&2, Ramp>) -> List<&2, Ramp>:
  match finishes:
    case Nil{}:
      ramps
    case Con{P.Finish{P.Line{+s, +east}, ramp}, rest}:
      +kept = without(paint(plan, rest, ramps), P.Line{s, east})
      Bool.pick(List<&2, Ramp>, ramp, painted_ramp(plan, s, across(P.Line{s, east}), kept), kept)

def ramps(+plan: P.Plan) -> List<&2, Ramp>:
  P.Plan{_, _, finishes, _, _} = plan
  paint(plan, finishes, smoothed(plan))

# ---------------- The shape of one tile ----------------

def crossing(ramps: List<&2, Ramp>, +at: P.Line) -> Bool:
  match ramps:
    case Nil{}:
      False{}
    case Con{r, rest}:
      P.same_line(crosses(r), at) || crossing(rest, at)

# Some ramp joins this tile and the next one on this side.
def rises(ramps: List<&2, Ramp>, +s: P.Spot, +side: P.Side) -> Bool:
  P.inside(s, side) && crossing(ramps, P.line(s, side))

# The height at the other end of the ramp on this side, or this tile's own without one.
def heads(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +side: P.Side) -> Nat:
  Bool.pick(Nat, rises(ramps, s, side), P.height(plan, P.next(s, side)), P.height(plan, s))

# The lowest and the highest center so far.
type Range is Data:
  Range{low: Nat, high: Nat}

def widen(range: Range, +h: Nat) -> Range:
  Range{low, high} = range
  Range{Nat.min(low, h), Nat.max(high, h)}

# From tile `s` around one of its corners, along ramps, to the next tiles in turn: first on side
# `a`, then on side `b`, and then back on the side opposite `a`. It stops where no ramp leads on.
def around(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +a: P.Side, +b: P.Side, +range: Range) -> Range:
  +one = P.next(s, a)
  +two = P.next(one, b)
  +three = P.next(two, P.opposite(a))
  +range1 = widen(range, P.height(plan, one))
  +range2 = widen(range1, P.height(plan, two))
  Bool.pick(Range, rises(ramps, s, a),
    Bool.pick(Range, rises(ramps, one, b),
      Bool.pick(Range, rises(ramps, two, P.opposite(a)), widen(range2, P.height(plan, three)), range2), range1), range)

def sum(range: Range) -> Nat:
  Range{low, high} = range
  Nat.add(low, high)

# Twice the height of the corner between sides `a` and `b`: halfway between the lowest and the
# highest center that ramps join there, going around it one way and then the other.
def corner(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +a: P.Side, +b: P.Side) -> Nat:
  +h = P.height(plan, s)
  sum(around(plan, ramps, s, b, a, around(plan, ramps, s, a, b, Range{h, h})))

# The shape of a tile with a ramp. `west` to `south` are the heights that its floor heads for at
# the centers of the four tiles beside it, and `nw` to `se` twice the heights of its corners.
type Shape is Data:
  Shape{west: Nat, east: Nat, north: Nat, south: Nat, nw: Nat, ne: Nat, sw: Nat, se: Nat}

def shape(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot) -> Maybe<&2, Shape>:
  Bool.pick(Maybe<&2, Shape>,
    rises(ramps, s, P.West{}) || rises(ramps, s, P.East{}) || rises(ramps, s, P.North{}) || rises(ramps, s, P.South{}),
    Some{Shape{heads(plan, ramps, s, P.West{}), heads(plan, ramps, s, P.East{}),
      heads(plan, ramps, s, P.North{}), heads(plan, ramps, s, P.South{}),
      corner(plan, ramps, s, P.West{}, P.North{}), corner(plan, ramps, s, P.East{}, P.North{}),
      corner(plan, ramps, s, P.West{}, P.South{}), corner(plan, ramps, s, P.East{}, P.South{})}}, None{})

# From here on, a tile is seen along the way: `back` and `front` are the heights its floor heads
# for behind and ahead, `left` and `right` those beside the way, and then its four corners.
type View is Data:
  View{back: Nat, front: Nat, left: Nat, right: Nat, back_left: Nat, back_right: Nat, front_left: Nat, front_right: Nat}

# Left is north on a way east, and west on a way south.
def view(shape: Shape, x_axis: Bool) -> View:
  match shape x_axis:
    case Shape{west, east, north, south, nw, ne, sw, se} True{}:
      View{west, east, north, south, nw, sw, ne, se}
    case Shape{west, east, north, south, nw, ne, sw, se} False{}:
      View{north, south, west, east, nw, ne, sw, se}

# The floor goes straight along the way: nothing rises beside it, and both corners of each end
# are as high as the middle of that end.
def straight(+h: Nat, view: View) -> Bool:
  View{+back, +front, left, right, bl, br, fl, fr} = view
  Nat.is_eq(left, h) && Nat.is_eq(right, h) && Nat.is_eq(bl, Nat.add(h, back)) && Nat.is_eq(br, Nat.add(h, back))
    && Nat.is_eq(fl, Nat.add(h, front)) && Nat.is_eq(fr, Nat.add(h, front))

def turned(view: View) -> View:
  View{back, front, left, right, bl, br, fl, fr} = view
  View{left, right, back, front, bl, fl, br, fr}

# ---------------- The floor of one tile, as straight pieces ----------------

# From here on, heights are times a whole tile, `half + half`, and corners count twice.

def level(+half: Nat, +h: Nat) -> Nat:
  Nat.mul(h, Nat.add(half, half))

# How high a line is after `length` steps up by `up` and down by `down`.
def after_steps(y: Nat, +length: Nat, +up: Nat, +down: Nat) -> Nat:
  Nat.sub(Nat.add(y, Nat.mul(length, up)), Nat.mul(length, down))

# A straight piece of floor on one side of the tile's center, which is at `center`. It goes from
# `from` steps to `from + length` steps away. It is `y` high at its near end, and goes up by `up`
# and down by `down` with every step away.
def piece(ahead: Bool, +center: Nat, +from: Nat, +length: Nat, +y: Nat, +up: Nat, +down: Nat) -> S.Patch:
  match ahead:
    case True{}:
      +start = Nat.add(center, from)
      +end = after_steps(y, length, up, down)
      Bool.pick(S.Patch, Nat.is_le(down, up), S.Rising{start, length, y, Nat.sub(up, down)}, S.Falling{start, length, end, Nat.sub(down, up)})
    case False{}:
      +start = Nat.sub(center, Nat.add(from, length))
      +end = after_steps(y, length, up, down)
      Bool.pick(S.Patch, Nat.is_le(down, up), S.Falling{start, length, y, Nat.sub(up, down)}, S.Rising{start, length, end, Nat.sub(down, up)})

# The floor under the center line of the way, up to the end of the tile.
def middle(+ahead: Bool, +center: Nat, +half: Nat, +h: Nat, +end: Nat) -> S.Patch:
  piece(ahead, center, 0n, half, level(half, h), end, h)

# Under the body, the floor of a tile that turns is highest on its center line, on a line to a
# corner, or under a side of the body. `end` is the height ahead or behind, `beside` the one to
# the left or right, and `corner` the corner between them. The body reaches `body` to each side.
# Under its side, the floor heads for `beside` as far out as it is wide, and for `end` after that.
def quarter(+ahead: Bool, +center: Nat, +half: Nat, +body: Nat, +h: Nat, +end: Nat, +beside: Nat, +corner: Nat) -> List<&2, S.Patch>:
  [piece(ahead, center, 0n, body, level(half, h), corner, Nat.add(h, h)),
    piece(ahead, center, 0n, body, Nat.add(Nat.mul(h, Nat.sub(Nat.add(half, half), body)), Nat.mul(beside, body)), corner, Nat.add(h, beside)),
    piece(ahead, center, body, Nat.sub(half, body), Nat.add(Nat.mul(h, Nat.sub(Nat.add(half, half), Nat.add(body, body))), Nat.mul(corner, body)), end, h)]

def join(a: List<&2, S.Patch>, b: List<&2, S.Patch>) -> List<&2, S.Patch>:
  List.append(&2, S.Patch, a, b)

def turning(+center: Nat, +half: Nat, +body: Nat, +h: Nat, view: View) -> List<&2, S.Patch>:
  View{+back, +front, +left, +right, bl, br, fl, fr} = view
  middle(False{}, center, half, h, back) <> middle(True{}, center, half, h, front) <>
    join(join(quarter(False{}, center, half, body, h, back, left, bl), quarter(False{}, center, half, body, h, back, right, br)),
      join(quarter(True{}, center, half, body, h, front, left, fl), quarter(True{}, center, half, body, h, front, right, fr)))

# How far above the center of the tile its highest point is, times 1 or 2 like the corners.
def highest(+h: Nat, view: View) -> Nat:
  View{back, front, left, right, bl, br, fl, fr} = view
  +two = Nat.add(h, h)
  Nat.max(Nat.max(Nat.max(Nat.sub(back, h), Nat.sub(front, h)), Nat.max(Nat.sub(left, h), Nat.sub(right, h))),
    Nat.max(Nat.max(Nat.sub(bl, two), Nat.sub(br, two)), Nat.max(Nat.sub(fl, two), Nat.sub(fr, two))))

# How far the floor lifts a body that is centered on its tile.
def raise(+h: Nat, +view: View, body: Nat) -> Nat:
  Nat.mul(body, highest(h, view))

# The pieces of a tile that starts at `start` on the way. Going straight along the way gives two
# sloped halves. Going straight across it raises the whole tile, because the body always covers
# the same part of it. A tile where ramps turn or cross gives all its lines.
def pieces.on(along: Bool, cross: Bool, +view: View, +start: Nat, +half: Nat, +body: Nat, +h: Nat) -> List<&2, S.Patch>:
  match along cross:
    case True{} _:
      View{back, front, _, _, _, _, _, _} = view
      [middle(False{}, Nat.add(start, half), half, h, back), middle(True{}, Nat.add(start, half), half, h, front)]
    case False{} True{}:
      [S.Rising{start, Nat.add(half, half), Nat.add(level(half, h), raise(h, view, body)), 0n}]
    case False{} False{}:
      turning(Nat.add(start, half), half, body, h, view)

def pieces(shape: Maybe<&2, Shape>, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat, +h: Nat) -> List<&2, S.Patch>:
  match shape:
    case None{}:
      [S.Rising{start, Nat.add(half, half), level(half, h), 0n}]
    case Some{+shape}:
      +view = view(shape, x_axis)
      pieces.on(straight(h, view), straight(h, turned(view)), view, start, half, body, h)

def tile(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +x_axis: Bool, +start: Nat, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  pieces(shape(plan, ramps, s), x_axis, start, half, body, P.height(plan, s))

# ---------------- Two tiles in a row ----------------

# A way west or north is worked out from its other end, as a way east or south.
def forward(side: P.Side) -> Bool:
  match side:
    case P.East{}:
      True{}
    case P.South{}:
      True{}
    case _:
      False{}

def first(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  tile(plan, ramps, Bool.pick(P.Spot, forward(ahead), s, P.next(s, ahead)), along_x(ahead), 0n, half, body)

def second(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  tile(plan, ramps, Bool.pick(P.Spot, forward(ahead), P.next(s, ahead), s), along_x(ahead),
    Nat.add(half, half), half, body)

# How far past the center of the first tile that is.
def past(ahead: P.Side, +half: Nat, +gone: Nat) -> Nat:
  Bool.pick(Nat, forward(ahead), gone, Nat.sub(Nat.add(half, half), gone))

# The height of a body that is `at` steps past the center of the first tile (HS1's model).
def base(floors: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) -> Maybe<&2, Nat>:
  S.body_base(floors, Nat.sub(Nat.add(half, at), body), Nat.add(body, body))

def only(yes: Bool, floors: List<&2, S.Patch>) -> List<&2, S.Patch>:
  Bool.pick(List<&2, S.Patch>, yes, floors, Nil{})

# A tile counts from where the body comes to it until the body leaves it. Within a tile the floor
# has no steps, so only there the height changes at once. Just before `at` the body isn't yet on
# a tile that it comes to at `at`, and just after `at` it's no longer on one that it leaves there.
def before(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) -> Maybe<&2, Nat>:
  base(join(only(Nat.is_le(at, Nat.add(half, body)), one), only(Nat.is_lt(half, Nat.add(at, body)), two)), half, body, at)

def after(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) -> Maybe<&2, Nat>:
  base(join(only(Nat.is_lt(at, Nat.add(half, body)), one), only(Nat.is_le(half, Nat.add(at, body)), two)), half, body, at)

# From just before to just after. The body goes up or down between the two, if they differ.
def heights(before: Maybe<&2, Nat>, after: Maybe<&2, Nat>) -> Maybe<&2, P.Lift>:
  match before after:
    case Some{+a} Some{+b}:
      Some{P.Lift{Nat.min(a, b), Nat.max(a, b)}}
    case _ _:
      None{}

def heights_at(+one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +at: Nat) -> Maybe<&2, P.Lift>:
  heights(before(one, two, half, body, at), after(one, two, half, body, at))

def real(heights: Maybe<&2, P.Lift>) -> Maybe<&2, P.Lift>:
  match heights:
    case None{}:
      None{}
    case Some{P.Lift{+low, +high}}:
      Bool.pick(Maybe<&2, P.Lift>, Nat.is_lt(low, high), Some{P.Lift{low, high}}, None{})

# ---------------- Moving the body ----------------

# The height of a tile's floor, `p` from its west edge and `q` from its north edge.

# How far a height goes up from a tile's center in `u` steps to the side and `v` more to a corner,
# less how far it goes down.
def slope(+half: Nat, +h: Nat, +side: Nat, +corner: Nat, +u: Nat, +v: Nat) -> Nat:
  Nat.sub(Nat.add(Nat.add(level(half, h), Nat.mul(side, Nat.sub(u, v))), Nat.mul(corner, v)),
    Nat.add(Nat.mul(h, Nat.sub(u, v)), Nat.mul(Nat.add(h, h), v)))

# One quarter of the tile, from its center `a` steps east or west and `b` steps south or north.
def quarter_floor(+half: Nat, +h: Nat, +x: Nat, +z: Nat, +corner: Nat, +a: Nat, +b: Nat) -> Nat:
  Bool.pick(Nat, Nat.is_le(a, b), slope(half, h, z, corner, b, a), slope(half, h, x, corner, a, b))

def surface(shape: Maybe<&2, Shape>, +half: Nat, +h: Nat, +p: Nat, +q: Nat) -> Nat:
  match shape:
    case None{}:
      level(half, h)
    case Some{Shape{+west, +east, +north, +south, nw, ne, sw, se}}:
      Bool.pick(Nat, Nat.is_le(half, p),
        Bool.pick(Nat, Nat.is_le(half, q),
          quarter_floor(half, h, east, south, se, Nat.sub(p, half), Nat.sub(q, half)),
          quarter_floor(half, h, east, north, ne, Nat.sub(p, half), Nat.sub(half, q))),
        Bool.pick(Nat, Nat.is_le(half, q),
          quarter_floor(half, h, west, south, sw, Nat.sub(half, p), Nat.sub(q, half)),
          quarter_floor(half, h, west, north, nw, Nat.sub(half, p), Nat.sub(half, q))))

# The floor of this tile isn't above `low` and below `top` at the place `x`, `z` of the map. The
# tile starts at `west`, `north`.
def free_at(shape: Maybe<&2, Shape>, +half: Nat, +h: Nat, +west: Nat, +north: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> Bool:
  +tile = Nat.add(half, half)
  +y = surface(shape, half, h, Nat.sub(x, west), Nat.sub(z, north))
  Bool.not(Nat.is_le(west, x) && Nat.is_le(x, Nat.add(west, tile)) && Nat.is_le(north, z) && Nat.is_le(z, Nat.add(north, tile))
    && Nat.is_lt(low, y) && Nat.is_lt(y, top))

# The same at the first `n` places south of `z`.
def free_line(+n: Nat, +shape: Maybe<&2, Shape>, +half: Nat, +h: Nat, +west: Nat, +north: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> Bool:
  match n:
    case 0n:
      True{}
    case 1n+k:
      free_at(shape, half, h, west, north, low, top, x, Nat.add(z, 1n+k)) && free_line(k, shape, half, h, west, north, low, top, x, z)

# And in the first `n` lines east of `x`, with `m` places each.
def free_square(+n: Nat, +m: Nat, +shape: Maybe<&2, Shape>, +half: Nat, +h: Nat, +west: Nat, +north: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> Bool:
  match n:
    case 0n:
      True{}
    case 1n+k:
      free_line(m, shape, half, h, west, north, low, top, Nat.add(x, 1n+k), z) && free_square(k, m, shape, half, h, west, north, low, top, x, z)

# A tile that ends before the body or starts after it isn't looked at.
def far(+west: Nat, +north: Nat, +tile: Nat, +x: Nat, +z: Nat, +wide: Nat) -> Bool:
  Nat.is_le(Nat.add(west, tile), x) || Nat.is_le(Nat.add(x, wide), west)
    || Nat.is_le(Nat.add(north, tile), z) || Nat.is_le(Nat.add(z, wide), north)

# The same for one tile, which is only looked at when it isn't far.
def free_tile(far: Bool, +plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +half: Nat, +wide: Nat, +west: Nat, +north: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> Bool:
  match far:
    case True{}:
      True{}
    case False{}:
      free_square(Nat.sub(wide, 1n), Nat.sub(wide, 1n), shape(plan, ramps, s), half, P.height(plan, s), west, north, low, top, x, z)

# No floor of the map is inside the box above the square of the body, from `low` to `top`. The
# square starts at `x`, `z`. Its edges don't count, and neither do the box's bottom and top.
def free(tiles: List<&2, P.Tile>, +plan: P.Plan, +ramps: List<&2, Ramp>, +half: Nat, +body: Nat, +low: Nat, +top: Nat, +x: Nat, +z: Nat) -> Bool:
  match tiles:
    case Nil{}:
      True{}
    case Con{P.Tile{P.Spot{+a, +b}, _, _}, rest}:
      +tile = Nat.add(half, half)
      +wide = Nat.add(body, body)
      +west = Nat.mul(a, tile)
      +north = Nat.mul(b, tile)
      free_tile(far(west, north, tile, x, z, wide), plan, ramps, P.Spot{a, b}, half, wide, west, north, low, top, x, z)
        && free(rest, plan, ramps, half, body, low, top, x, z)

def tiles_of(plan: P.Plan) -> List<&2, P.Tile>:
  P.Plan{tiles, _, _, _, _} = plan
  tiles

# The body is `tall` high. While it goes up or down it needs room from its feet at the bottom to
# its head at the top.
def fits(+plan: P.Plan, +ramps: List<&2, Ramp>, +half: Nat, +body: Nat, +tall: Nat, center: P.Spot, heights: Maybe<&2, P.Lift>) -> Bool:
  match center heights:
    case P.Spot{x, z} Some{P.Lift{low, high}}:
      free(tiles_of(plan), plan, ramps, half, body, low, Nat.add(high, level(half, tall)), Nat.sub(x, body), Nat.sub(z, body))
    case P.Spot{_, _} None{}:
      False{}

# The body's center, `at` steps past the center of the first tile.
def body_at(first: P.Spot, x_axis: Bool, +half: Nat, +at: Nat) -> P.Spot:
  match first x_axis:
    case P.Spot{a, b} True{}:
      P.Spot{Nat.add(level(half, a), Nat.add(half, at)), Nat.add(level(half, b), half)}
    case P.Spot{a, b} False{}:
      P.Spot{Nat.add(level(half, a), half), Nat.add(level(half, b), Nat.add(half, at))}

def fits_at(+plan: P.Plan, +ramps: List<&2, Ramp>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat, +at: Nat) -> Bool:
  fits(plan, ramps, half, body, tall, body_at(start, x_axis, half, at), heights_at(one, two, half, body, at))

# Every place on the way, from `n` steps past the center of the first tile back to that center.
def sweep(+n: Nat, +plan: P.Plan, +ramps: List<&2, Ramp>, +start: P.Spot, +x_axis: Bool, +one: List<&2, S.Patch>, +two: List<&2, S.Patch>, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  match n:
    case 0n:
      fits_at(plan, ramps, start, x_axis, one, two, half, body, tall, 0n)
    case 1n+k:
      fits_at(plan, ramps, start, x_axis, one, two, half, body, tall, 1n+k) && sweep(k, plan, ramps, start, x_axis, one, two, half, body, tall)

# ---------------- The answers ----------------

def standing(shape: Maybe<&2, Shape>, +half: Nat, +body: Nat, +h: Nat) -> Nat:
  match shape:
    case None{}:
      level(half, h)
    case Some{shape}:
      Nat.add(level(half, h), raise(h, view(shape, True{}), body))

def player.on(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, place: P.Place, +half: Nat, +body: Nat) -> Maybe<&2, Nat>:
  match place:
    case P.Standing{}:
      Bool.pick(Maybe<&2, Nat>, P.painted(plan, s),
        Some{standing(shape(plan, ramps, s), half, body, P.height(plan, s))}, None{})
    case P.Walking{+ahead, +gone}:
      Bool.pick(Maybe<&2, Nat>, link(plan, s, ahead) && Nat.is_le(gone, Nat.add(half, half)),
        base(join(first(plan, ramps, s, ahead, half, body), second(plan, ramps, s, ahead, half, body)), half, body, past(ahead, half, gone)),
        None{})

def lift.on(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat) -> Maybe<&2, P.Lift>:
  Bool.pick(Maybe<&2, P.Lift>, link(plan, s, ahead) && Nat.is_le(gone, Nat.add(half, half)),
    real(heights_at(first(plan, ramps, s, ahead, half, body), second(plan, ramps, s, ahead, half, body), half, body, past(ahead, half, gone))),
    None{})

def open_way(linked: Bool, +plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  match linked:
    case True{}:
      sweep(Nat.add(half, half), plan, ramps, Bool.pick(P.Spot, forward(ahead), s, P.next(s, ahead)), along_x(ahead),
        first(plan, ramps, s, ahead, half, body), second(plan, ramps, s, ahead, half, body), half, body, tall)
    case False{}:
      False{}

def open.on(+plan: P.Plan, +ramps: List<&2, Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  open_way(link(plan, s, ahead), plan, ramps, s, ahead, half, body, tall)

# How high the player stands, or None when the player can't be there.
def player(+plan: P.Plan, +s: P.Spot, place: P.Place, +half: Nat, +body: Nat) -> Maybe<&2, Nat>:
  player.on(plan, ramps(plan), s, place, half, body)

# How the body is lifted, or let down, `gone` steps from this tile's center on the way to the
# next one on this side. None means that it isn't.
def lift(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +gone: Nat, +half: Nat, +body: Nat) -> Maybe<&2, P.Lift>:
  lift.on(plan, ramps(plan), s, ahead, gone, half, body)

# Whether a body `tall` high can walk from this tile to the next one on this side.
def open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  open.on(plan, ramps(plan), s, ahead, half, body, tall)
