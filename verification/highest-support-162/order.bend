import Base
import ./statements.bend as L

def false_is_unit(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def false_not_true(e: {False{} == True{} : Bool}) -> Empty:
  %e : false_is_unit(_)
  Unit{}

# One comparison cannot be both False and True.
def clash(-b: Bool, no: {b == False{} : Bool}, yes: {b == True{} : Bool}) -> Empty:
  false_not_true(Equal.trans(Bool, False{}, b, True{}, Equal.sym(Bool, b, False{}, no), yes))

def zero_le(b: Nat) -> L.AtMost(0n, b):
  match b:
    case 0n:
      {==}
    case 1n+_:
      {==}

def refl(a: Nat) -> L.AtMost(a, a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      refl(p)

def trans(a: Nat, b: Nat, c: Nat, ab: L.AtMost(a, b), bc: L.AtMost(b, c)) -> L.AtMost(a, c):
  match a b c:
    case 0n _ c:
      zero_le(c)
    case 1n+p 0n _:
      Empty.absurd(L.AtMost(1n+p, c), false_not_true(ab))
    case 1n+p 1n+q 0n:
      Empty.absurd(L.AtMost(1n+p, 0n), false_not_true(bc))
    case 1n+p 1n+q 1n+r:
      trans(p, q, r, ab, bc)

# When a is not at most b, b is at most a.
def total(a: Nat, b: Nat, no: {Nat.is_le(a, b) == False{} : Bool}) -> L.AtMost(b, a):
  match a b:
    case 0n b:
      Empty.absurd(L.AtMost(b, 0n), clash(Nat.is_le(0n, b), no, zero_le(b)))
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      total(p, q, no)

def antisym(a: Nat, b: Nat, ab: L.AtMost(a, b), ba: L.AtMost(b, a)) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, false_not_true(ba))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, false_not_true(ab))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, antisym(p, q, ab, ba))

def le_add(a: Nat, b: Nat) -> L.AtMost(a, Nat.add(a, b)):
  match a:
    case 0n:
      zero_le(b)
    case 1n+p:
      le_add(p, b)

def add_left(k: Nat, -a: Nat, -b: Nat, ab: L.AtMost(a, b)) -> L.AtMost(Nat.add(k, a), Nat.add(k, b)):
  match k:
    case 0n:
      ab
    case 1n+p:
      add_left(p, a, b, ab)

def mul_left(d: Nat, e: Nat, +s: Nat, de: L.AtMost(d, e)) -> L.AtMost(Nat.mul(d, s), Nat.mul(e, s)):
  match d e:
    case 0n e:
      zero_le(Nat.mul(e, s))
    case 1n+p 0n:
      Empty.absurd(L.AtMost(Nat.mul(1n+p, s), 0n), false_not_true(de))
    case 1n+p 1n+q:
      add_left(s, Nat.mul(p, s), Nat.mul(q, s), mul_left(p, q, s, de))

# Taking the same amount away keeps the order.
def sub_left(+a: Nat, +b: Nat, +k: Nat, ab: L.AtMost(a, b)) -> L.AtMost(Nat.sub(a, k), Nat.sub(b, k)):
  match a b k:
    case 0n +b +k:
      zero_le(Nat.sub(b, k))
    case 1n+p 0n k:
      Empty.absurd(L.AtMost(Nat.sub(1n+p, k), 0n), false_not_true(ab))
    case 1n+p 1n+q 0n:
      ab
    case 1n+p 1n+q 1n+r:
      sub_left(p, q, r, ab)

def step_up(a: Nat) -> L.AtMost(a, 1n+a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      step_up(p)

def sub_le(+a: Nat, +k: Nat) -> L.AtMost(Nat.sub(a, k), a):
  match a k:
    case 0n _:
      {==}
    case 1n+p 0n:
      refl(p)
    case 1n+p 1n+r:
      trans(Nat.sub(p, r), p, 1n+p, sub_le(p, r), step_up(p))

# Taking more away leaves no more.
def sub_right(+k: Nat, +a: Nat, +b: Nat, ab: L.AtMost(a, b)) -> L.AtMost(Nat.sub(k, b), Nat.sub(k, a)):
  match k a b:
    case 0n a b:
      {==}
    case 1n+n 0n b:
      sub_le(1n+n, b)
    case 1n+n 1n+p 0n:
      Empty.absurd(L.AtMost(1n+n, Nat.sub(n, p)), false_not_true(ab))
    case 1n+n 1n+p 1n+q:
      sub_right(n, p, q, ab)

def sub_zero(b: Nat) -> {Nat.sub(b, 0n) == b : Nat}:
  match b:
    case 0n:
      {==}
    case 1n+_:
      {==}

def add_sub(a: Nat, b: Nat) -> {Nat.sub(Nat.add(a, b), a) == b : Nat}:
  match a:
    case 0n:
      sub_zero(b)
    case 1n+p:
      add_sub(p, b)

def le_max_l(a: Nat, b: Nat) -> L.AtMost(a, Nat.max(a, b)):
  match a b:
    case 0n b:
      zero_le(b)
    case 1n+p 0n:
      refl(p)
    case 1n+p 1n+q:
      le_max_l(p, q)

def le_max_r(a: Nat, b: Nat) -> L.AtMost(b, Nat.max(a, b)):
  match a b:
    case 0n b:
      refl(b)
    case 1n+p 0n:
      {==}
    case 1n+p 1n+q:
      le_max_r(p, q)

def max_pick_step(-m: Nat, -a: Nat, -b: Nat, r: Or({m == a : Nat}, {m == b : Nat})) ->
    Or({1n+m == 1n+a : Nat}, {1n+m == 1n+b : Nat}):
  match r:
    case Inl{e}:
      Inl{Equal.cong(Nat, Nat, x => 1n+x, m, a, e)}
    case Inr{e}:
      Inr{Equal.cong(Nat, Nat, x => 1n+x, m, b, e)}

# The larger of two heights is one of them.
def max_pick(+a: Nat, +b: Nat) -> Or({Nat.max(a, b) == a : Nat}, {Nat.max(a, b) == b : Nat}):
  match a b:
    case 0n b:
      Inr{{==}}
    case 1n+p 0n:
      Inl{{==}}
    case 1n+p 1n+q:
      max_pick_step(Nat.max(p, q), p, q, max_pick(p, q))
