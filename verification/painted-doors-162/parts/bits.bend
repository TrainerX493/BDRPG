import Base
import ../../painted-map-162/parts/facts.bend as F
import ../../painted-map-162/parts/linear.bend as A
import ../../painted-map-162/parts/algebra.bend as G
import ../../painted-map-162/parts/numbers.bend as N

# Facts that can be used more than once, about True and False and about order.

def Lt(+a: Nat, +b: Nat) -> Data:
  F.Le(1n+a, b)

def and_two(a: Bool, b: Bool, yes: F.Yes(a && b)) -> F.Both(F.Yes(a), F.Yes(b)):
  match a:
    case True{}:
      (Unit{}, yes)
    case False{}:
      Empty.absurd(F.Both(F.Yes(False{}), F.Yes(b)), yes)

def and_yes(a: Bool, -b: Bool, one: F.Yes(a), other: F.Yes(b)) -> F.Yes(a && b):
  match a:
    case True{}:
      other
    case False{}:
      one

def or_two(a: Bool, -b: Bool, yes: F.Yes(a || b)) -> F.One(F.Yes(a), F.Yes(b)):
  match a:
    case True{}:
      Inl{Unit{}}
    case False{}:
      Inr{yes}

def or_left(a: Bool, -b: Bool, yes: F.Yes(a)) -> F.Yes(a || b):
  match a:
    case True{}:
      Unit{}
    case False{}:
      Empty.absurd(F.Yes(False{} || b), yes)

# Yes and No at once.
def clash(b: Bool, yes: F.Yes(b), no: F.No(b)) -> Empty:
  match b:
    case True{}:
      no
    case False{}:
      yes

def not_not(b: Bool, no: F.No(Bool.not(b))) -> F.Yes(b):
  match b:
    case True{}:
      Unit{}
    case False{}:
      no

# When a is not at most b, b is less than a.
def more(+a: Nat, +b: Nat, +no: F.No(Nat.is_le(a, b))) -> Lt(b, a):
  F.yes(Nat.is_le(1n+b, a), N.above(a, b, F.false(Nat.is_le(a, b), no)))

def never(+a: Nat, +b: Nat, +ab: Lt(a, b), +ba: F.Le(b, a)) -> Empty:
  A.le([a, b], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{0n}}, G.V{1n}}, A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.L{1n}, G.L{0n}, 0n, G.L{0n}, (ab, (ba, Unit{})), {==})

def max_comm(+a: Nat, +b: Nat) -> {Nat.max(a, b) == Nat.max(b, a) : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      {==}
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.max(p, q), Nat.max(q, p), max_comm(p, q))

def le_same(+a: Nat) -> F.Le(a, a):
  A.refl(a)

def le_up(+a: Nat, +b: Nat, +ab: F.Le(a, b)) -> F.Le(a, 1n+b):
  A.le([b, a], [A.Hint{G.L{1n}, G.V{1n}, G.V{0n}}], G.V{1n}, G.A{G.L{1n}, G.V{0n}}, 0n, G.L{1n}, (ab, Unit{}), {==})

def no_three(a: Bool, b: Bool, -c: Bool, no: F.No(a && b && c)) -> F.One(F.No(a), F.One(F.No(b), F.No(c))):
  match a b:
    case True{} True{}:
      Inr{Inr{no}}
    case True{} False{}:
      Inr{Inl{Unit{}}}
    case False{} b:
      Inl{Unit{}}

def three(+a: Bool, +b: Bool, +c: Bool, +yes: F.Yes(a && b && c)) -> F.Both(F.Yes(a), F.Both(F.Yes(b), F.Yes(c))):
  match a b:
    case True{} True{}:
      (Unit{}, (Unit{}, yes))
    case True{} False{}:
      Empty.absurd(F.Both(F.Yes(True{}), F.Both(F.Yes(False{}), F.Yes(c))), yes)
    case False{} b:
      Empty.absurd(F.Both(F.Yes(False{}), F.Both(F.Yes(b), F.Yes(c))), yes)

def last_one(+g: Nat, +k: Nat, +on: F.Le(1n+g, 1n+k), +no: F.No(Nat.is_le(1n+g, k))) -> {g == k : Nat}:
  +less = more(1n+g, k, no)
  A.equal(g, k, A.both(g, k, on, A.le([g, k], [A.Hint{G.L{1n}, G.A{G.L{1n}, G.V{1n}}, G.A{G.L{1n}, G.V{0n}}}], G.V{1n}, G.V{0n}, 0n, G.L{0n}, (less, Unit{}), {==})))

def last_one2(+g: Nat, +k: Nat, +on: F.Le(g, 1n+k), +no: F.No(Nat.is_le(g, k))) -> {g == 1n+k : Nat}:
  +less = more(g, k, no)
  A.equal(g, 1n+k, A.both(g, 1n+k, on, less))

def first(-a: Data, -b: Data, both: F.Both(a, b)) -> a:
  (one, _) = both
  one

def second(-a: Data, -b: Data, both: F.Both(a, b)) -> b:
  (_, other) = both
  other

def no_not(b: Bool, yes: F.Yes(b)) -> F.No(Bool.not(b)):
  match b:
    case True{}:
      Unit{}
    case False{}:
      yes

def left_le(+a: Nat, +b: Nat, +c: Nat, +room: F.Le(Nat.add(a, b), c)) -> F.Le(a, c):
  A.le([c, a, b], [A.Hint{G.L{1n}, G.A{G.V{1n}, G.V{2n}}, G.V{0n}}], G.V{1n}, G.V{0n}, 0n, G.V{2n}, (room, Unit{}), {==})
