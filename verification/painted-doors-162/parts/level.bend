import Base
import ../../highest-support-162/subject.bend as S
import ../../painted-map-162/map.bend as P
import ../../painted-map-162/subject.bend as M
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/under.bend as U
import ../../painted-map-162/parts/way.bend as V
import ../../painted-map-162/parts/jump.bend as J
import ../../painted-map-162/parts/rise.bend as R
import ../../painted-map-162/parts/room.bend as K
import ../../painted-map-162/parts/group.bend as I
import ../subject.bend as D
import ./bits.bend as B
import ./lines.bend as E
import ./moves.bend as W

# How high the feet are just before and just after each place on the way from tile `a` of row `b`
# to the next one, and the model's moves in these heights.

def one(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  V.floors(plan, x_axis, False{}, a, b, half, body)

def two(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat) -> List<&2, S.Patch>:
  V.floors(plan, x_axis, True{}, a, b, half, body)

def value(m: Maybe<&2, Nat>) -> Nat:
  match m:
    case Some{y}:
      y
    case None{}:
      0n

def before(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  value(M.before(one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g))

def after(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat) -> Nat:
  value(M.after(one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g))

# ---------------- There always are such heights ----------------

def some_early(a: Bool, b: Bool, y: Maybe<&2, Nat>, z: Maybe<&2, Nat>, has: I.If(a, K.IsSome(y)), too: I.If(b, K.IsSome(z)), some: F.Yes(a || b)) -> K.IsSome(J.early(a, b, y, z)):
  match a b y z:
    case True{} True{} None{} z:
      Empty.absurd(K.IsSome(J.early(True{}, True{}, None{}, z)), has)
    case True{} False{} None{} z:
      has
    case True{} True{} Some{y} None{}:
      Unit{}
    case True{} True{} Some{y} Some{z}:
      Unit{}
    case True{} False{} Some{y} z:
      Unit{}
    case False{} True{} y None{}:
      too
    case False{} True{} y Some{z}:
      Unit{}
    case False{} False{} y z:
      some

def weaker(-a: Data, b: Bool, c: Bool, bc: F.Yes(b) -> F.Yes(c), if: I.If(c, a)) -> I.If(b, a):
  match b c:
    case True{} True{}:
      if
    case True{} False{}:
      Empty.absurd(a, bc(Unit{}))
    case False{} c:
      Unit{}

def before_some(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(g, Nat.add(half, half))) ->
    K.IsSome(M.before(one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g)):
  +back = Nat.sub(Nat.add(half, g), body)
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  +y = K.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = K.top(plan, x_axis, True{}, a, b, half, body, g)
  +xs = one(plan, x_axis, a, b, half, body)
  +ys = two(plan, x_axis, a, b, half, body)
  %Equal.sym(Maybe<&2, Nat>, M.before(xs, ys, half, body, g), J.early(Nat.is_le(g, far), Nat.is_lt(half, front), y, z), R.scan_both(Nat.is_le(g, far), Nat.is_lt(half, front), xs, ys, back, Nat.add(back, Nat.add(body, body)))) :
    K.IsSome(_)
  some_early(Nat.is_le(g, far), Nat.is_lt(half, front), y, z, K.first_top(plan, x_axis, a, b, half, body, g, fits),
    weaker(K.IsSome(z), Nat.is_lt(half, front), Nat.is_le(half, front), yes => K.less_le(half, front, yes), K.second_top(plan, x_axis, a, b, half, body, g, fits, on)), K.some_tile(half, body, g))

def after_some(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(g, Nat.add(half, half))) ->
    K.IsSome(M.after(one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g)):
  +back = Nat.sub(Nat.add(half, g), body)
  +far = Nat.add(half, body)
  +front = Nat.add(g, body)
  +y = K.top(plan, x_axis, False{}, a, b, half, body, g)
  +z = K.top(plan, x_axis, True{}, a, b, half, body, g)
  +xs = one(plan, x_axis, a, b, half, body)
  +ys = two(plan, x_axis, a, b, half, body)
  %Equal.sym(Maybe<&2, Nat>, M.after(xs, ys, half, body, g), J.early(Nat.is_lt(g, far), Nat.is_le(half, front), y, z), R.scan_both(Nat.is_lt(g, far), Nat.is_le(half, front), xs, ys, back, Nat.add(back, Nat.add(body, body)))) :
    K.IsSome(_)
  some_early(Nat.is_lt(g, far), Nat.is_le(half, front), y, z, weaker(K.IsSome(y), Nat.is_lt(g, far), Nat.is_le(g, far), yes => K.less_le(g, far, yes), K.first_top(plan, x_axis, a, b, half, body, g, fits)),
    K.second_top(plan, x_axis, a, b, half, body, g, fits, on), K.some_tile2(half, body, g))

# ---------------- One move ----------------

# The height at the start of a move and the one at its end.
def early(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, long: Bool, +g: Nat) -> Nat:
  match long:
    case True{}:
      after(plan, x_axis, a, b, half, body, g)
    case False{}:
      before(plan, x_axis, a, b, half, body, g)

def late(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, long: Bool, +g: Nat) -> Nat:
  match long:
    case True{}:
      before(plan, x_axis, a, b, half, body, 1n+g)
    case False{}:
      after(plan, x_axis, a, b, half, body, g)

def lift(+y: Nat, +z: Nat) -> P.Lift:
  P.Lift{Nat.min(y, z), Nat.max(y, z)}

def two_heights(m: Maybe<&2, Nat>, n: Maybe<&2, Nat>, one: K.IsSome(m), other: K.IsSome(n)) -> {M.heights(m, n) == Some{lift(value(m), value(n))} : Maybe<&2, P.Lift>}:
  match m n:
    case Some{+y} Some{+z}:
      {==}
    case None{} n:
      Empty.absurd({M.heights(None{}, n) == Some{lift(0n, value(n))} : Maybe<&2, P.Lift>}, one)
    case Some{y} None{}:
      Empty.absurd({M.heights(Some{y}, None{}) == Some{lift(y, 0n)} : Maybe<&2, P.Lift>}, other)

def passed_is(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, long: Bool, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(W.last(long, g), Nat.add(half, half))) ->
    {W.passed(long, one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g) ==
      Some{lift(early(plan, x_axis, a, b, half, body, long, g), late(plan, x_axis, a, b, half, body, long, g))} : Maybe<&2, P.Lift>}:
  match long:
    case True{}:
      +xs = one(plan, x_axis, a, b, half, body)
      +ys = two(plan, x_axis, a, b, half, body)
      two_heights(M.after(xs, ys, half, body, g), M.before(xs, ys, half, body, 1n+g), after_some(plan, x_axis, a, b, half, body, g, fits,
        A.le([half, g], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.V{0n}, G.V{0n}}}], G.V{1n}, G.A{G.V{0n}, G.V{0n}}, 0n, G.L{1n}, (on, Unit{}), {==})),
        before_some(plan, x_axis, a, b, half, body, 1n+g, fits, on))
    case False{}:
      +xs = one(plan, x_axis, a, b, half, body)
      +ys = two(plan, x_axis, a, b, half, body)
      two_heights(M.before(xs, ys, half, body, g), M.after(xs, ys, half, body, g), before_some(plan, x_axis, a, b, half, body, g, fits, on), after_some(plan, x_axis, a, b, half, body, g, fits, on))

def center(+x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +g: Nat) -> P.Spot:
  U.spot(x_axis, E.along(a, half, g), E.middle(b, half))

def body_is(x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +g: Nat) -> {M.body_at(V.tile_spot(x_axis, False{}, a, b), x_axis, half, g) == center(x_axis, a, b, half, g) : P.Spot}:
  match x_axis:
    case True{}:
      {==}
    case False{}:
      {==}

def step(+blocks: List<&2, D.Block>, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat) -> Bool:
  W.step(blocks, V.tile_spot(x_axis, False{}, a, b), x_axis, one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, tall, long, g)

# What the model asks on one move.
def asked(+blocks: List<&2, D.Block>, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat) -> Bool:
  +y = early(plan, x_axis, a, b, half, body, long, g)
  +z = late(plan, x_axis, a, b, half, body, long, g)
  D.misses_all(blocks, center(x_axis, a, b, half, g), center(x_axis, a, b, half, W.last(long, g)), body, Nat.min(y, z), Nat.add(Nat.max(y, z), tall))

def step_is(+blocks: List<&2, D.Block>, +plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +tall: Nat, +long: Bool, +g: Nat, +fits: F.Le(1n+body, half), +on: F.Le(W.last(long, g), Nat.add(half, half))) ->
    {step(blocks, plan, x_axis, a, b, half, body, tall, long, g) == asked(blocks, plan, x_axis, a, b, half, body, tall, long, g) : Bool}:
  +start = V.tile_spot(x_axis, False{}, a, b)
  +goal = asked(blocks, plan, x_axis, a, b, half, body, tall, long, g)
  +h = W.passed(long, one(plan, x_axis, a, b, half, body), two(plan, x_axis, a, b, half, body), half, body, g)
  %Equal.sym(P.Spot, M.body_at(start, x_axis, half, g), center(x_axis, a, b, half, g), body_is(x_axis, a, b, half, g)) :
    {D.move(blocks, _, M.body_at(start, x_axis, half, W.last(long, g)), body, tall, h) == goal : Bool}
  %Equal.sym(P.Spot, M.body_at(start, x_axis, half, W.last(long, g)), center(x_axis, a, b, half, W.last(long, g)), body_is(x_axis, a, b, half, W.last(long, g))) :
    {D.move(blocks, center(x_axis, a, b, half, g), _, body, tall, h) == goal : Bool}
  %Equal.sym(Maybe<&2, P.Lift>, h, Some{lift(early(plan, x_axis, a, b, half, body, long, g), late(plan, x_axis, a, b, half, body, long, g))}, passed_is(plan, x_axis, a, b, half, body, long, g, fits, on)) :
    {D.move(blocks, center(x_axis, a, b, half, g), center(x_axis, a, b, half, W.last(long, g)), body, tall, _) == goal : Bool}
  {==}

# ---------------- Where the height doesn't change at once ----------------

def apart(+a: Nat, +b: Nat, c: F.One(F.Yes(Nat.is_eq(a, b)), F.No(Nat.is_eq(a, b))), less: F.One(B.Lt(a, b), B.Lt(b, a))) -> J.Apart(a, b):
  match c less:
    case Inr{no} _:
      no
    case Inl{+same} Inl{+ab}:
      Empty.absurd(J.Apart(a, b), A.le([a, b], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{0n}}, G.V{1n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
        (A.down(a, b, same), (ab, Unit{})), {==}))
    case Inl{+same} Inr{+ba}:
      Empty.absurd(J.Apart(a, b), A.le([a, b], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
        (A.up(a, b, same), (ba, Unit{})), {==}))

def flat_at(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +g: Nat, one_test: {Nat.is_le(g, Nat.add(half, body)) == Nat.is_lt(g, Nat.add(half, body)) : Bool},
    other_test: {Nat.is_le(half, Nat.add(g, body)) == Nat.is_lt(half, Nat.add(g, body)) : Bool}) -> {before(plan, x_axis, a, b, half, body, g) == after(plan, x_axis, a, b, half, body, g) : Nat}:
  +xs = one(plan, x_axis, a, b, half, body)
  +ys = two(plan, x_axis, a, b, half, body)
  %one_test : {before(plan, x_axis, a, b, half, body, g) == value(M.base(M.join(M.only(_, xs), M.only(Nat.is_le(half, Nat.add(g, body)), ys)), half, body, g)) : Nat}
  %other_test : {value(M.base(M.join(M.only(Nat.is_le(g, Nat.add(half, body)), xs), M.only(_, ys)), half, body, g)) == value(M.base(M.join(M.only(Nat.is_le(g, Nat.add(half, body)), xs), M.only(Nat.is_le(half, Nat.add(g, body)), ys)), half, body, g)) : Nat}
  {==}

# The places where the body comes to a frame and where it leaves it.
def Rim(+half: Nat, +body: Nat, +thick: Nat, +g: Nat) -> Data:
  F.One(F.Same(Nat.add(g, Nat.add(body, thick)), half), F.Same(g, Nat.add(half, Nat.add(body, thick))))

def rim_flat(+plan: P.Plan, +x_axis: Bool, +a: Nat, +b: Nat, +half: Nat, +body: Nat, +thick: Nat, +g: Nat, +thin: F.Le(1n, body), +solid: F.Le(1n, thick), rim: Rim(half, body, thick, g)) -> {before(plan, x_axis, a, b, half, body, g) == after(plan, x_axis, a, b, half, body, g) : Nat}:
  match rim:
    case Inl{+at}:
      +far = Nat.add(half, body)
      +front = Nat.add(g, body)
      flat_at(plan, x_axis, a, b, half, body, g,
        J.same_test(g, far, apart(g, far, F.either(Nat.is_eq(g, far)), Inl{A.le([half, body, g, thick],
          [A.Hint{G.L{1n}, G.A{G.V{2n}, G.A{G.V{1n}, G.V{3n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}], G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n,
          G.M{G.L{2n}, G.V{1n}}, (A.up(Nat.add(g, Nat.add(body, thick)), half, at), (solid, Unit{})), {==})})),
        J.same_test(half, front, apart(half, front, F.either(Nat.is_eq(half, front)), Inr{A.le([half, g, body, thick],
          [A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}], G.A{G.L{1n}, G.A{G.V{1n}, G.V{2n}}}, G.V{0n}, 0n, G.L{0n},
          (A.up(Nat.add(g, Nat.add(body, thick)), half, at), (solid, Unit{})), {==})})))
    case Inr{+at}:
      +far = Nat.add(half, body)
      +front = Nat.add(g, body)
      flat_at(plan, x_axis, a, b, half, body, g,
        J.same_test(g, far, apart(g, far, F.either(Nat.is_eq(g, far)), Inr{A.le([g, half, body, thick],
          [A.Hint{G.L{1n}, G.A{G.V{1n}, G.A{G.V{2n}, G.V{3n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}], G.A{G.L{1n}, G.A{G.V{1n}, G.V{2n}}}, G.V{0n}, 0n, G.L{0n},
          (A.down(g, Nat.add(half, Nat.add(body, thick)), at), (solid, Unit{})), {==})})),
        J.same_test(half, front, apart(half, front, F.either(Nat.is_eq(half, front)), Inl{A.le([g, body, half, thick],
          [A.Hint{G.L{1n}, G.A{G.V{2n}, G.A{G.V{1n}, G.V{3n}}}, G.V{0n}}, A.Hint{G.L{1n}, G.L{1n}, G.V{3n}}], G.A{G.L{1n}, G.V{2n}}, G.A{G.V{0n}, G.V{1n}}, 0n,
          G.M{G.L{2n}, G.V{1n}}, (A.down(g, Nat.add(half, Nat.add(body, thick)), at), (solid, Unit{})), {==})})))
