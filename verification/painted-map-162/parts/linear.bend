import Base
import ../../highest-support-162/order.bend as O
import ./facts.bend as F
import ./algebra.bend as G
import ./numbers.bend as N

# From a <= b and c <= d and so on, each taken a number of times, to another comparison.

# `l` is at most `r`, and this is used `c` times.
type Hint is Data:
  Hint{c: G.Term, l: G.Term, r: G.Term}

def Holds(+xs: List<&2, Nat>, hs: List<&2, Hint>) -> Data:
  match hs:
    case Nil{}:
      Unit
    case Con{Hint{_, l, r}, rest}:
      F.Both(F.Le(G.value(xs, l), G.value(xs, r)), Holds(xs, rest))

def lefts(hs: List<&2, Hint>) -> G.Term:
  match hs:
    case Nil{}:
      G.L{0n}
    case Con{Hint{c, l, _}, rest}:
      G.A{G.M{c, l}, lefts(rest)}

def rights(hs: List<&2, Hint>) -> G.Term:
  match hs:
    case Nil{}:
      G.L{0n}
    case Con{Hint{c, _, r}, rest}:
      G.A{G.M{c, r}, rights(rest)}

# ---------------- Order ----------------

def add_both(+a: Nat, +b: Nat, +c: Nat, +d: Nat, ab: F.Le(a, b), cd: F.Le(c, d)) -> F.Le(Nat.add(a, c), Nat.add(b, d)):
  F.yes(Nat.is_le(Nat.add(a, c), Nat.add(b, d)),
    O.trans(Nat.add(a, c), Nat.add(a, d), Nat.add(b, d), O.add_left(a, c, d, F.true(Nat.is_le(c, d), cd)),
      %G.add_comm(d, a) : {Nat.is_le(_, Nat.add(b, d)) == True{} : Bool}
      %G.add_comm(d, b) : {Nat.is_le(Nat.add(d, a), _) == True{} : Bool}
        O.add_left(d, a, b, F.true(Nat.is_le(a, b), ab))))

def times(+c: Nat, +a: Nat, +b: Nat, ab: F.Le(a, b)) -> F.Le(Nat.mul(c, a), Nat.mul(c, b)):
  F.yes(Nat.is_le(Nat.mul(c, a), Nat.mul(c, b)),
    %G.mul_comm(a, c) : {Nat.is_le(_, Nat.mul(c, b)) == True{} : Bool}
    %G.mul_comm(b, c) : {Nat.is_le(Nat.mul(a, c), _) == True{} : Bool}
      O.mul_left(a, b, c, F.true(Nat.is_le(a, b), ab)))

def all(+xs: List<&2, Nat>, hs: List<&2, Hint>, holds: Holds(xs, hs)) -> F.Le(G.value(xs, lefts(hs)), G.value(xs, rights(hs))):
  match hs:
    case Nil{}:
      Unit{}
    case Con{Hint{+c, +l, +r}, +rest}:
      (one, more) = holds
      add_both(Nat.mul(G.value(xs, c), G.value(xs, l)), Nat.mul(G.value(xs, c), G.value(xs, r)),
        G.value(xs, lefts(rest)), G.value(xs, rights(rest)),
        times(G.value(xs, c), G.value(xs, l), G.value(xs, r), one), all(xs, rest, more))

# When (1 + k) a + r + s = (1 + k) b + l and l is at most r, a is at most b.
def drop_same(k: Nat, -a: Nat, -b: Nat, le: F.Le(Nat.add(k, a), Nat.add(k, b))) -> F.Le(a, b):
  match k:
    case 0n:
      le
    case 1n+p:
      drop_same(p, a, b, le)

# (1 + k) b + b' where b < a is less than (1 + k) a.
def less(+a: Nat, +b: Nat, no: F.No(Nat.is_le(a, b))) -> F.Le(1n+b, a):
  match a b:
    case 0n 0n:
      Empty.absurd(F.Le(1n, 0n), no)
    case 0n 1n+q:
      Empty.absurd(F.Le(2n+q, 0n), no)
    case 1n+p 0n:
      F.yes(Nat.is_le(0n, p), O.zero_le(p))
    case 1n+p 1n+q:
      less(p, q, no)

def no_less(a: Nat, le: F.Le(1n+a, a)) -> Empty:
  match a:
    case 0n:
      le
    case 1n+p:
      no_less(p, le)

def trans(+a: Nat, +b: Nat, +c: Nat, ab: F.Le(a, b), bc: F.Le(b, c)) -> F.Le(a, c):
  F.yes(Nat.is_le(a, c), O.trans(a, b, c, F.true(Nat.is_le(a, b), ab), F.true(Nat.is_le(b, c), bc)))

def refl(+a: Nat) -> F.Le(a, a):
  F.yes(Nat.is_le(a, a), O.refl(a))

def more(+a: Nat, +b: Nat) -> F.Le(a, Nat.add(a, b)):
  F.yes(Nat.is_le(a, Nat.add(a, b)), O.le_add(a, b))

def whole.on(+a: Nat, +b: Nat, +k: Nat, c: F.One(F.Le(a, b), F.No(Nat.is_le(a, b))), le: F.Le(Nat.mul(1n+k, a), Nat.mul(1n+k, b))) -> F.Le(a, b):
  match c:
    case Inl{yes}:
      yes
    case Inr{+no}:
      +kb = Nat.mul(k, b)
      Empty.absurd(F.Le(a, b), no_less(Nat.add(b, kb),
        trans(1n+Nat.add(b, kb), Nat.add(a, Nat.mul(k, a)), Nat.add(b, kb),
          add_both(1n+b, a, kb, Nat.mul(k, a), less(a, b, no),
            trans(kb, Nat.mul(k, a), Nat.mul(k, a), times(k, b, a, trans(b, 1n+b, a, F.yes(Nat.is_le(b, 1n+b), O.step_up(b)), less(a, b, no))), refl(Nat.mul(k, a)))), le)))

def whole(+a: Nat, +b: Nat, +k: Nat, le: F.Le(Nat.mul(1n+k, a), Nat.mul(1n+k, b))) -> F.Le(a, b):
  whole.on(a, b, k, F.either(Nat.is_le(a, b)), le)

def step.on(+a: Nat, +b: Nat, +k: Nat, +l: Nat, +r: Nat, +s: Nat, le: F.Le(l, r),
    sums: {Nat.add(Nat.add(Nat.mul(1n+k, a), r), s) == Nat.add(Nat.mul(1n+k, b), l) : Nat}) -> F.Le(a, b):
  whole(a, b, k, drop_same(Nat.add(r, s), Nat.mul(1n+k, a), Nat.mul(1n+k, b),
    %G.add_comm(Nat.mul(1n+k, a), Nat.add(r, s)) : F.Le(_, Nat.add(Nat.add(r, s), Nat.mul(1n+k, b)))
    %G.add_assoc(Nat.mul(1n+k, a), r, s) : F.Le(_, Nat.add(Nat.add(r, s), Nat.mul(1n+k, b)))
    %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(1n+k, a), r), s), Nat.add(Nat.mul(1n+k, b), l), sums) : F.Le(_, Nat.add(Nat.add(r, s), Nat.mul(1n+k, b)))
    %G.add_comm(Nat.mul(1n+k, b), Nat.add(r, s)) : F.Le(Nat.add(Nat.mul(1n+k, b), l), _)
      add_both(Nat.mul(1n+k, b), Nat.mul(1n+k, b), l, Nat.add(r, s), refl(Nat.mul(1n+k, b)), trans(l, r, Nat.add(r, s), le, more(r, s)))))

# a <= b, because (1 + k) a + rights + s and (1 + k) b + lefts are the same sum.
def le(+xs: List<&2, Nat>, +hs: List<&2, Hint>, +a: G.Term, +b: G.Term, +k: Nat, +s: G.Term, holds: Holds(xs, hs),
    form: {G.sorted(G.A{G.A{G.M{G.L{1n+k}, a}, rights(hs)}, s}) == G.sorted(G.A{G.M{G.L{1n+k}, b}, lefts(hs)}) : List<&2, List<&2, Nat>>}) ->
    F.Le(G.value(xs, a), G.value(xs, b)):
  step.on(G.value(xs, a), G.value(xs, b), k, G.value(xs, lefts(hs)), G.value(xs, rights(hs)), G.value(xs, s), all(xs, hs, holds),
    G.same_value(xs, G.A{G.A{G.M{G.L{1n+k}, a}, rights(hs)}, s}, G.A{G.M{G.L{1n+k}, b}, lefts(hs)}, form))


# ---------------- The same with equal numbers ----------------

def is_same(+a: Nat, +b: Nat, e: {a == b : Nat}) -> F.Same(a, b):
  %e : F.Same(a, _)
  F.yes(Nat.is_eq(a, a), N.eq_refl(a))

def equal(+a: Nat, +b: Nat, e: F.Same(a, b)) -> {a == b : Nat}:
  N.eq_same(a, b, F.true(Nat.is_eq(a, b), e))

def up(+a: Nat, +b: Nat, e: F.Same(a, b)) -> F.Le(a, b):
  %equal(a, b, e) : F.Le(a, _)
  refl(a)

def down(+a: Nat, +b: Nat, e: F.Same(a, b)) -> F.Le(b, a):
  %equal(a, b, e) : F.Le(_, a)
  refl(a)

def both(+a: Nat, +b: Nat, ab: F.Le(a, b), ba: F.Le(b, a)) -> F.Same(a, b):
  is_same(a, b, O.antisym(a, b, F.true(Nat.is_le(a, b), ab), F.true(Nat.is_le(b, a), ba)))

# `l` is `r`. This is used `c` times from left to right and `d` times back.
type Even is Data:
  Even{c: G.Term, d: G.Term, l: G.Term, r: G.Term}

def Evens(+xs: List<&2, Nat>, hs: List<&2, Even>) -> Data:
  match hs:
    case Nil{}:
      Unit
    case Con{Even{_, _, l, r}, rest}:
      F.Both(F.Same(G.value(xs, l), G.value(xs, r)), Evens(xs, rest))

def froms(hs: List<&2, Even>) -> G.Term:
  match hs:
    case Nil{}:
      G.L{0n}
    case Con{Even{+c, +d, +l, +r}, rest}:
      G.A{G.A{G.M{c, l}, G.M{d, r}}, froms(rest)}

def tos(hs: List<&2, Even>) -> G.Term:
  match hs:
    case Nil{}:
      G.L{0n}
    case Con{Even{+c, +d, +l, +r}, rest}:
      G.A{G.A{G.M{c, r}, G.M{d, l}}, tos(rest)}

def even.one(-c: Nat, -d: Nat, -l: Nat, -r: Nat, -f: Nat, -t: Nat, lr: {l == r : Nat}, ft: {f == t : Nat}) ->
    {Nat.add(Nat.add(Nat.mul(c, l), Nat.mul(d, r)), f) == Nat.add(Nat.add(Nat.mul(c, r), Nat.mul(d, l)), t) : Nat}:
  %ft : {Nat.add(Nat.add(Nat.mul(c, l), Nat.mul(d, r)), f) == Nat.add(Nat.add(Nat.mul(c, r), Nat.mul(d, l)), _) : Nat}
  %lr : {Nat.add(Nat.add(Nat.mul(c, l), Nat.mul(d, _)), f) == Nat.add(Nat.add(Nat.mul(c, _), Nat.mul(d, l)), f) : Nat}
  {==}

def even(+xs: List<&2, Nat>, hs: List<&2, Even>, holds: Evens(xs, hs)) -> {G.value(xs, froms(hs)) == G.value(xs, tos(hs)) : Nat}:
  match hs:
    case Nil{}:
      {==}
    case Con{Even{+c, +d, +l, +r}, +rest}:
      (one, more) = holds
      even.one(G.value(xs, c), G.value(xs, d), G.value(xs, l), G.value(xs, r), G.value(xs, froms(rest)), G.value(xs, tos(rest)),
        equal(G.value(xs, l), G.value(xs, r), one), even(xs, rest, more))

def least(+a: Nat, +b: Nat, +k: Nat, +l: Nat, +r: Nat, lr: {l == r : Nat},
    sums: {Nat.add(Nat.mul(1n+k, a), r) == Nat.add(Nat.mul(1n+k, b), l) : Nat}) -> F.Le(a, b):
  step.on(a, b, k, l, r, 0n, up(l, r, is_same(l, r, lr)),
    %Equal.sym(Nat, Nat.add(Nat.add(Nat.mul(1n+k, a), r), 0n), Nat.add(Nat.mul(1n+k, a), r), G.add_zero(Nat.add(Nat.mul(1n+k, a), r))) :
      {_ == Nat.add(Nat.mul(1n+k, b), l) : Nat}
      sums)

# a = b, because (1 + k) a + tos and (1 + k) b + froms are the same sum.
def same(+xs: List<&2, Nat>, +hs: List<&2, Even>, +a: G.Term, +b: G.Term, +k: Nat, +holds: Evens(xs, hs),
    form: {G.sorted(G.A{G.M{G.L{1n+k}, a}, tos(hs)}) == G.sorted(G.A{G.M{G.L{1n+k}, b}, froms(hs)}) : List<&2, List<&2, Nat>>}) ->
    F.Same(G.value(xs, a), G.value(xs, b)):
  +va = G.value(xs, a)
  +vb = G.value(xs, b)
  +l = G.value(xs, froms(hs))
  +r = G.value(xs, tos(hs))
  +one = Nat.add(Nat.mul(1n+k, va), r)
  +other = Nat.add(Nat.mul(1n+k, vb), l)
  +sums = is_same(one, other, G.same_value(xs, G.A{G.M{G.L{1n+k}, a}, tos(hs)}, G.A{G.M{G.L{1n+k}, b}, froms(hs)}, form))
  both(va, vb, least(va, vb, k, l, r, even(xs, hs, holds), equal(one, other, sums)),
    least(vb, va, k, r, l, Equal.sym(Nat, l, r, even(xs, hs, holds)), Equal.sym(Nat, one, other, equal(one, other, sums))))
