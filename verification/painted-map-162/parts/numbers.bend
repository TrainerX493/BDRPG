import Base
import ../../highest-support-162/order.bend as O
import ../statements.bend as L
import ./algebra.bend as G

# Facts about order, on top of the ones proved for HS1 (O).

# b is a and the rest.
def gap(a: Nat, b: Nat, ab: L.AtMost(a, b)) -> {Nat.add(a, Nat.sub(b, a)) == b : Nat}:
  match a b:
    case 0n b:
      O.sub_zero(b)
    case 1n+p 0n:
      Empty.absurd({Nat.add(1n+p, Nat.sub(0n, 1n+p)) == 0n : Nat}, O.false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, Nat.sub(q, p)), q, gap(p, q, ab))

def same_le(+a: Nat, +b: Nat, e: {a == b : Nat}) -> L.AtMost(a, b):
  %e : L.AtMost(a, _)
  O.refl(a)

# Moves a comparison along equal numbers.
def le_as(-a: Nat, -b: Nat, -c: Nat, -d: Nat, ac: {a == c : Nat}, bd: {b == d : Nat}, ab: L.AtMost(a, b)) -> L.AtMost(c, d):
  %ac : L.AtMost(_, d)
  %bd : L.AtMost(a, _)
  ab

def cancel(k: Nat, -a: Nat, -b: Nat, le: L.AtMost(Nat.add(k, a), Nat.add(k, b))) -> L.AtMost(a, b):
  match k:
    case 0n:
      le
    case 1n+p:
      cancel(p, a, b, le)

def add_both(+a: Nat, +b: Nat, +c: Nat, +d: Nat, ab: L.AtMost(a, b), cd: L.AtMost(c, d)) ->
    L.AtMost(Nat.add(a, c), Nat.add(b, d)):
  O.trans(Nat.add(a, c), Nat.add(a, d), Nat.add(b, d), O.add_left(a, c, d, cd),
    le_as(Nat.add(d, a), Nat.add(d, b), Nat.add(a, d), Nat.add(b, d), G.add_comm(d, a), G.add_comm(d, b),
      O.add_left(d, a, b, ab)))

# a < a is impossible, also through anything in between.
def not_less(a: Nat, le: L.AtMost(1n+a, a)) -> Empty:
  match a:
    case 0n:
      O.false_not_true(le)
    case 1n+p:
      not_less(p, le)

def lt_le(a: Nat, b: Nat, lt: {Nat.is_lt(a, b) == True{} : Bool}) -> L.AtMost(1n+a, b):
  match a b:
    case 0n 0n:
      Empty.absurd(L.AtMost(1n, 0n), O.false_not_true(lt))
    case 0n 1n+q:
      O.zero_le(q)
    case 1n+p 0n:
      Empty.absurd(L.AtMost(2n+p, 0n), O.false_not_true(lt))
    case 1n+p 1n+q:
      lt_le(p, q, lt)

def le_lt(a: Nat, b: Nat, le: L.AtMost(1n+a, b)) -> {Nat.is_lt(a, b) == True{} : Bool}:
  match a b:
    case 0n 0n:
      le
    case 0n 1n+_:
      {==}
    case 1n+p 0n:
      Empty.absurd({Nat.is_lt(1n+p, 0n) == True{} : Bool}, O.false_not_true(le))
    case 1n+p 1n+q:
      le_lt(p, q, le)

# When a is not at most b, b is less than a.
def above(a: Nat, b: Nat, no: {Nat.is_le(a, b) == False{} : Bool}) -> L.AtMost(1n+b, a):
  match a b:
    case 0n b:
      Empty.absurd(L.AtMost(1n+b, 0n), O.clash(Nat.is_le(0n, b), no, O.zero_le(b)))
    case 1n+p 0n:
      O.zero_le(p)
    case 1n+p 1n+q:
      above(p, q, no)

def not_le(+a: Nat, +b: Nat, more: L.AtMost(1n+b, a)) -> {Nat.is_le(a, b) == False{} : Bool}:
  match a b:
    case 0n b:
      Empty.absurd({Nat.is_le(0n, b) == False{} : Bool}, O.false_not_true(more))
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      not_le(p, q, more)

def eq_same(a: Nat, b: Nat, yes: {Nat.is_eq(a, b) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, O.false_not_true(yes))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, O.false_not_true(yes))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, eq_same(p, q, yes))

def eq_refl(a: Nat) -> {Nat.is_eq(a, a) == True{} : Bool}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

def same_eq(+a: Nat, -b: Nat, e: {a == b : Nat}) -> {Nat.is_eq(a, b) == True{} : Bool}:
  %e : {Nat.is_eq(a, _) == True{} : Bool}
  eq_refl(a)

# The larger of two numbers is a bound for both, and the least one.
def max_le(a: Nat, b: Nat, c: Nat, ac: L.AtMost(a, c), bc: L.AtMost(b, c)) -> L.AtMost(Nat.max(a, b), c):
  match a b c:
    case 0n b c:
      bc
    case 1n+p 0n c:
      ac
    case 1n+p 1n+q 0n:
      Empty.absurd(L.AtMost(1n+Nat.max(p, q), 0n), O.false_not_true(ac))
    case 1n+p 1n+q 1n+r:
      max_le(p, q, r, ac, bc)

def sub_self(a: Nat) -> {Nat.sub(a, a) == 0n : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      sub_self(p)

# a + 1 + p is not at most a.
def no_room(+a: Nat, +p: Nat, le: L.AtMost(Nat.add(a, 1n+p), a)) -> Empty:
  not_less(a, O.trans(1n+a, Nat.add(a, 1n+p), a,
    le_as(1n+a, 1n+Nat.add(a, p), 1n+a, Nat.add(a, 1n+p), {==},
      Equal.sym(Nat, Nat.add(a, 1n+p), 1n+Nat.add(a, p), G.add_succ(a, p)), O.le_add(a, p)), le))

# a is at most k plus what is left of it after k.
def refill(a: Nat, k: Nat) -> L.AtMost(a, Nat.add(k, Nat.sub(a, k))):
  match a k:
    case 0n k:
      O.zero_le(Nat.add(k, 0n))
    case 1n+p 0n:
      O.refl(p)
    case 1n+p 1n+j:
      refill(p, j)

def rest_or_none.up(-p: Nat, -j: Nat, r: Or({Nat.sub(p, j) == 0n : Nat}, {Nat.add(j, Nat.sub(p, j)) == p : Nat})) ->
    Or({Nat.sub(p, j) == 0n : Nat}, {1n+Nat.add(j, Nat.sub(p, j)) == 1n+p : Nat}):
  match r:
    case Inl{e}:
      Inl{e}
    case Inr{e}:
      Inr{Equal.cong(Nat, Nat, x => 1n+x, Nat.add(j, Nat.sub(p, j)), p, e)}

# Nothing is left of a after k, or k and the rest give back a.
def rest_or_none(+a: Nat, +k: Nat) -> Or({Nat.sub(a, k) == 0n : Nat}, {Nat.add(k, Nat.sub(a, k)) == a : Nat}):
  match a k:
    case 0n k:
      Inl{{==}}
    case 1n+p 0n:
      Inr{{==}}
    case 1n+p 1n+j:
      rest_or_none.up(p, j, rest_or_none(p, j))

# A proof is used up when it's used, so make two.
def two(-A: Type, -a: A, -b: A, e: {a == b : A}) -> Pair({a == b : A}, {a == b : A}):
  %e : Pair({a == _ : A}, {a == _ : A})
  ({==}, {==})

def less_one(n: Nat) -> Nat:
  match n:
    case 0n:
      0n
    case 1n+p:
      p

def down_one(-a: Nat, -b: Nat, e: {1n+a == 1n+b : Nat}) -> {a == b : Nat}:
  Equal.cong(Nat, Nat, n => less_one(n), 1n+a, 1n+b, e)
