import Base

# Small facts about Bools and Nats. Nothing here knows about maps.

def True_(-b: Bool) -> Data:
  {b == True{} : Bool}

def is_unit(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def never(e: {False{} == True{} : Bool}) -> Empty:
  %e : is_unit(_)
  Unit{}

def clash(-b: Bool, no: {b == False{} : Bool}, yes: True_(b)) -> Empty:
  never(Equal.trans(Bool, False{}, b, True{}, Equal.sym(Bool, b, False{}, no), yes))

# NATS

def eq_refl(n: Nat) -> True_(Nat.is_eq(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      eq_refl(n)

def eq_true(a: Nat, b: Nat, h: True_(Nat.is_eq(a, b))) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+b:
      Empty.absurd({0n == 1n+b : Nat}, never(h))
    case 1n+a 0n:
      Empty.absurd({1n+a == 0n : Nat}, never(h))
    case 1n+a 1n+b:
      Equal.cong(Nat, Nat, x => 1n+x, a, b, eq_true(a, b, h))

# AND

def first(a: Bool, -b: Bool, h: True_(Bool.and(a, b))) -> True_(a):
  match a:
    case True{}:
      {==}
    case False{}:
      h

def second(a: Bool, -b: Bool, h: True_(Bool.and(a, b))) -> True_(b):
  match a:
    case True{}:
      h
    case False{}:
      Empty.absurd(True_(b), never(h))

def both(a: Bool, -b: Bool, x: True_(a), y: True_(b)) -> True_(Bool.and(a, b)):
  match a:
    case True{}:
      y
    case False{}:
      Empty.absurd(True_(False{}), never(x))

def and_false(b: Bool) -> {Bool.and(b, False{}) == False{} : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

# OR

def left(a: Bool, -b: Bool, h: True_(a)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      Empty.absurd(True_(Bool.or(False{}, b)), never(h))

def right(a: Bool, -b: Bool, h: True_(b)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      h

def in_right(a: Bool, -b: Bool, -c: Bool, h: True_(Bool.or(a, b)), f: True_(b) -> True_(c)) -> True_(Bool.or(a, c)):
  match a:
    case True{}:
      {==}
    case False{}:
      f(h)

def neither(a: Bool, b: Bool, x: {a == False{} : Bool}, y: {b == False{} : Bool}) -> {Bool.or(a, b) == False{} : Bool}:
  match a:
    case True{}:
      x
    case False{}:
      y

# IF

# If `a`, then `b`.
def implies(a: Bool, b: Bool) -> Bool:
  Bool.or(Bool.not(a), b)

def implies_true(a: Bool) -> True_(implies(a, True{})):
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

# NOT, AND THE SAME BOOL

def not_not(b: Bool, h: {Bool.not(b) == False{} : Bool}) -> True_(b):
  match b:
    case True{}:
      {==}
    case False{}:
      Equal.sym(Bool, True{}, False{}, h)

def alike(a: Bool, b: Bool) -> Bool:
  match a b:
    case True{} True{}:
      True{}
    case False{} False{}:
      True{}
    case _ _:
      False{}

def alike_refl(a: Bool) -> True_(alike(a, a)):
  match a:
    case True{}:
      {==}
    case False{}:
      {==}

def alike_eq(a: Bool, b: Bool, h: True_(alike(a, b))) -> {a == b : Bool}:
  match a b:
    case True{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} False{}:
      Empty.absurd({True{} == False{} : Bool}, never(h))
    case False{} True{}:
      Empty.absurd({False{} == True{} : Bool}, never(h))
