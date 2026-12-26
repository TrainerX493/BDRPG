import Base
import ../../highest-support-162/order.bend as O
import ../map.bend as P
import ../subject.bend as M
import ../statements.bend as L
import ./facts.bend as F
import ./linear.bend as A
import ./numbers.bend as N
import ./logic.bend as B
import ./sides.bend as D
import ./top.bend as T
import ./paint.bend as I

# Going around a corner along ramps, one way and then the other, the model meets the tiles that
# the statements say ramps lead to there.

# ---------------- The lowest and the highest of up to four heights ----------------

def low_left(+a: Nat, +b: Nat) -> F.Le(Nat.min(a, b), a):
  match a b:
    case 0n b:
      Unit{}
    case 1n+p 0n:
      Unit{}
    case 1n+p 1n+q:
      low_left(p, q)

def low_right(+a: Nat, +b: Nat) -> F.Le(Nat.min(a, b), b):
  match a b:
    case 0n b:
      F.yes(Nat.is_le(0n, b), O.zero_le(b))
    case 1n+p 0n:
      Unit{}
    case 1n+p 1n+q:
      low_right(p, q)

def low_both(+c: Nat, +a: Nat, +b: Nat, ca: F.Le(c, a), cb: F.Le(c, b)) -> F.Le(c, Nat.min(a, b)):
  match c a b:
    case 0n a b:
      F.yes(Nat.is_le(0n, Nat.min(a, b)), O.zero_le(Nat.min(a, b)))
    case 1n+r 0n b:
      ca
    case 1n+r 1n+p 0n:
      cb
    case 1n+r 1n+p 1n+q:
      low_both(r, p, q, ca, cb)

def high_both(+c: Nat, +a: Nat, +b: Nat, ac: F.Le(a, c), bc: F.Le(b, c)) -> F.Le(Nat.max(a, b), c):
  F.yes(Nat.is_le(Nat.max(a, b), c), N.max_le(a, b, c, F.true(Nat.is_le(a, c), ac), F.true(Nat.is_le(b, c), bc)))

# Four heights, and a fifth that is one of them.
def least(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> Nat:
  Nat.min(Nat.min(a, b), Nat.min(c, d))

def most(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> Nat:
  Nat.max(Nat.max(a, b), Nat.max(c, d))

def least1(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(least(a, b, c, d), a):
  A.trans(least(a, b, c, d), Nat.min(a, b), a, low_left(Nat.min(a, b), Nat.min(c, d)), low_left(a, b))

def least2(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(least(a, b, c, d), b):
  A.trans(least(a, b, c, d), Nat.min(a, b), b, low_left(Nat.min(a, b), Nat.min(c, d)), low_right(a, b))

def least3(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(least(a, b, c, d), c):
  A.trans(least(a, b, c, d), Nat.min(c, d), c, low_right(Nat.min(a, b), Nat.min(c, d)), low_left(c, d))

def least4(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(least(a, b, c, d), d):
  A.trans(least(a, b, c, d), Nat.min(c, d), d, low_right(Nat.min(a, b), Nat.min(c, d)), low_right(c, d))

def least_all(+e: Nat, +a: Nat, +b: Nat, +c: Nat, +d: Nat, +ea: F.Le(e, a), +eb: F.Le(e, b), +ec: F.Le(e, c), +ed: F.Le(e, d)) -> F.Le(e, least(a, b, c, d)):
  low_both(e, Nat.min(a, b), Nat.min(c, d), low_both(e, a, b, ea, eb), low_both(e, c, d, ec, ed))

def most1(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(a, most(a, b, c, d)):
  T.via_left(a, Nat.max(a, b), Nat.max(c, d), T.left_max(a, b))

def most2(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(b, most(a, b, c, d)):
  T.via_left(b, Nat.max(a, b), Nat.max(c, d), T.right_max(a, b))

def most3(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(c, most(a, b, c, d)):
  T.via_right(c, Nat.max(a, b), Nat.max(c, d), T.left_max(c, d))

def most4(+a: Nat, +b: Nat, +c: Nat, +d: Nat) -> F.Le(d, most(a, b, c, d)):
  T.via_right(d, Nat.max(a, b), Nat.max(c, d), T.right_max(c, d))

def most_all(+e: Nat, +a: Nat, +b: Nat, +c: Nat, +d: Nat, +ae: F.Le(a, e), +be: F.Le(b, e), +ce: F.Le(c, e), +de: F.Le(d, e)) -> F.Le(most(a, b, c, d), e):
  high_both(e, Nat.max(a, b), Nat.max(c, d), high_both(e, a, b, ae, be), high_both(e, c, d, ce, de))

# The tiles that count: this one, and up to three others.
def seen(yes: Bool, +x: Nat, +h: Nat) -> Nat:
  Bool.pick(Nat, yes, x, h)

def low(+h: Nat, +p: Nat, +q: Nat, +f: Nat, bp: Bool, bq: Bool, bf: Bool) -> Nat:
  least(h, seen(bp, p, h), seen(bq, q, h), seen(bf, f, h))

def high(+h: Nat, +p: Nat, +q: Nat, +f: Nat, bp: Bool, bq: Bool, bf: Bool) -> Nat:
  most(h, seen(bp, p, h), seen(bq, q, h), seen(bf, f, h))

def range(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +bp: Bool, +bq: Bool, +bf: Bool) -> M.Range:
  M.Range{low(h, p, q, f, bp, bq, bf), high(h, p, q, f, bp, bq, bf)}

def low_seen(b: Bool, +e: Nat, +x: Nat, +h: Nat, ex: F.Le(e, x), eh: F.Le(e, h)) -> F.Le(e, seen(b, x, h)):
  match b:
    case True{}:
      ex
    case False{}:
      eh

def high_seen(b: Bool, +e: Nat, +x: Nat, +h: Nat, xe: F.Le(x, e), he: F.Le(h, e)) -> F.Le(seen(b, x, h), e):
  match b:
    case True{}:
      xe
    case False{}:
      he

# In place of `h` in one of the last three positions, or once more.
def put2(+h: Nat, +x: Nat, +c: Nat, +d: Nat, +b: Bool) -> Pair({Nat.min(least(h, seen(b, x, h), c, d), x) == least(h, x, c, d) : Nat}, {Nat.max(most(h, seen(b, x, h), c, d), x) == most(h, x, c, d) : Nat}):
  +y = seen(b, x, h)
  +one = least(h, y, c, d)
  +two = least(h, x, c, d)
  +three = most(h, y, c, d)
  +four = most(h, x, c, d)
  (A.equal(Nat.min(one, x), two, A.both(Nat.min(one, x), two,
      least_all(Nat.min(one, x), h, x, c, d, A.trans(Nat.min(one, x), one, h, low_left(one, x), least1(h, y, c, d)), low_right(one, x),
        A.trans(Nat.min(one, x), one, c, low_left(one, x), least3(h, y, c, d)), A.trans(Nat.min(one, x), one, d, low_left(one, x), least4(h, y, c, d))),
      low_both(two, one, x, least_all(two, h, y, c, d, least1(h, x, c, d), low_seen(b, two, x, h, least2(h, x, c, d), least1(h, x, c, d)), least3(h, x, c, d), least4(h, x, c, d)), least2(h, x, c, d)))),
    A.equal(Nat.max(three, x), four, A.both(Nat.max(three, x), four,
      high_both(four, three, x, most_all(four, h, y, c, d, most1(h, x, c, d), high_seen(b, four, x, h, most2(h, x, c, d), most1(h, x, c, d)), most3(h, x, c, d), most4(h, x, c, d)), most2(h, x, c, d)),
      most_all(Nat.max(three, x), h, x, c, d, T.via_left(h, three, x, most1(h, y, c, d)), T.right_max(three, x), T.via_left(c, three, x, most3(h, y, c, d)), T.via_left(d, three, x, most4(h, y, c, d))))))

def put3(+h: Nat, +x: Nat, +c: Nat, +d: Nat, +b: Bool) -> Pair({Nat.min(least(h, c, seen(b, x, h), d), x) == least(h, c, x, d) : Nat}, {Nat.max(most(h, c, seen(b, x, h), d), x) == most(h, c, x, d) : Nat}):
  +y = seen(b, x, h)
  +one = least(h, c, y, d)
  +two = least(h, c, x, d)
  +three = most(h, c, y, d)
  +four = most(h, c, x, d)
  (A.equal(Nat.min(one, x), two, A.both(Nat.min(one, x), two,
      least_all(Nat.min(one, x), h, c, x, d, A.trans(Nat.min(one, x), one, h, low_left(one, x), least1(h, c, y, d)), A.trans(Nat.min(one, x), one, c, low_left(one, x), least2(h, c, y, d)), low_right(one, x),
        A.trans(Nat.min(one, x), one, d, low_left(one, x), least4(h, c, y, d))),
      low_both(two, one, x, least_all(two, h, c, y, d, least1(h, c, x, d), least2(h, c, x, d), low_seen(b, two, x, h, least3(h, c, x, d), least1(h, c, x, d)), least4(h, c, x, d)), least3(h, c, x, d)))),
    A.equal(Nat.max(three, x), four, A.both(Nat.max(three, x), four,
      high_both(four, three, x, most_all(four, h, c, y, d, most1(h, c, x, d), most2(h, c, x, d), high_seen(b, four, x, h, most3(h, c, x, d), most1(h, c, x, d)), most4(h, c, x, d)), most3(h, c, x, d)),
      most_all(Nat.max(three, x), h, c, x, d, T.via_left(h, three, x, most1(h, c, y, d)), T.via_left(c, three, x, most2(h, c, y, d)), T.right_max(three, x), T.via_left(d, three, x, most4(h, c, y, d))))))

def put4(+h: Nat, +x: Nat, +c: Nat, +d: Nat, +b: Bool) -> Pair({Nat.min(least(h, c, d, seen(b, x, h)), x) == least(h, c, d, x) : Nat}, {Nat.max(most(h, c, d, seen(b, x, h)), x) == most(h, c, d, x) : Nat}):
  +y = seen(b, x, h)
  +one = least(h, c, d, y)
  +two = least(h, c, d, x)
  +three = most(h, c, d, y)
  +four = most(h, c, d, x)
  (A.equal(Nat.min(one, x), two, A.both(Nat.min(one, x), two,
      least_all(Nat.min(one, x), h, c, d, x, A.trans(Nat.min(one, x), one, h, low_left(one, x), least1(h, c, d, y)), A.trans(Nat.min(one, x), one, c, low_left(one, x), least2(h, c, d, y)), A.trans(Nat.min(one, x), one, d, low_left(one, x), least3(h, c, d, y)),
        low_right(one, x)),
      low_both(two, one, x, least_all(two, h, c, d, y, least1(h, c, d, x), least2(h, c, d, x), least3(h, c, d, x), low_seen(b, two, x, h, least4(h, c, d, x), least1(h, c, d, x))), least4(h, c, d, x)))),
    A.equal(Nat.max(three, x), four, A.both(Nat.max(three, x), four,
      high_both(four, three, x, most_all(four, h, c, d, y, most1(h, c, d, x), most2(h, c, d, x), most3(h, c, d, x), high_seen(b, four, x, h, most4(h, c, d, x), most1(h, c, d, x))), most4(h, c, d, x)),
      most_all(Nat.max(three, x), h, c, d, x, T.via_left(h, three, x, most1(h, c, d, y)), T.via_left(c, three, x, most2(h, c, d, y)), T.via_left(d, three, x, most3(h, c, d, y)), T.right_max(three, x)))))

def both_same(-a: Nat, -b: Nat, -c: Nat, -d: Nat, same: Pair({a == c : Nat}, {b == d : Nat})) -> {M.Range{a, b} == M.Range{c, d} : M.Range}:
  (one, other) = same
  %one : {M.Range{a, b} == M.Range{_, d} : M.Range}
  %other : {M.Range{a, b} == M.Range{a, _} : M.Range}
  {==}

def with_p(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +bp: Bool, +bq: Bool, +bf: Bool) -> {M.widen(range(h, p, q, f, bp, bq, bf), p) == range(h, p, q, f, True{}, bq, bf) : M.Range}:
  both_same(Nat.min(low(h, p, q, f, bp, bq, bf), p), Nat.max(high(h, p, q, f, bp, bq, bf), p), low(h, p, q, f, True{}, bq, bf), high(h, p, q, f, True{}, bq, bf),
    put2(h, p, seen(bq, q, h), seen(bf, f, h), bp))

def with_q(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +bp: Bool, +bq: Bool, +bf: Bool) -> {M.widen(range(h, p, q, f, bp, bq, bf), q) == range(h, p, q, f, bp, True{}, bf) : M.Range}:
  both_same(Nat.min(low(h, p, q, f, bp, bq, bf), q), Nat.max(high(h, p, q, f, bp, bq, bf), q), low(h, p, q, f, bp, True{}, bf), high(h, p, q, f, bp, True{}, bf),
    put3(h, q, seen(bp, p, h), seen(bf, f, h), bq))

def with_f(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +bp: Bool, +bq: Bool, +bf: Bool) -> {M.widen(range(h, p, q, f, bp, bq, bf), f) == range(h, p, q, f, bp, bq, True{}) : M.Range}:
  both_same(Nat.min(low(h, p, q, f, bp, bq, bf), f), Nat.max(high(h, p, q, f, bp, bq, bf), f), low(h, p, q, f, bp, bq, True{}), high(h, p, q, f, bp, bq, True{}),
    put4(h, f, seen(bp, p, h), seen(bq, q, h), bf))

# ---------------- Around the corner ----------------

# As far as ramps lead: one tile, two, or three.
def lead(one: Bool, two: Bool, three: Bool, +range: M.Range, +x: Nat, +y: Nat, +z: Nat) -> M.Range:
  +range1 = M.widen(range, x)
  +range2 = M.widen(range1, y)
  Bool.pick(M.Range, one, Bool.pick(M.Range, two, Bool.pick(M.Range, three, M.widen(range2, z), range2), range1), range)

# One way: the tile `p`, then the one across, then `q`.
def first(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +z: Nat, a: Bool, b: Bool, c: Bool, zq: B.Yes(a && b && c) -> {z == q : Nat}) ->
    {lead(a, b, c, range(h, p, q, f, False{}, False{}, False{}), p, f, z) == range(h, p, q, f, a, a && b && c, a && b) : M.Range}:
  match a b c:
    case False{} _ _:
      {==}
    case True{} False{} _:
      with_p(h, p, q, f, False{}, False{}, False{})
    case True{} True{} False{}:
      %with_f(h, p, q, f, True{}, False{}, False{}) : {M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f) == _ : M.Range}
      %with_p(h, p, q, f, False{}, False{}, False{}) : {M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f) == M.widen(_, f) : M.Range}
      {==}
    case True{} True{} True{}:
      %Equal.sym(Nat, z, q, zq({==})) : {M.widen(M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f), _) == range(h, p, q, f, True{}, True{}, True{}) : M.Range}
      %with_q(h, p, q, f, True{}, False{}, True{}) : {M.widen(M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f), q) == _ : M.Range}
      %with_f(h, p, q, f, True{}, False{}, False{}) : {M.widen(M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f), q) == M.widen(_, q) : M.Range}
      %with_p(h, p, q, f, False{}, False{}, False{}) : {M.widen(M.widen(M.widen(range(h, p, q, f, False{}, False{}, False{}), p), f), q) == M.widen(M.widen(_, f), q) : M.Range}
      {==}

def or_true(b: Bool) -> {b || True{} == True{} : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

# Then the other: `q`, the one across, and `p`.
def second(+h: Nat, +p: Nat, +q: Nat, +f: Nat, +z: Nat, +bp: Bool, +bq: Bool, +bf: Bool, a: Bool, b: Bool, c: Bool, zp: B.Yes(a && b && c) -> {z == p : Nat}) ->
    {lead(a, b, c, range(h, p, q, f, bp, bq, bf), q, f, z) == range(h, p, q, f, bp || (a && b && c), a || bq, bf || (a && b)) : M.Range}:
  match a b c:
    case False{} _ _:
      %Equal.sym(Bool, bp || False{}, bp, I.or_false(bp)) : {range(h, p, q, f, bp, bq, bf) == range(h, p, q, f, _, bq, bf || False{}) : M.Range}
      %Equal.sym(Bool, bf || False{}, bf, I.or_false(bf)) : {range(h, p, q, f, bp, bq, bf) == range(h, p, q, f, bp, bq, _) : M.Range}
      {==}
    case True{} False{} _:
      %Equal.sym(Bool, bp || False{}, bp, I.or_false(bp)) : {M.widen(range(h, p, q, f, bp, bq, bf), q) == range(h, p, q, f, _, True{}, bf || False{}) : M.Range}
      %Equal.sym(Bool, bf || False{}, bf, I.or_false(bf)) : {M.widen(range(h, p, q, f, bp, bq, bf), q) == range(h, p, q, f, bp, True{}, _) : M.Range}
      with_q(h, p, q, f, bp, bq, bf)
    case True{} True{} False{}:
      %Equal.sym(Bool, bp || False{}, bp, I.or_false(bp)) : {M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f) == range(h, p, q, f, _, True{}, bf || True{}) : M.Range}
      %Equal.sym(Bool, bf || True{}, True{}, or_true(bf)) : {M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f) == range(h, p, q, f, bp, True{}, _) : M.Range}
      %with_f(h, p, q, f, bp, True{}, bf) : {M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f) == _ : M.Range}
      %with_q(h, p, q, f, bp, bq, bf) : {M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f) == M.widen(_, f) : M.Range}
      {==}
    case True{} True{} True{}:
      %Equal.sym(Bool, bp || True{}, True{}, or_true(bp)) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), z) == range(h, p, q, f, _, True{}, bf || True{}) : M.Range}
      %Equal.sym(Bool, bf || True{}, True{}, or_true(bf)) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), z) == range(h, p, q, f, True{}, True{}, _) : M.Range}
      %Equal.sym(Nat, z, p, zp({==})) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), _) == range(h, p, q, f, True{}, True{}, True{}) : M.Range}
      %with_p(h, p, q, f, bp, True{}, True{}) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), p) == _ : M.Range}
      %with_f(h, p, q, f, bp, True{}, bf) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), p) == M.widen(_, p) : M.Range}
      %with_q(h, p, q, f, bp, bq, bf) : {M.widen(M.widen(M.widen(range(h, p, q, f, bp, bq, bf), q), f), p) == M.widen(M.widen(_, f), p) : M.Range}
      {==}

def same4(+h: Nat) -> Pair({h == least(h, h, h, h) : Nat}, {h == most(h, h, h, h) : Nat}):
  +r = A.refl(h)
  (A.equal(h, least(h, h, h, h), A.both(h, least(h, h, h, h), least_all(h, h, h, h, h, r, r, r, r), least1(h, h, h, h))),
    A.equal(h, most(h, h, h, h), A.both(h, most(h, h, h, h), most1(h, h, h, h), most_all(h, h, h, h, h, r, r, r, r))))

def alone(+h: Nat, +p: Nat, +q: Nat, +f: Nat) -> {M.Range{h, h} == range(h, p, q, f, False{}, False{}, False{}) : M.Range}:
  both_same(h, h, least(h, h, h, h), most(h, h, h, h), same4(h))

# ---------------- On the map ----------------

def east_west(west: Bool) -> P.Side:
  match west:
    case True{}:
      P.West{}
    case False{}:
      P.East{}

def north_south(north: Bool) -> P.Side:
  match north:
    case True{}:
      P.North{}
    case False{}:
      P.South{}

# Around a corner, both ways lead to the same tile across it.
def same_far(s: P.Spot, west: Bool, north: Bool) -> {P.next(P.next(s, north_south(north)), east_west(west)) == P.next(P.next(s, east_west(west)), north_south(north)) : P.Spot}:
  match s west north:
    case P.Spot{_, _} True{} True{}:
      {==}
    case P.Spot{_, _} True{} False{}:
      {==}
    case P.Spot{_, _} False{} True{}:
      {==}
    case P.Spot{_, _} False{} False{}:
      {==}

# Along one side, along the other and back along the first.
def around_x(s: P.Spot, west: Bool, north: Bool, inside: B.Yes(P.inside(s, east_west(west)))) ->
    {P.next(P.next(P.next(s, east_west(west)), north_south(north)), P.opposite(east_west(west))) == P.next(s, north_south(north)) : P.Spot}:
  match s west north:
    case P.Spot{+x, +z} True{} True{}:
      B.home(P.Spot{x, Nat.sub(z, 1n)}, P.West{}, inside)
    case P.Spot{+x, +z} True{} False{}:
      B.home(P.Spot{x, 1n+z}, P.West{}, inside)
    case P.Spot{+x, +z} False{} True{}:
      B.home(P.Spot{x, Nat.sub(z, 1n)}, P.East{}, inside)
    case P.Spot{+x, +z} False{} False{}:
      B.home(P.Spot{x, 1n+z}, P.East{}, inside)

def around_z(s: P.Spot, west: Bool, north: Bool, inside: B.Yes(P.inside(s, north_south(north)))) ->
    {P.next(P.next(P.next(s, north_south(north)), east_west(west)), P.opposite(north_south(north))) == P.next(s, east_west(west)) : P.Spot}:
  match s west north:
    case P.Spot{+x, +z} True{} True{}:
      B.home(P.Spot{Nat.sub(x, 1n), z}, P.North{}, inside)
    case P.Spot{+x, +z} True{} False{}:
      B.home(P.Spot{Nat.sub(x, 1n), z}, P.South{}, inside)
    case P.Spot{+x, +z} False{} True{}:
      B.home(P.Spot{1n+x, z}, P.North{}, inside)
    case P.Spot{+x, +z} False{} False{}:
      B.home(P.Spot{1n+x, z}, P.South{}, inside)


# ---------------- The corner of a tile ----------------

def at(+plan: P.Plan, +s: P.Spot) -> Nat:
  P.height(plan, s)

# The same walk with the rule in place of the model's list.
def ruled(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +range: M.Range) -> M.Range:
  +one = P.next(s, a)
  +two = P.next(one, b)
  lead(L.ramp(plan, s, a), L.ramp(plan, one, b), L.ramp(plan, two, P.opposite(a)), range, P.height(plan, one), P.height(plan, two), P.height(plan, P.next(two, P.opposite(a))))

def around(+plan: P.Plan, +s: P.Spot, +a: P.Side, +b: P.Side, +range: M.Range) -> {M.around(plan, M.ramps(plan), s, a, b, range) == ruled(plan, s, a, b, range) : M.Range}:
  +one = P.next(s, a)
  +two = P.next(one, b)
  +x = P.height(plan, one)
  +y = P.height(plan, two)
  +z = P.height(plan, P.next(two, P.opposite(a)))
  %I.ramp(plan, s, a) : {M.around(plan, M.ramps(plan), s, a, b, range) == lead(_, L.ramp(plan, one, b), L.ramp(plan, two, P.opposite(a)), range, x, y, z) : M.Range}
  %I.ramp(plan, one, b) : {M.around(plan, M.ramps(plan), s, a, b, range) == lead(M.rises(M.ramps(plan), s, a), _, L.ramp(plan, two, P.opposite(a)), range, x, y, z) : M.Range}
  %I.ramp(plan, two, P.opposite(a)) : {M.around(plan, M.ramps(plan), s, a, b, range) == lead(M.rises(M.ramps(plan), s, a), M.rises(M.ramps(plan), one, b), _, range, x, y, z) : M.Range}
  {==}

def corner(+plan: P.Plan, +s: P.Spot, +west: Bool, +north: Bool) ->
    {M.corner(plan, M.ramps(plan), s, east_west(west), north_south(north)) == Nat.add(L.lowest(plan, s, east_west(west), north_south(north)), L.highest(plan, s, east_west(west), north_south(north))) : Nat}:
  +a = east_west(west)
  +b = north_south(north)
  +rs = M.ramps(plan)
  +h = P.height(plan, s)
  +p = P.height(plan, P.next(s, a))
  +q = P.height(plan, P.next(s, b))
  +f = P.height(plan, P.next(P.next(s, a), b))
  +start = {M.Range{h, h} : M.Range}
  +a1 = L.ramp(plan, s, a)
  +a2 = L.ramp(plan, P.next(s, a), b)
  +a3 = L.ramp(plan, P.next(P.next(s, a), b), P.opposite(a))
  +b1 = L.ramp(plan, s, b)
  +b2 = L.ramp(plan, P.next(s, b), a)
  +b3 = L.ramp(plan, P.next(P.next(s, b), a), P.opposite(b))
  +mid = range(h, p, q, f, a1, a1 && a2 && a3, a1 && a2)
  +z1 = P.height(plan, P.next(P.next(P.next(s, a), b), P.opposite(a)))
  +z2 = P.height(plan, P.next(P.next(P.next(s, b), a), P.opposite(b)))
  +goal = Nat.add(L.lowest(plan, s, a, b), L.highest(plan, s, a, b))
  %Equal.sym(M.Range, M.around(plan, rs, s, a, b, start), ruled(plan, s, a, b, start), around(plan, s, a, b, start)) : {M.sum(M.around(plan, rs, s, b, a, _)) == goal : Nat}
  %Equal.sym(M.Range, start, range(h, p, q, f, False{}, False{}, False{}), alone(h, p, q, f)) : {M.sum(M.around(plan, rs, s, b, a, ruled(plan, s, a, b, _))) == goal : Nat}
  %Equal.sym(M.Range, ruled(plan, s, a, b, range(h, p, q, f, False{}, False{}, False{})), mid,
      first(h, p, q, f, z1, a1, a2, a3, all => Equal.cong(P.Spot, Nat, t => P.height(plan, t), P.next(P.next(P.next(s, a), b), P.opposite(a)), P.next(s, b),
        around_x(s, west, north, I.ramp_inside(plan, s, a, B.and_left(a1, a2, B.and_left(a1 && a2, a3, all))))))) :
    {M.sum(M.around(plan, rs, s, b, a, _)) == goal : Nat}
  %Equal.sym(M.Range, M.around(plan, rs, s, b, a, mid), ruled(plan, s, b, a, mid), around(plan, s, b, a, mid)) : {M.sum(_) == goal : Nat}
  %Equal.sym(P.Spot, P.next(P.next(s, b), a), P.next(P.next(s, a), b), same_far(s, west, north)) : {M.sum(lead(b1, b2, b3, mid, q, P.height(plan, _), z2)) == goal : Nat}
  Equal.cong(M.Range, Nat, r => M.sum(r), lead(b1, b2, b3, mid, q, f, z2), range(h, p, q, f, a1 || (b1 && b2 && b3), b1 || (a1 && a2 && a3), (a1 && a2) || (b1 && b2)),
    second(h, p, q, f, z2, a1, a1 && a2 && a3, a1 && a2, b1, b2, b3, all => Equal.cong(P.Spot, Nat, t => P.height(plan, t), P.next(P.next(P.next(s, b), a), P.opposite(b)), P.next(s, a),
      around_z(s, west, north, I.ramp_inside(plan, s, b, B.and_left(b1, b2, B.and_left(b1 && b2, b3, all)))))))
