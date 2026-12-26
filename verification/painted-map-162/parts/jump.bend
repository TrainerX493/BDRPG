import Base
import ../../highest-support-162/subject.bend as S
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ./facts.bend as F
import ./linear.bend as A
import ./algebra.bend as G
import ./at.bend as Q
import ./strip.bend as R
import ./fan.bend as X
import ./corner.bend as K
import ./top.bend as T

# Where the height changes at once. `one` and `two` are the highest floors of the two tiles
# under the body, `at` steps past the center of the first tile.

def kept(yes: Bool, y: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  Bool.pick(Maybe<&2, Nat>, yes, y, None{})

def before(+half: Nat, +body: Nat, +at: Nat, one: Maybe<&2, Nat>, two: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  S.higher(kept(Nat.is_le(at, Nat.add(half, body)), one), kept(Nat.is_lt(half, Nat.add(at, body)), two))

def after(+half: Nat, +body: Nat, +at: Nat, one: Maybe<&2, Nat>, two: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  S.higher(kept(Nat.is_lt(at, Nat.add(half, body)), one), kept(Nat.is_le(half, Nat.add(at, body)), two))

# This height is `y`.
def Is(m: Maybe<&2, Nat>, +y: Nat) -> Data:
  match m:
    case None{}:
      Empty
    case Some{+x}:
      F.Same(x, y)

# ---------------- Two heights in order ----------------

def lt(+a: Nat, +b: Nat, yes: F.Yes(Nat.is_lt(a, b))) -> F.Le(1n+a, b):
  match a b:
    case 0n 0n:
      yes
    case 0n 1n+q:
      F.yes(Nat.is_le(0n, q), O.zero_le(q))
    case 1n+p 0n:
      yes
    case 1n+p 1n+q:
      lt(p, q, yes)

def to_lt(a: Nat, b: Nat, le: F.Le(1n+a, b)) -> F.Yes(Nat.is_lt(a, b)):
  match a b:
    case 0n 0n:
      le
    case 0n 1n+_:
      Unit{}
    case 1n+p 0n:
      le
    case 1n+p 1n+q:
      to_lt(p, q, le)

def not_lt(a: Nat, b: Nat, no: F.No(Nat.is_lt(a, b))) -> F.Le(b, a):
  match a b:
    case 0n 0n:
      Unit{}
    case 0n 1n+_:
      Empty.absurd(F.Le(1n, 0n), no)
    case 1n+_ 0n:
      Unit{}
    case 1n+p 1n+q:
      not_lt(p, q, no)

# ---------------- The lift between two heights ----------------

# One height is `low` and the other `high`, in one order or the other.
def Rose(x: Maybe<&2, Nat>, y: Maybe<&2, Nat>, +low: Nat, +high: Nat) -> Data:
  match x y:
    case Some{+a} Some{+b}:
      F.One(F.Both(F.Same(a, low), F.Both(F.Same(b, high), F.Le(1n+low, high))), F.Both(F.Same(b, low), F.Both(F.Same(a, high), F.Le(1n+low, high))))
    case Some{_} None{}:
      Empty
    case None{} _:
      Empty

def min_is(+a: Nat, +b: Nat, +ab: F.Le(a, b)) -> F.Same(Nat.min(a, b), a):
  +m = Nat.min(a, b)
  A.same([a, m], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (A.both(m, a, K.low_left(a, b), K.low_both(a, a, b, A.refl(a), ab)), Unit{}), {==})

def max_is(+a: Nat, +b: Nat, +ab: F.Le(a, b)) -> F.Same(Nat.max(a, b), b):
  +m = Nat.max(a, b)
  A.same([b, m], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (A.both(m, b, K.high_both(b, a, b, ab, A.refl(b)), T.right_max(a, b)), Unit{}), {==})

def min_other(+a: Nat, +b: Nat, +ab: F.Le(a, b)) -> F.Same(Nat.min(b, a), a):
  +m = Nat.min(b, a)
  A.same([a, m], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (A.both(m, a, K.low_right(b, a), K.low_both(a, b, a, ab, A.refl(a))), Unit{}), {==})

def max_other(+a: Nat, +b: Nat, +ab: F.Le(a, b)) -> F.Same(Nat.max(b, a), b):
  +m = Nat.max(b, a)
  A.same([b, m], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (A.both(m, b, K.high_both(b, b, a, A.refl(b), ab), T.left_max(b, a)), Unit{}), {==})

def Lifts(+x: Nat, +y: Nat, +low: Nat, +high: Nat) -> Type:
  {Bool.pick(Maybe<&2, P.Lift>, Nat.is_lt(x, y), Some{P.Lift{x, y}}, None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def lifts(+low: Nat, +high: Nat, +less: F.Le(1n+low, high)) -> Lifts(low, high, low, high):
  %Equal.sym(Bool, Nat.is_lt(low, high), True{}, F.true(Nat.is_lt(low, high), to_lt(low, high, less))) :
    {Bool.pick(Maybe<&2, P.Lift>, _, Some{P.Lift{low, high}}, None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}
  {==}

def lifts_as(+x: Nat, +y: Nat, +low: Nat, +high: Nat, xl: {low == x : Nat}, yh: {high == y : Nat}, +less: F.Le(1n+low, high)) -> Lifts(x, y, low, high):
  %xl : Lifts(_, y, low, high)
  %yh : Lifts(low, _, low, high)
  lifts(low, high, less)

def back(+a: Nat, +b: Nat, +ab: F.Same(a, b)) -> F.Same(b, a):
  A.same([a, b], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{1n}}], G.V{1n}, G.V{0n}, 0n, (ab, Unit{}), {==})

def rose_lift(x: Maybe<&2, Nat>, y: Maybe<&2, Nat>, +low: Nat, +high: Nat, rose: Rose(x, y, low, high)) ->
    {M.real(M.heights(x, y)) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}:
  match x y rose:
    case Some{+a} Some{+b} Inl{(+al, (+bh, +less))}:
      +ab = A.le([b, a, low, high], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}], G.V{1n},
        G.V{0n}, 0n, G.L{1n}, (A.up(a, low, al), (A.down(b, high, bh), (less, Unit{}))), {==})
      +m = min_is(a, b, ab)
      +n = max_is(a, b, ab)
      lifts_as(Nat.min(a, b), Nat.max(a, b), low, high, A.equal(low, Nat.min(a, b), A.same([Nat.min(a, b), low, a],
        [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}], G.V{1n}, G.V{0n}, 0n, (m, (al, Unit{})), {==})),
        A.equal(high, Nat.max(a, b), A.same([Nat.max(a, b), high, b], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}], G.V{1n},
          G.V{0n}, 0n, (n, (bh, Unit{})), {==})), less)
    case Some{+a} Some{+b} Inr{(+bl, (+ah, +less))}:
      +ba = A.le([a, b, low, high], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}], G.V{1n},
        G.V{0n}, 0n, G.L{1n}, (A.up(b, low, bl), (A.down(a, high, ah), (less, Unit{}))), {==})
      +m = min_other(b, a, ba)
      +n = max_other(b, a, ba)
      lifts_as(Nat.min(a, b), Nat.max(a, b), low, high, A.equal(low, Nat.min(a, b), A.same([Nat.min(a, b), low, b],
        [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}], G.V{1n}, G.V{0n}, 0n, (m, (bl, Unit{})), {==})),
        A.equal(high, Nat.max(a, b), A.same([Nat.max(a, b), high, a], [A.Even{G.L{0n}, G.L{1n}, G.V{0n}, G.V{2n}}, A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}], G.V{1n},
          G.V{0n}, 0n, (n, (ah, Unit{})), {==})), less)
    case Some{_} None{} _:
      Empty.absurd({None{} == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}, rose)
    case None{} _ _:
      Empty.absurd({None{} == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}, rose)

def low_of(l: Maybe<&2, P.Lift>, +other: Nat) -> Nat:
  match l:
    case Some{P.Lift{low, _}}:
      low
    case None{}:
      other

def high_of(l: Maybe<&2, P.Lift>, +other: Nat) -> Nat:
  match l:
    case Some{P.Lift{_, high}}:
      high
    case None{}:
      other

def is_some(l: Maybe<&2, P.Lift>) -> Bool:
  match l:
    case Some{_}:
      True{}
    case None{}:
      False{}

def three(-a: Maybe<&2, P.Lift>, -b: Maybe<&2, P.Lift>, e: {a == b : Maybe<&2, P.Lift>}) ->
    Pair({a == b : Maybe<&2, P.Lift>}, {a == b : Maybe<&2, P.Lift>}):
  %e : Pair({a == _ : Maybe<&2, P.Lift>}, {a == _ : Maybe<&2, P.Lift>})
  ({==}, {==})

def rise(-x: Nat, -y: Nat, -low: Nat, -high: Nat) -> Data:
  F.Both(F.Same(x, low), F.Both(F.Same(y, high), F.Le(1n+x, y)))

def lifted.on(+x: Nat, +y: Nat, +low: Nat, +high: Nat, less: Bool, yes: F.Yes(less) -> F.Le(1n+x, y),
    e: Pair({Bool.pick(Maybe<&2, P.Lift>, less, Some{P.Lift{x, y}}, None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>},
      {Bool.pick(Maybe<&2, P.Lift>, less, Some{P.Lift{x, y}}, None{}) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>})) -> rise(x, y, low, high):
  match less:
    case True{}:
      (one, other) = e
      (A.is_same(x, low, Equal.cong(Maybe<&2, P.Lift>, Nat, l => low_of(l, 0n), Some{P.Lift{x, y}}, Some{P.Lift{low, high}}, one)),
        (A.is_same(y, high, Equal.cong(Maybe<&2, P.Lift>, Nat, l => high_of(l, 0n), Some{P.Lift{x, y}}, Some{P.Lift{low, high}}, other)), yes(Unit{})))
    case False{}:
      (one, _) = e
      Empty.absurd(rise(x, y, low, high), O.false_not_true(Equal.cong(Maybe<&2, P.Lift>, Bool, l => is_some(l), None{}, Some{P.Lift{low, high}}, one)))

def lifted(+x: Nat, +y: Nat, +low: Nat, +high: Nat, e: Lifts(x, y, low, high)) -> rise(x, y, low, high):
  lifted.on(x, y, low, high, Nat.is_lt(x, y), +yes => lt(x, y, yes),
    three(Bool.pick(Maybe<&2, P.Lift>, Nat.is_lt(x, y), Some{P.Lift{x, y}}, None{}), Some{P.Lift{low, high}}, e))

def rose_up(+a: Nat, +b: Nat, +low: Nat, +high: Nat, +ab: F.Le(a, b), r: rise(Nat.min(a, b), Nat.max(a, b), low, high)) -> Rose(Some{a}, Some{b}, low, high):
  (+xl, (+yh, +less)) = r
  +m = min_is(a, b, ab)
  +n = max_is(a, b, ab)
  Inl{(A.same([low, a, Nat.min(a, b)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (m, (xl, Unit{})),
    {==}), (A.same([high, b, Nat.max(a, b)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
    (n, (yh, Unit{})), {==}),
    A.le([high, low, Nat.min(a, b), Nat.max(a, b)], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}},
      A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n}, (less, (A.down(Nat.min(a, b), low, xl), (A.up(Nat.max(a, b), high, yh), Unit{}))),
      {==})))}

def rose_down(+a: Nat, +b: Nat, +low: Nat, +high: Nat, +ba: F.Le(b, a), r: rise(Nat.min(a, b), Nat.max(a, b), low, high)) -> Rose(Some{a}, Some{b}, low, high):
  (+xl, (+yh, +less)) = r
  +m = min_other(b, a, ba)
  +n = max_other(b, a, ba)
  Inr{(A.same([low, b, Nat.min(a, b)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (m, (xl, Unit{})),
    {==}), (A.same([high, a, Nat.max(a, b)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
    (n, (yh, Unit{})), {==}),
    A.le([high, low, Nat.min(a, b), Nat.max(a, b)], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}},
      A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}], G.A{G.L{1n}, G.V{1n}}, G.V{0n}, 0n, G.L{0n}, (less, (A.down(Nat.min(a, b), low, xl), (A.up(Nat.max(a, b), high, yh), Unit{}))),
      {==})))}

def rose_some.on(+a: Nat, +b: Nat, +low: Nat, +high: Nat, c: F.One(F.Le(a, b), F.No(Nat.is_le(a, b))), r: rise(Nat.min(a, b), Nat.max(a, b), low, high)) ->
    Rose(Some{a}, Some{b}, low, high):
  match c:
    case Inl{+ab}:
      rose_up(a, b, low, high, ab, r)
    case Inr{+no}:
      rose_down(a, b, low, high, X.later(a, b, no), r)

def rose_some(+a: Nat, +b: Nat, +low: Nat, +high: Nat, e: Lifts(Nat.min(a, b), Nat.max(a, b), low, high)) -> Rose(Some{a}, Some{b}, low, high):
  rose_some.on(a, b, low, high, F.order(a, b), lifted(Nat.min(a, b), Nat.max(a, b), low, high, e))

def no_lift(-goal: Type, +l: P.Lift, e: {None{} == Some{l} : Maybe<&2, P.Lift>}) -> goal:
  Empty.absurd(goal, O.false_not_true(Equal.cong(Maybe<&2, P.Lift>, Bool, l => is_some(l), None{}, Some{l}, e)))

def lift_rose(x: Maybe<&2, Nat>, y: Maybe<&2, Nat>, +low: Nat, +high: Nat,
    e: {M.real(M.heights(x, y)) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}) -> Rose(x, y, low, high):
  match x y:
    case Some{+a} Some{+b}:
      rose_some(a, b, low, high, e)
    case Some{+a} None{}:
      no_lift(Rose(Some{a}, None{}, low, high), P.Lift{low, high}, e)
    case None{} y:
      no_lift(Rose(None{}, y, low, high), P.Lift{low, high}, e)

# ---------------- Where a lift can be ----------------

def no_le(a: Nat, b: Nat, more: F.Le(1n+b, a)) -> {Nat.is_le(a, b) == False{} : Bool}:
  match a b:
    case 0n b:
      Empty.absurd({Nat.is_le(0n, b) == False{} : Bool}, more)
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      no_le(p, q, more)

def no_lt(a: Nat, b: Nat, more: F.Le(b, a)) -> {Nat.is_lt(a, b) == False{} : Bool}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({Nat.is_lt(0n, 1n+q) == False{} : Bool}, more)
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      no_lt(p, q, more)

# Two different numbers.
def Apart(a: Nat, b: Nat) -> Data:
  F.No(Nat.is_eq(a, b))

def same_test(a: Nat, b: Nat, no: Apart(a, b)) -> {Nat.is_le(a, b) == Nat.is_lt(a, b) : Bool}:
  match a b:
    case 0n 0n:
      Empty.absurd({Nat.is_le(0n, 0n) == Nat.is_lt(0n, 0n) : Bool}, no)
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      same_test(p, q, no)

def less(+a: Nat, +b: Nat, +ab: F.Le(a, b), no: Apart(a, b)) -> F.Le(1n+a, b):
  match a b:
    case 0n 0n:
      Empty.absurd(F.Le(1n, 0n), no)
    case 0n 1n+q:
      F.yes(Nat.is_le(0n, q), O.zero_le(q))
    case 1n+p 0n:
      Empty.absurd(F.Le(2n+p, 0n), ab)
    case 1n+p 1n+q:
      less(p, q, ab, no)

def Tests(-half: Nat, -body: Nat, -at: Nat, -a: Bool, -a2: Bool, -b: Bool, -b2: Bool) -> Type:
  Pair(Pair({Nat.is_le(at, Nat.add(half, body)) == a : Bool}, {Nat.is_lt(at, Nat.add(half, body)) == a2 : Bool}),
    Pair({Nat.is_lt(half, Nat.add(at, body)) == b : Bool}, {Nat.is_le(half, Nat.add(at, body)) == b2 : Bool}))

# The body leaves the first tile here, or comes to the second one, or both, or neither.
def Comes(+half: Nat, +body: Nat, +at: Nat) -> Data:
  F.Same(Nat.add(at, body), half)

def Leaves(+half: Nat, +body: Nat, +at: Nat) -> Data:
  F.Same(at, Nat.add(half, body))

def NotComes(+half: Nat, +body: Nat, +at: Nat) -> Data:
  Apart(Nat.add(at, body), half)

def NotLeaves(+half: Nat, +body: Nat, +at: Nat) -> Data:
  Apart(at, Nat.add(half, body))

def Where(+half: Nat, +body: Nat, +at: Nat) -> Type:
  Or(Pair(F.Both(Comes(half, body, at), Leaves(half, body, at)), Tests(half, body, at, True{}, False{}, False{}, True{})),
    Or(Pair(F.Both(Comes(half, body, at), NotLeaves(half, body, at)), Tests(half, body, at, True{}, True{}, False{}, True{})),
      Or(Pair(F.Both(NotComes(half, body, at), Leaves(half, body, at)), Tests(half, body, at, True{}, False{}, True{}, True{})),
        Pair(F.Both(NotComes(half, body, at), NotLeaves(half, body, at)),
          Tests(half, body, at, Nat.is_lt(at, Nat.add(half, body)), Nat.is_lt(at, Nat.add(half, body)), Nat.is_le(half, Nat.add(at, body)), Nat.is_le(half, Nat.add(at, body)))))))

def eq_swap(a: Nat, b: Nat, no: Apart(a, b)) -> Apart(b, a):
  match a b:
    case 0n 0n:
      no
    case 0n 1n+_:
      Unit{}
    case 1n+_ 0n:
      Unit{}
    case 1n+p 1n+q:
      eq_swap(p, q, no)

def place.on(+half: Nat, +body: Nat, +at: Nat, c: F.One(Comes(half, body, at), NotComes(half, body, at)), d: F.One(Leaves(half, body, at), NotLeaves(half, body, at))) -> Where(half, body, at):
  match c d:
    case Inl{+one} Inl{+two}:
      Inl{((one, two), ((F.true(Nat.is_le(at, Nat.add(half, body)), A.le([half, body, at], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.up(at, Nat.add(half, body), two), Unit{}), {==})),
        no_lt(at, Nat.add(half, body), A.le([at, half, body], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (A.down(at, Nat.add(half, body), two), Unit{}), {==}))),
        (no_lt(half, Nat.add(at, body), A.le([half, at, body], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
          (A.up(Nat.add(at, body), half, one), Unit{}), {==})), F.true(Nat.is_le(half, Nat.add(at, body)),
          A.le([at, body, half], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
          (A.down(Nat.add(at, body), half, one), Unit{}), {==})))))}
    case Inl{+one} Inr{+two}:
      +le = A.le([half, body, at], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.M{G.L{2n}, G.V{1n}},
        (A.up(Nat.add(at, body), half, one), Unit{}), {==})
      Inr{Inl{((one, two), ((F.true(Nat.is_le(at, Nat.add(half, body)), le), F.true(Nat.is_lt(at, Nat.add(half, body)), to_lt(at, Nat.add(half, body), less(at, Nat.add(half, body), le, two)))),
        (no_lt(half, Nat.add(at, body), A.le([half, at, body], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
          (A.up(Nat.add(at, body), half, one), Unit{}), {==})), F.true(Nat.is_le(half, Nat.add(at, body)),
          A.le([at, body, half], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n},
          (A.down(Nat.add(at, body), half, one), Unit{}), {==})))))}}
    case Inr{+one} Inl{+two}:
      +le = A.le([at, body, half], [A.Hint{G.L{1n}, G.A{G.V{2n}, G.V{1n}}, G.V{0n}}], G.V{2n}, G.A{G.V{0n}, G.V{1n}}, 0n, G.M{G.L{2n}, G.V{1n}},
        (A.down(at, Nat.add(half, body), two), Unit{}), {==})
      Inr{Inr{Inl{((one, two), ((F.true(Nat.is_le(at, Nat.add(half, body)), A.le([half, body, at], [A.Hint{G.L{1n}, G.V{2n}, G.A{G.V{0n}, G.V{1n}}}], G.V{2n},
        G.A{G.V{0n}, G.V{1n}}, 0n, G.L{0n}, (A.up(at, Nat.add(half, body), two), Unit{}), {==})),
        no_lt(at, Nat.add(half, body), A.le([at, half, body], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.A{G.V{1n}, G.V{2n}}, G.V{0n}, 0n, G.L{0n},
        (A.down(at, Nat.add(half, body), two), Unit{}), {==}))),
        (F.true(Nat.is_lt(half, Nat.add(at, body)), to_lt(half, Nat.add(at, body), less(half, Nat.add(at, body), le, eq_swap(Nat.add(at, body), half, one)))), F.true(Nat.is_le(half, Nat.add(at, body)), le))))}}}
    case Inr{+one} Inr{+two}:
      Inr{Inr{Inr{((one, two), ((same_test(at, Nat.add(half, body), two), {==}), (Equal.sym(Bool, Nat.is_le(half, Nat.add(at, body)), Nat.is_lt(half, Nat.add(at, body)), same_test(half, Nat.add(at, body), eq_swap(Nat.add(at, body), half, one))), {==})))}}}

def place(+half: Nat, +body: Nat, +at: Nat) -> Where(half, body, at):
  place.on(half, body, at, F.either(Nat.is_eq(Nat.add(at, body), half)), F.either(Nat.is_eq(at, Nat.add(half, body))))

# ---------------- The model's lift is a jump at one of the two places ----------------

def early(a: Bool, b: Bool, one: Maybe<&2, Nat>, two: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  S.higher(kept(a, one), kept(b, two))

def tested(-half: Nat, -body: Nat, -at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, -a: Bool, -a2: Bool, -b: Bool, -b2: Bool, tests: Tests(half, body, at, a, a2, b, b2)) ->
    {Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high) == Rose(early(a, b, one, two), early(a2, b2, one, two), low, high) : Data}:
  ((e, f), (g, h)) = tests
  %e : {Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high) == Rose(early(_, b, one, two), early(a2, b2, one, two), low, high) : Data}
  %f : {Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high) == Rose(early(Nat.is_le(at, Nat.add(half, body)), b, one, two), early(_, b2, one, two), low, high) : Data}
  %g : {Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high) == Rose(early(Nat.is_le(at, Nat.add(half, body)), _, one, two), early(Nat.is_lt(at, Nat.add(half, body)), b2, one, two), low, high) : Data}
  %h : {Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high) == Rose(early(Nat.is_le(at, Nat.add(half, body)), Nat.is_lt(half, Nat.add(at, body)), one, two), early(Nat.is_lt(at, Nat.add(half, body)), _, one, two), low, high) : Data}
  {==}

# From one tile's height up to the other's.
def Up(+one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat) -> Data:
  F.Both(Is(one, low), F.Both(Is(two, high), F.Le(1n+low, high)))

def rose_same(x: Maybe<&2, Nat>, +low: Nat, +high: Nat, rose: Rose(x, x, low, high)) -> Empty:
  match x rose:
    case None{} _:
      rose
    case Some{+a} Inl{(+al, (+ah, +less))}:
      A.le([a, low, high], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{2n}}], G.L{1n}, G.L{0n}, 0n,
        G.L{0n}, (A.up(a, low, al), (A.down(a, high, ah), (less, Unit{}))), {==})
    case Some{+a} Inr{(+al, (+ah, +less))}:
      A.le([a, low, high], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.V{2n}}], G.L{1n}, G.L{0n}, 0n,
        G.L{0n}, (A.up(a, low, al), (A.down(a, high, ah), (less, Unit{}))), {==})

# Up to the higher of two heights, from the lower one: the same as up to the other one.
def up_max(+x: Nat, +y: Nat, +low: Nat, +high: Nat, xl: F.Same(x, low), yh: F.Same(y, high), less: F.Le(1n+low, high)) -> F.Same(Nat.max(x, y), high):
  +xl = xl
  +yh = yh
  +less = less
  +m = max_is(x, y, A.le([y, x, low, high], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}],
    G.V{1n}, G.V{0n}, 0n, G.L{1n}, (A.up(x, low, xl), (A.down(y, high, yh), (less, Unit{}))), {==}))
  A.same([high, Nat.max(x, y), y], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (m, (yh, Unit{})),
    {==})

def max_up.on(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +xl: F.Same(x, low), +mh: F.Same(Nat.max(x, y), high), +less: F.Le(1n+low, high), c: F.One(F.Le(x, y), F.No(Nat.is_le(x, y)))) -> F.Same(y, high):
  match c:
    case Inl{+xy}:
      +m = max_is(x, y, xy)
      A.same([high, y, Nat.max(x, y)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (m, (mh, Unit{})),
        {==})
    case Inr{+no}:
      +m = max_other(y, x, X.later(x, y, no))
      Empty.absurd(F.Same(y, high), A.le([Nat.max(x, y), x, high, low], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}},
        A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.V{2n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
        (A.up(Nat.max(x, y), x, m), (A.down(Nat.max(x, y), high, mh), (A.up(x, low, xl), (less, Unit{})))), {==}))

def max_up(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +xl: F.Same(x, low), +mh: F.Same(Nat.max(x, y), high), +less: F.Le(1n+low, high)) -> F.Same(y, high):
  max_up.on(x, y, low, high, xl, mh, less, F.order(x, y))

def max_flip.on(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +yl: F.Same(y, low), +mh: F.Same(Nat.max(x, y), high), +less: F.Le(1n+low, high), c: F.One(F.Le(x, y), F.No(Nat.is_le(x, y)))) -> F.Same(x, high):
  match c:
    case Inl{+xy}:
      +m = max_is(x, y, xy)
      Empty.absurd(F.Same(x, high), A.le([Nat.max(x, y), y, high, low], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{2n}, G.V{0n}},
        A.Hint{G.L{1n}, G.V{1n}, G.V{3n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{3n}}, G.V{2n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n},
        (A.up(Nat.max(x, y), y, m), (A.down(Nat.max(x, y), high, mh), (A.up(y, low, yl), (less, Unit{})))), {==}))
    case Inr{+no}:
      +m = max_other(y, x, X.later(x, y, no))
      A.same([high, x, Nat.max(x, y)], [A.Even{G.L{0n}, G.L{1n}, G.V{2n}, G.V{1n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, (m, (mh, Unit{})),
        {==})

def max_flip(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +yl: F.Same(y, low), +mh: F.Same(Nat.max(x, y), high), +less: F.Le(1n+low, high)) -> F.Same(x, high):
  +c = F.order(x, y)
  max_flip.on(x, y, low, high, yl, mh, less, c)

# If the higher of the two heights is the lower end, the other end can't be one of them.
def max_low(+x: Nat, +y: Nat, +low: Nat, +high: Nat, +ml: F.Same(Nat.max(x, y), low), +less: F.Le(1n+low, high), c: F.One(F.Same(x, high), F.Same(y, high))) -> Empty:
  match c:
    case Inl{+xh}:
      +a = T.left_max(x, y)
      A.le([x, Nat.max(x, y), low, high], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}},
        A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (a, (A.up(Nat.max(x, y), low, ml), (A.down(x, high, xh), (less, Unit{})))), {==})
    case Inr{+yh}:
      +b = T.right_max(x, y)
      A.le([y, Nat.max(x, y), low, high], [A.Hint{G.L{1n}, G.V{0n}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}},
        A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (b, (A.up(Nat.max(x, y), low, ml), (A.down(y, high, yh), (less, Unit{})))), {==})

def comes_up(+x: Nat, +y: Nat, +low: Nat, +high: Nat, up: Up(Some{x}, Some{y}, low, high)) -> Rose(Some{x}, Some{Nat.max(x, y)}, low, high):
  (+xl, (+yh, +less)) = up
  Inl{(xl, (up_max(x, y, low, high, xl, yh, less), less))}

def leaves_up(+x: Nat, +y: Nat, +low: Nat, +high: Nat, up: Up(Some{y}, Some{x}, low, high)) -> Rose(Some{Nat.max(x, y)}, Some{y}, low, high):
  (+yl, (+xh, +less)) = up
  +m = max_other(y, x, A.le([x, y, low, high], [A.Hint{G.L{1n}, G.V{1n}, G.V{2n}}, A.Hint{G.L{1n}, G.V{3n}, G.V{0n}}, A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{2n}}, G.V{3n}}],
    G.V{1n}, G.V{0n}, 0n, G.L{1n}, (A.up(y, low, yl), (A.down(x, high, xh), (less, Unit{}))), {==}))
  Inr{(yl, (A.same([high, Nat.max(x, y), x], [A.Even{G.L{1n}, G.L{0n}, G.V{1n}, G.V{2n}}, A.Even{G.L{1n}, G.L{0n}, G.V{2n}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n,
    (m, (xh, Unit{})), {==}), less))}

# Just where the body comes to the second tile.
def comes_to(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, up: Up(one, two, low, high)) ->
    Rose(early(True{}, False{}, one, two), early(True{}, True{}, one, two), low, high):
  match one two:
    case Some{+x} Some{+y}:
      comes_up(x, y, low, high, up)
    case None{} two:
      (no, _) = up
      Empty.absurd(Rose(early(True{}, False{}, None{}, two), early(True{}, True{}, None{}, two), low, high), no)
    case Some{x} None{}:
      (_, (no, _)) = up
      Empty.absurd(Rose(Some{x}, Some{x}, low, high), no)

def comes_from(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, rose: Rose(early(True{}, False{}, one, two), early(True{}, True{}, one, two), low, high)) ->
    Up(one, two, low, high):
  match one two rose:
    case Some{+x} Some{+y} Inl{(+xl, (+mh, +less))}:
      (xl, (max_up(x, y, low, high, xl, mh, less), less))
    case Some{+x} Some{+y} Inr{(+ml, (+xh, +less))}:
      Empty.absurd(Up(Some{x}, Some{y}, low, high), max_low(x, y, low, high, ml, less, Inl{xh}))
    case Some{+x} None{} rose:
      Empty.absurd(Up(Some{x}, None{}, low, high), rose_same(Some{x}, low, high, rose))
    case None{} two rose:
      Empty.absurd(Up(None{}, two, low, high), rose)

# Just where it leaves the first.
def leaves_to(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, up: Up(two, one, low, high)) ->
    Rose(early(True{}, True{}, one, two), early(False{}, True{}, one, two), low, high):
  match one two:
    case Some{+x} Some{+y}:
      leaves_up(x, y, low, high, up)
    case None{} two:
      (_, (no, _)) = up
      Empty.absurd(Rose(early(True{}, True{}, None{}, two), early(False{}, True{}, None{}, two), low, high), no)
    case Some{x} None{}:
      (no, _) = up
      Empty.absurd(Rose(Some{x}, None{}, low, high), no)

def leaves_from(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, rose: Rose(early(True{}, True{}, one, two), early(False{}, True{}, one, two), low, high)) ->
    Up(two, one, low, high):
  match one two rose:
    case Some{+x} Some{+y} Inl{(+ml, (+yh, +less))}:
      Empty.absurd(Up(Some{y}, Some{x}, low, high), max_low(x, y, low, high, ml, less, Inr{yh}))
    case Some{+x} Some{+y} Inr{(+yl, (+mh, +less))}:
      (yl, (max_flip(x, y, low, high, yl, mh, less), less))
    case Some{+x} None{} rose:
      Empty.absurd(Up(None{}, Some{x}, low, high), rose)
    case None{} None{} rose:
      Empty.absurd(Up(None{}, None{}, low, high), rose)
    case None{} Some{+y} rose:
      Empty.absurd(Up(Some{y}, None{}, low, high), rose_same(Some{y}, low, high, rose))

# Both at once: the body has no width.
def swaps_to(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, up: F.One(Up(one, two, low, high), Up(two, one, low, high))) ->
    Rose(early(True{}, False{}, one, two), early(False{}, True{}, one, two), low, high):
  match one two up:
    case Some{+x} Some{+y} Inl{up}:
      Inl{up}
    case Some{+x} Some{+y} Inr{up}:
      Inr{up}
    case None{} two Inl{(no, _)}:
      Empty.absurd(Rose(early(True{}, False{}, None{}, two), early(False{}, True{}, None{}, two), low, high), no)
    case None{} two Inr{(_, (no, _))}:
      Empty.absurd(Rose(early(True{}, False{}, None{}, two), early(False{}, True{}, None{}, two), low, high), no)
    case Some{x} None{} Inl{(_, (no, _))}:
      no
    case Some{x} None{} Inr{(no, _)}:
      no

def swaps_from(one: Maybe<&2, Nat>, two: Maybe<&2, Nat>, +low: Nat, +high: Nat, rose: Rose(early(True{}, False{}, one, two), early(False{}, True{}, one, two), low, high)) ->
    F.One(Up(one, two, low, high), Up(two, one, low, high)):
  match one two rose:
    case Some{+x} Some{+y} Inl{up}:
      Inl{up}
    case Some{+x} Some{+y} Inr{up}:
      Inr{up}
    case None{} two rose:
      Empty.absurd(F.One(Up(None{}, two, low, high), Up(two, None{}, low, high)), rose)
    case Some{+x} None{} rose:
      Empty.absurd(F.One(Up(Some{x}, None{}, low, high), Up(None{}, Some{x}, low, high)), rose)

def Turns(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat) -> Data:
  Rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high)

def turns_as(-half: Nat, -body: Nat, -at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, -a: Bool, -a2: Bool, -b: Bool, -b2: Bool,
    tests: Tests(half, body, at, a, a2, b, b2), rose: Rose(early(a, b, one, two), early(a2, b2, one, two), low, high)) -> Turns(half, body, at, one, two, low, high):
  %Equal.sym(Data, Turns(half, body, at, one, two, low, high), Rose(early(a, b, one, two), early(a2, b2, one, two), low, high),
    tested(half, body, at, one, two, low, high, a, a2, b, b2, tests)) : _
  rose

def as_turns(-half: Nat, -body: Nat, -at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, -a: Bool, -a2: Bool, -b: Bool, -b2: Bool,
    tests: Tests(half, body, at, a, a2, b, b2), rose: Turns(half, body, at, one, two, low, high)) -> Rose(early(a, b, one, two), early(a2, b2, one, two), low, high):
  %tested(half, body, at, one, two, low, high, a, a2, b, b2, tests) : _
  rose

def JumpAt(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat) -> Data:
  F.One(F.Both(Comes(half, body, at), Up(one, two, low, high)), F.Both(Leaves(half, body, at), Up(two, one, low, high)))

def turns_jump(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, c: Where(half, body, at),
    rose: Turns(half, body, at, one, two, low, high)) -> JumpAt(half, body, at, one, two, low, high):
  match c:
    case Inl{((+here, +there), tests)}:
      F.by(Up(one, two, low, high), Up(two, one, low, high), JumpAt(half, body, at, one, two, low, high),
        swaps_from(one, two, low, high, as_turns(half, body, at, one, two, low, high, True{}, False{}, False{}, True{}, tests, rose)),
        up => Inl{(here, up)}, up => Inr{(there, up)})
    case Inr{Inl{((+here, _), tests)}}:
      Inl{(here, comes_from(one, two, low, high, as_turns(half, body, at, one, two, low, high, True{}, True{}, False{}, True{}, tests, rose)))}
    case Inr{Inr{Inl{((_, +there), tests)}}}:
      Inr{(there, leaves_from(one, two, low, high, as_turns(half, body, at, one, two, low, high, True{}, False{}, True{}, True{}, tests, rose)))}
    case Inr{Inr{Inr{(_, tests)}}}:
      +a = Nat.is_lt(at, Nat.add(half, body))
      +b = Nat.is_le(half, Nat.add(at, body))
      Empty.absurd(JumpAt(half, body, at, one, two, low, high), rose_same(early(a, b, one, two), low, high,
        as_turns(half, body, at, one, two, low, high, a, a, b, b, tests, rose)))

def not_here(-goal: Type, a: Nat, b: Nat, same: F.Same(a, b), no: Apart(a, b)) -> goal:
  match a b:
    case 0n 0n:
      Empty.absurd(goal, no)
    case 0n 1n+_:
      Empty.absurd(goal, same)
    case 1n+_ 0n:
      Empty.absurd(goal, same)
    case 1n+p 1n+q:
      not_here(goal, p, q, same, no)

def jump_comes(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, c: Where(half, body, at),
    +come: Comes(half, body, at), up: Up(one, two, low, high)) -> Turns(half, body, at, one, two, low, high):
  match c:
    case Inl{(_, tests)}:
      turns_as(half, body, at, one, two, low, high, True{}, False{}, False{}, True{}, tests, swaps_to(one, two, low, high, Inl{up}))
    case Inr{Inl{(_, tests)}}:
      turns_as(half, body, at, one, two, low, high, True{}, True{}, False{}, True{}, tests, comes_to(one, two, low, high, up))
    case Inr{Inr{Inl{((no, _), _)}}}:
      not_here(Turns(half, body, at, one, two, low, high), Nat.add(at, body), half, come, no)
    case Inr{Inr{Inr{((no, _), _)}}}:
      not_here(Turns(half, body, at, one, two, low, high), Nat.add(at, body), half, come, no)

def jump_leaves(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, c: Where(half, body, at),
    +leave: Leaves(half, body, at), up: Up(two, one, low, high)) -> Turns(half, body, at, one, two, low, high):
  match c:
    case Inl{(_, tests)}:
      turns_as(half, body, at, one, two, low, high, True{}, False{}, False{}, True{}, tests, swaps_to(one, two, low, high, Inr{up}))
    case Inr{Inl{((_, no), _)}}:
      not_here(Turns(half, body, at, one, two, low, high), at, Nat.add(half, body), leave, no)
    case Inr{Inr{Inl{(_, tests)}}}:
      turns_as(half, body, at, one, two, low, high, True{}, False{}, True{}, True{}, tests, leaves_to(one, two, low, high, up))
    case Inr{Inr{Inr{((_, no), _)}}}:
      not_here(Turns(half, body, at, one, two, low, high), at, Nat.add(half, body), leave, no)

def jump_turns(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, jump: JumpAt(half, body, at, one, two, low, high)) ->
    Turns(half, body, at, one, two, low, high):
  match jump:
    case Inl{(+here, up)}:
      jump_comes(half, body, at, one, two, low, high, place(half, body, at), here, up)
    case Inr{(+here, up)}:
      jump_leaves(half, body, at, one, two, low, high, place(half, body, at), here, up)

# ---------------- In the model's words ----------------

def Model(-half: Nat, -body: Nat, -at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, -low: Nat, -high: Nat) -> Type:
  {M.real(M.heights(before(half, body, at, one, two), after(half, body, at, one, two))) == Some{P.Lift{low, high}} : Maybe<&2, P.Lift>}

def model_jump(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, e: Model(half, body, at, one, two, low, high)) ->
    JumpAt(half, body, at, one, two, low, high):
  turns_jump(half, body, at, one, two, low, high, place(half, body, at), lift_rose(before(half, body, at, one, two), after(half, body, at, one, two), low, high, e))

def jump_model(+half: Nat, +body: Nat, +at: Nat, +one: Maybe<&2, Nat>, +two: Maybe<&2, Nat>, +low: Nat, +high: Nat, jump: JumpAt(half, body, at, one, two, low, high)) ->
    Model(half, body, at, one, two, low, high):
  rose_lift(before(half, body, at, one, two), after(half, body, at, one, two), low, high, jump_turns(half, body, at, one, two, low, high, jump))
