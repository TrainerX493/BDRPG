import Base
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/at.bend as Q
import ../../painted-map-162/parts/top.bend as T
import ../../painted-map-162/parts/corner.bend as C
import ../subject.bend as D
import ./bits.bend as B
import ./lines.bend as E
import ./moves.bend as W
import ./frame.bend as R
import ./level.bend as H

# One door on the edge between the two tiles. If the body gets past its frame, then it's under
# the bar at every place in the frame, or over the frame at every one of them. The bar, or for a
# wider body the frame, goes from `low` to `high` here.

# A door's numbers: half its width and half its frame's thickness, the height of its own tile and
# of the highest floor joined, and the heights of the doorway and the frame.
type Gate is Data:
  Gate{wide: Nat, thick: Nat, base: Nat, joined: Nat, room: Nat, top: Nat}

def low(gate: Gate, +half: Nat, +body: Nat) -> Nat:
  Gate{wide, _, base, joined, room, _} = gate
  Nat.mul(Bool.pick(Nat, Nat.is_le(body, wide), Nat.add(joined, room), base), Nat.add(half, half))

def high(gate: Gate, +half: Nat) -> Nat:
  Gate{_, _, base, _, _, top} = gate
  Nat.mul(Nat.add(base, top), Nat.add(half, half))

def thick(gate: Gate) -> Nat:
  Gate{_, thick, _, _, _, _} = gate
  thick

# How far the frame and the body reach together.
def reach(+gate: Gate, +body: Nat) -> Nat:
  Nat.add(body, thick(gate))

def blocks(gate: Gate, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat) -> List<&2, D.Block>:
  Gate{+wide, +thick, +base, +joined, +room, +top} = gate
  R.frame(x_axis, R.edge(x_axis, a, b, half), half, wide, thick, base, joined, room, top)

def Passed(+gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat) -> Data:
  W.Swept(Nat.add(half, half), blocks(gate, x_axis, a, b, half), V.tile_spot(x_axis, False{}, a, b), x_axis, H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, tall)

# ---------------- One move in the frame ----------------

# On the whole move the head isn't above `low`, or the feet aren't below `high`.
def Clear(+y: Nat, +z: Nat, +tall: Nat, +low: Nat, +high: Nat) -> Data:
  F.One(F.Le(Nat.add(Nat.max(y, z), tall), low), F.Le(high, Nat.min(y, z)))

def clear.or(+y: Nat, +z: Nat, +tall: Nat, +low: Nat, +high: Nat, c: F.One(F.Le(Nat.add(Nat.max(y, z), tall), low), F.No(Nat.is_le(Nat.add(Nat.max(y, z), tall), low))), d: F.One(F.Le(high, Nat.min(y, z)), F.No(Nat.is_le(high, Nat.min(y, z)))),
    bad: B.Lt(Nat.min(y, z), high) -> B.Lt(low, Nat.add(Nat.max(y, z), tall)) -> Empty) -> Clear(y, z, tall, low, high):
  match c d:
    case Inl{under} _:
      Inl{under}
    case Inr{_} Inl{over}:
      Inr{over}
    case Inr{+no} Inr{+nor}:
      Empty.absurd(Clear(y, z, tall, low, high), bad(B.more(high, Nat.min(y, z), nor), B.more(Nat.add(Nat.max(y, z), tall), low, no)))

def met(gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat, +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +in: E.InFrame(half, reach(gate, body), g, W.last(long, g)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), yes: F.Yes(H.asked(blocks(gate, x_axis, a, b, half), plan, x_axis, a, b, half, body, tall, long, g)),
    +under: B.Lt(Nat.min(H.early(plan, x_axis, a, b, half, body, long, g), H.late(plan, x_axis, a, b, half, body, long, g)), high(gate, half)),
    +over: B.Lt(low(gate, half, body), Nat.add(Nat.max(H.early(plan, x_axis, a, b, half, body, long, g), H.late(plan, x_axis, a, b, half, body, long, g)), tall))) -> Empty:
  match gate:
    case Gate{+wide, +thick, +base, +joined, +room, +top}:
      +y = H.early(plan, x_axis, a, b, half, body, long, g)
      +z = H.late(plan, x_axis, a, b, half, body, long, g)
      R.met(x_axis, a, b, half, body, wide, thick, base, joined, room, top, g, W.last(long, g), Nat.min(y, z), Nat.add(Nat.max(y, z), tall), space, thin, in, less, yes, (under, over))

def clear(+gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body),
    +on: F.Le(W.last(long, g), Nat.add(half, half)), +in: E.InFrame(half, reach(gate, body), g, W.last(long, g)), +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall)) ->
    Clear(H.early(plan, x_axis, a, b, half, body, long, g), H.late(plan, x_axis, a, b, half, body, long, g), tall, low(gate, half, body), high(gate, half)):
  +y = H.early(plan, x_axis, a, b, half, body, long, g)
  +z = H.late(plan, x_axis, a, b, half, body, long, g)
  +xs = blocks(gate, x_axis, a, b, half)
  clear.or(y, z, tall, low(gate, half, body), high(gate, half), F.order(Nat.add(Nat.max(y, z), tall), low(gate, half, body)), F.order(high(gate, half), Nat.min(y, z)),
    +under => +over => met(gate, plan, x_axis, a, b, half, body, tall, long, g, space, thin, in, less,
      {%H.step_is(xs, plan, x_axis, a, b, half, body, tall, long, g, fits, on) : F.Yes(_)
        W.free(Nat.add(half, half), xs, V.tile_spot(x_axis, False{}, a, b), x_axis, H.one(plan, x_axis, a, b, half, body), H.two(plan, x_axis, a, b, half, body), half, body, tall, long, g, on, all) :
        F.Yes(H.asked(xs, plan, x_axis, a, b, half, body, tall, long, g))}, under, over))

# ---------------- From one move to the next ----------------

# The feet at `y` are under the bar, or else over the frame.
def Side(under: Bool, +tall: Nat, +low: Nat, +high: Nat, +y: Nat) -> Data:
  match under:
    case True{}:
      F.Le(Nat.add(y, tall), low)
    case False{}:
      F.Le(high, y)

def carry(under: Bool, +tall: Nat, +low: Nat, +high: Nat, +y: Nat, +z: Nat, +less: B.Lt(low, high), +here: Side(under, tall, low, high, y), c: Clear(y, z, tall, low, high)) -> Side(under, tall, low, high, z):
  match under c:
    case True{} Inl{+all}:
      +m = Nat.max(y, z)
      A.le([low, z, tall, m], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (all, (T.right_max(y, z), Unit{})), {==})
    case True{} Inr{+all}:
      +m = Nat.min(y, z)
      Empty.absurd(F.Le(Nat.add(z, tall), low), A.le([high, m, y, tall, low], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}},
        A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{3n}}, G.V{4n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{4n}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.V{3n},
        (all, (C.low_left(y, z), (here, (less, Unit{})))), {==}))
    case False{} Inl{+all}:
      +m = Nat.max(y, z)
      Empty.absurd(F.Le(high, z), A.le([m, tall, low, y, high], [A.Hint{G.L{1n}, G.A{G.V{0n}, G.V{1n}}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}},
        A.Hint{G.L{1n}, G.V{4n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{4n}}], G.L{1n}, G.L{0n}, 0n, G.V{1n},
        (all, (T.left_max(y, z), (here, (less, Unit{})))), {==}))
    case False{} Inr{+all}:
      +m = Nat.min(y, z)
      A.le([z, high, m], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (all, (C.low_right(y, z), Unit{})), {==})

# Which of the two it is shows where the body comes to the frame.
def start_side(+tall: Nat, +low: Nat, +high: Nat, +y: Nat, +z: Nat, c: F.One(F.Le(Nat.add(y, tall), low), F.No(Nat.is_le(Nat.add(y, tall), low))), d: Clear(y, z, tall, low, high)) -> Side(Nat.is_le(Nat.add(y, tall), low), tall, low, high, y):
  match c d:
    case Inl{+yes} _:
      %Equal.sym(Bool, Nat.is_le(Nat.add(y, tall), low), True{}, F.true(Nat.is_le(Nat.add(y, tall), low), yes)) : Side(_, tall, low, high, y)
      yes
    case Inr{+no} Inl{+all}:
      +m = Nat.max(y, z)
      Empty.absurd(Side(Nat.is_le(Nat.add(y, tall), low), tall, low, high, y),
        B.clash(Nat.is_le(Nat.add(y, tall), low), A.le([low, y, tall, m], [A.Hint{G.L{1n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}],
          G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n}, (all, (T.left_max(y, z), Unit{})), {==}), no))
    case Inr{+no} Inr{+all}:
      +m = Nat.min(y, z)
      %Equal.sym(Bool, Nat.is_le(Nat.add(y, tall), low), False{}, F.false(Nat.is_le(Nat.add(y, tall), low), no)) : Side(_, tall, low, high, y)
      A.le([y, high, m], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (all, (C.low_left(y, z), Unit{})), {==})

# ---------------- Every place in the frame ----------------

def Both(+under: Bool, +gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +g: Nat) -> Data:
  F.Both(Side(under, tall, low(gate, half, body), high(gate, half), H.before(plan, x_axis, a, b, half, body, g)), Side(under, tall, low(gate, half, body), high(gate, half), H.after(plan, x_axis, a, b, half, body, g)))

def rim_both(+under: Bool, +gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +g: Nat, +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)), +rim: H.Rim(half, body, thick(gate), g),
    +one: Side(under, tall, low(gate, half, body), high(gate, half), H.before(plan, x_axis, a, b, half, body, g))) -> Both(under, gate, plan, x_axis, a, b, half, body, tall, g):
  (one, %H.rim_flat(plan, x_axis, a, b, half, body, thick(gate), g, thin, solid, rim) : Side(under, tall, low(gate, half, body), high(gate, half), _)
    one)

# The first place, where the body comes to the frame.
def first(+gate: Gate, +half: Nat, +body: Nat) -> Nat:
  Nat.sub(half, reach(gate, body))

def first_is(+gate: Gate, +half: Nat, +body: Nat, +space: F.Le(reach(gate, body), half)) -> F.Same(Nat.add(reach(gate, body), first(gate, half, body)), half):
  Q.gap(reach(gate, body), half, space)

def next.on(+k: Nat, +under: Bool, +gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall), +on: F.Le(1n+k, Nat.add(reach(gate, body), reach(gate, body))), +h: Nat, +at: F.Same(h, 1n+Nat.add(k, first(gate, half, body))),
    c: F.One(B.Lt(1n+k, Nat.add(reach(gate, body), reach(gate, body))), F.No(Nat.is_le(2n+k, Nat.add(reach(gate, body), reach(gate, body))))),
    +one: Side(under, tall, low(gate, half, body), high(gate, half), H.before(plan, x_axis, a, b, half, body, h))) -> Both(under, gate, plan, x_axis, a, b, half, body, tall, h):
  match c:
    case Inl{+more}:
      +r = reach(gate, body)
      +o = first(gate, half, body)
      +begins = first_is(gate, half, body, space)
      (one, carry(under, tall, low(gate, half, body), high(gate, half), H.before(plan, x_axis, a, b, half, body, h), H.after(plan, x_axis, a, b, half, body, h), less, one,
        clear(gate, plan, x_axis, a, b, half, body, tall, False{}, h, fits, space, thin,
          A.le([half, h, k, o, r], [A.Hint{G.L{1n}, G.V{1n}, G.A{G.L{1n}, G.A{G.V{2n}, G.V{3n}}}}, A.Hint{G.L{2n}, G.A{G.V{4n}, G.V{3n}}, G.V{0n}},
          A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.L{1n}, G.V{2n}}}, G.A{G.V{4n}, G.V{4n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.A{G.L{1n}, G.V{3n}},
          (A.up(h, Nat.add(1n, Nat.add(k, o)), at), (A.up(Nat.add(r, o), half, begins), (more, Unit{}))), {==}),
          (A.le([h, r, half, k, o], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{3n}, G.V{4n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{1n}, G.V{4n}}}],
            G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.V{3n}, (A.down(h, Nat.add(1n, Nat.add(k, o)), at), (A.down(Nat.add(r, o), half, begins), Unit{})), {==}),
            A.le([half, r, h, k, o], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.L{1n}, G.A{G.V{3n}, G.V{4n}}}}, A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{4n}}, G.V{0n}},
            A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.L{1n}, G.V{3n}}}, G.A{G.V{1n}, G.V{1n}}}], G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
            (A.up(h, Nat.add(1n, Nat.add(k, o)), at), (A.up(Nat.add(r, o), half, begins), (more, Unit{}))), {==})), less, all)))
    case Inr{+no}:
      +r = reach(gate, body)
      +o = first(gate, half, body)
      +begins = first_is(gate, half, body, space)
      +last = B.more(2n+k, Nat.add(r, r), no)
      +end = A.both(1n+k, Nat.add(r, r), on, A.le([k, r], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.A{G.V{1n}, G.V{1n}}}, G.A{G.L{2n}, G.V{0n}}}], G.A{G.V{1n}, G.V{1n}},
        G.A{G.L{1n}, G.V{0n}}, 0n, G.L{0n}, (last, Unit{}), {==}))
      rim_both(under, gate, plan, x_axis, a, b, half, body, tall, h, thin, solid, Inr{A.same([half, r, h, k, o],
        [A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.A{G.L{1n}, G.A{G.V{3n}, G.V{4n}}}}, A.Even{G.L{1n}, G.L{0n}, G.A{G.V{1n}, G.V{4n}}, G.V{0n}},
        A.Even{G.L{1n}, G.L{0n}, G.A{G.L{1n}, G.V{3n}}, G.A{G.V{1n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, (at, (begins, (end, Unit{}))), {==})}, one)

def next(+k: Nat, +under: Bool, +gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall), +on: F.Le(1n+k, Nat.add(reach(gate, body), reach(gate, body))),
    here: Both(under, gate, plan, x_axis, a, b, half, body, tall, Nat.add(k, first(gate, half, body)))) -> Both(under, gate, plan, x_axis, a, b, half, body, tall, 1n+Nat.add(k, first(gate, half, body))):
  (_, +there) = here
  +r = reach(gate, body)
  +o = first(gate, half, body)
  +g = Nat.add(k, o)
  +begins = first_is(gate, half, body, space)
  next.on(k, under, gate, plan, x_axis, a, b, half, body, tall, fits, space, thin, solid, less, all, on, 1n+g, A.is_same(1n+g, 1n+g, {==}), F.order(2n+k, Nat.add(r, r)),
    carry(under, tall, low(gate, half, body), high(gate, half), H.after(plan, x_axis, a, b, half, body, g), H.before(plan, x_axis, a, b, half, body, 1n+g), less, there,
      clear(gate, plan, x_axis, a, b, half, body, tall, True{}, g, fits, space, thin, A.le([half, k, o, r],
        [A.Hint{G.L{2n}, G.A{G.V{3n}, G.V{2n}}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{3n}, G.V{3n}}}], G.A{G.L{1n}, G.A{G.V{1n}, G.V{2n}}},
        G.A{G.V{0n}, G.V{0n}}, 0n, G.V{2n}, (A.up(Nat.add(r, o), half, begins), (on, Unit{})), {==}),
        (A.le([k, o, r, half], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{2n}, G.V{1n}}}], G.A{G.L{1n}, G.V{3n}}, G.A{G.A{G.L{1n}, G.A{G.V{0n}, G.V{1n}}}, G.V{2n}}, 0n, G.V{0n},
          (A.down(Nat.add(r, o), half, begins), Unit{}), {==}), A.le([half, r, k, o], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{3n}}, G.V{0n}},
          A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.A{G.V{1n}, G.V{1n}}}], G.A{G.L{1n}, G.A{G.V{2n}, G.V{3n}}}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
          (A.up(Nat.add(r, o), half, begins), (on, Unit{})), {==})), less, all)))

def chain(k: Nat, +under: Bool, +gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall), +on: F.Le(k, Nat.add(reach(gate, body), reach(gate, body))),
    +begin: Both(under, gate, plan, x_axis, a, b, half, body, tall, first(gate, half, body))) -> Both(under, gate, plan, x_axis, a, b, half, body, tall, Nat.add(k, first(gate, half, body))):
  match k:
    case 0n:
      begin
    case 1n+j:
      +j = j
      +r = reach(gate, body)
      next(j, under, gate, plan, x_axis, a, b, half, body, tall, fits, space, thin, solid, less, all, on,
        chain(j, under, gate, plan, x_axis, a, b, half, body, tall, fits, space, thin, solid, less, all,
          A.le([r, j], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (on, Unit{}), {==}), begin))

# Whether the body goes under the bar, and not over the frame.
def goes_under(+gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  Nat.is_le(Nat.add(H.after(plan, x_axis, a, b, half, body, first(gate, half, body)), tall), low(gate, half, body))

def begin(+gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall)) -> Both(goes_under(gate, plan, x_axis, a, b, half, body, tall), gate, plan, x_axis, a, b, half, body, tall, first(gate, half, body)):
  +r = reach(gate, body)
  +t = thick(gate)
  +o = first(gate, half, body)
  +begins = first_is(gate, half, body, space)
  +y = H.after(plan, x_axis, a, b, half, body, o)
  +under = goes_under(gate, plan, x_axis, a, b, half, body, tall)
  +there = start_side(tall, low(gate, half, body), high(gate, half), y, H.before(plan, x_axis, a, b, half, body, 1n+o), F.order(Nat.add(y, tall), low(gate, half, body)),
    clear(gate, plan, x_axis, a, b, half, body, tall, True{}, o, fits, space, thin, A.le([half, o, body, t],
      [A.Hint{G.L{2n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{1n}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{2n}}], G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}, 0n,
      G.A{G.A{G.V{1n}, G.V{2n}}, G.M{G.L{2n}, G.V{3n}}}, (A.up(Nat.add(Nat.add(body, t), o), half, begins), (thin, Unit{})), {==}),
      (A.le([o, body, t, half], [A.Hint{G.L{1n}, G.V{3n}, G.A{G.A{G.V{1n}, G.V{2n}}, G.V{0n}}}], G.A{G.L{1n}, G.V{3n}}, G.A{G.A{G.L{1n}, G.V{0n}}, G.A{G.V{1n}, G.V{2n}}},
        0n, G.L{0n}, (A.down(Nat.add(Nat.add(body, t), o), half, begins), Unit{}), {==}),
        A.le([half, body, t, o], [A.Hint{G.L{1n}, G.A{G.A{G.V{1n}, G.V{2n}}, G.V{3n}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{1n}}], G.A{G.L{1n}, G.V{3n}},
        G.A{G.V{0n}, G.A{G.V{1n}, G.V{2n}}}, 0n, G.A{G.V{1n}, G.M{G.L{2n}, G.V{2n}}}, (A.up(Nat.add(Nat.add(body, t), o), half, begins), (thin, Unit{})), {==})), less,
        all))
  (%Equal.sym(Nat, H.before(plan, x_axis, a, b, half, body, o), y, H.rim_flat(plan, x_axis, a, b, half, body, t, o, thin, solid,
    Inl{A.same([half, o, body, t], [A.Even{G.L{1n}, G.L{0n}, G.A{G.A{G.V{2n}, G.V{3n}}, G.V{1n}}, G.V{0n}}], G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}, 0n,
    (begins, Unit{}), {==})})) : Side(under, tall, low(gate, half, body), high(gate, half), _)
    there, there)

# So it does one of the two all the way through.
def through(+gate: Gate, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +g: Nat, +fits: F.Le(1n+body, half), +space: F.Le(reach(gate, body), half), +thin: F.Le(1n, body), +solid: F.Le(1n, thick(gate)),
    +less: B.Lt(low(gate, half, body), high(gate, half)), +all: Passed(gate, plan, x_axis, a, b, half, body, tall), +from: F.Le(half, Nat.add(g, reach(gate, body))), +to: F.Le(g, Nat.add(half, reach(gate, body)))) ->
    Both(goes_under(gate, plan, x_axis, a, b, half, body, tall), gate, plan, x_axis, a, b, half, body, tall, g):
  +r = reach(gate, body)
  +o = first(gate, half, body)
  +begins = first_is(gate, half, body, space)
  +k = Nat.sub(g, o)
  +gap = Q.gap(o, g, A.le([g, o, r, half], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{0n}, G.V{2n}}}], G.V{1n}, G.V{0n}, 0n,
    G.L{0n}, (A.up(Nat.add(r, o), half, begins), (from, Unit{})), {==}))
  +under = goes_under(gate, plan, x_axis, a, b, half, body, tall)
  %A.equal(Nat.add(k, o), g, A.same([g, k, o], [A.Even{G.L{1n}, G.L{0n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, (gap, Unit{}),
    {==})) : Both(under, gate, plan, x_axis, a, b, half, body, tall, _)
  chain(k, under, gate, plan, x_axis, a, b, half, body, tall, fits, space, thin, solid, less, all,
    A.le([r, k, o, g, half], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{4n}, G.A{G.V{0n}, G.V{2n}}},
    A.Hint{G.L{1n}, G.V{3n}, G.A{G.V{4n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{0n},
    (A.up(Nat.add(o, k), g, gap), (A.down(Nat.add(r, o), half, begins), (to, Unit{}))), {==}),
    begin(gate, plan, x_axis, a, b, half, body, tall, fits, space, thin, solid, less, all))
