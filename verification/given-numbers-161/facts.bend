import Base

# Facts about truth values and numbers that the proof uses.

def True_(-b: Bool) -> Data:
  {b == True{} : Bool}

def False_(-b: Bool) -> Data:
  {b == False{} : Bool}

def is_unit(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def never(e: {False{} == True{} : Bool}) -> Empty:
  %e : is_unit(_)
  Unit{}

def clash(-b: Bool, no: False_(b), yes: True_(b)) -> Empty:
  never(Equal.trans(Bool, False{}, b, True{}, Equal.sym(Bool, b, False{}, no), yes))

def both(a: Bool, -b: Bool, x: True_(a), y: True_(b)) -> True_(Bool.and(a, b)):
  match a:
    case True{}:
      y
    case False{}:
      Empty.absurd(True_(False{}), never(x))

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

def left(a: Bool, -b: Bool, h: True_(a)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      Empty.absurd(True_(b), never(h))

def right(a: Bool, -b: Bool, h: True_(b)) -> True_(Bool.or(a, b)):
  match a:
    case True{}:
      {==}
    case False{}:
      h

def isnt(b: Bool, h: True_(Bool.not(b))) -> False_(b):
  match b:
    case True{}:
      Empty.absurd(False_(True{}), never(h))
    case False{}:
      {==}

def not_so(-b: Bool, no: False_(b)) -> True_(Bool.not(b)):
  %Equal.sym(Bool, b, False{}, no) : True_(Bool.not(_))
  {==}

# NUMBERS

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

def le_refl(n: Nat) -> True_(Nat.is_le(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      le_refl(n)

# When `a` holds, so does `b`.
def If(-a: Bool, -b: Bool) -> Data:
  True_(Bool.or(Bool.not(a), b))

def itself(b: Bool) -> If(b, b):
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

def use(a: Bool, -b: Bool, if: If(a, b), yes: True_(a)) -> True_(b):
  match a:
    case True{}:
      if
    case False{}:
      Empty.absurd(True_(b), never(yes))

def suppose(a: Bool, -b: Bool, then: True_(a) -> True_(b)) -> If(a, b):
  match a:
    case True{}:
      then({==})
    case False{}:
      {==}

def or_one(a: Bool, b: Bool, -c: Bool, h: True_(Bool.or(a, b)), x: True_(a) -> True_(c), y: True_(b) -> True_(c)) -> True_(c):
  match a:
    case True{}:
      x({==})
    case False{}:
      y(h)

def fewer_not(a: Bool, b: Bool, no: True_(Bool.not(b)), then: True_(a) -> True_(b)) -> True_(Bool.not(a)):
  match a:
    case True{}:
      Empty.absurd(True_(False{}), clash(b, isnt(b, no), then({==})))
    case False{}:
      {==}

def no_or(a: Bool, -b: Bool, x: True_(Bool.not(a)), y: True_(Bool.not(b))) -> True_(Bool.not(Bool.or(a, b))):
  match a:
    case True{}:
      Empty.absurd(True_(False{}), never(x))
    case False{}:
      y

def deny(b: Bool, no: True_(b) -> Empty) -> True_(Bool.not(b)):
  match b:
    case True{}:
      Empty.absurd(True_(False{}), no({==}))
    case False{}:
      {==}

def three(+a: Bool, +b: Bool, +c: Bool, x: True_(a), y: True_(b), z: True_(c)) -> True_(Bool.and(a, Bool.and(b, c))):
  both(a, Bool.and(b, c), x, both(b, c, y, z))

def four(+a: Bool, +b: Bool, +c: Bool, +d: Bool, x: True_(a), y: True_(b), z: True_(c), w: True_(d)) ->
    True_(Bool.and(a, Bool.and(b, Bool.and(c, d)))):
  both(a, Bool.and(b, Bool.and(c, d)), x, both(b, Bool.and(c, d), y, both(c, d, z, w)))

def and_true(b: Bool, h: True_(b)) -> True_(Bool.and(b, True{})):
  match b:
    case True{}:
      {==}
    case False{}:
      h

# WHICH OF TWO NUMBERS IS HIGHER

def le_trans(a: Nat, b: Nat, c: Nat, ab: True_(Nat.is_le(a, b)), bc: True_(Nat.is_le(b, c))) -> True_(Nat.is_le(a, c)):
  match a b c:
    case 0n _ 0n:
      {==}
    case 0n _ 1n+_:
      {==}
    case 1n+a 0n c:
      Empty.absurd(True_(Nat.is_le(1n+a, c)), never(ab))
    case 1n+a 1n+b 0n:
      Empty.absurd(True_(Nat.is_le(1n+a, 0n)), never(bc))
    case 1n+a 1n+b 1n+c:
      le_trans(a, b, c, ab, bc)

def le_up(n: Nat) -> True_(Nat.is_le(n, 1n+n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      le_up(n)

def next_is_new(n: Nat) -> False_(Nat.is_le(1n+n, n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      next_is_new(n)

def max_left(a: Nat, b: Nat) -> True_(Nat.is_le(a, Nat.max(a, b))):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+a 0n:
      le_refl(a)
    case 1n+a 1n+b:
      max_left(a, b)

def max_right(a: Nat, b: Nat) -> True_(Nat.is_le(b, Nat.max(a, b))):
  match a b:
    case 0n b:
      le_refl(b)
    case 1n+_ 0n:
      {==}
    case 1n+a 1n+b:
      max_right(a, b)

def picked(it: Bool, -n: Nat, yes: True_(it)) -> {n == Bool.pick(Nat, it, n, 0n) : Nat}:
  match it:
    case True{}:
      {==}
    case False{}:
      Empty.absurd({n == 0n : Nat}, never(yes))

def add_le(a: Nat, -b: Nat, -c: Nat, h: True_(Nat.is_le(b, c))) -> True_(Nat.is_le(Nat.add(a, b), Nat.add(a, c))):
  match a:
    case 0n:
      h
    case 1n+a:
      add_le(a, b, c, h)

def more_le(a: Nat, +b: Nat) -> True_(Nat.is_le(b, Nat.add(a, b))):
  match a:
    case 0n:
      le_refl(b)
    case 1n+(+a):
      le_trans(b, Nat.add(a, b), 1n+Nat.add(a, b), more_le(a, b), le_up(Nat.add(a, b)))

def slide_one(a: Nat, +t: Nat) -> True_(Nat.is_le(Nat.add(a, 1n+t), 1n+Nat.add(a, t))):
  match a:
    case 0n:
      le_refl(t)
    case 1n+a:
      slide_one(a, t)

def none_le(n: Nat) -> True_(Nat.is_le(0n, n)):
  match n:
    case 0n:
      {==}
    case 1n+_:
      {==}

def max_low(a: Nat, b: Nat, top: Nat, x: True_(Nat.is_le(a, top)), y: True_(Nat.is_le(b, top))) -> True_(Nat.is_le(Nat.max(a, b), top)):
  match a b top:
    case 0n _ _:
      y
    case 1n+_ 0n _:
      x
    case 1n+a 1n+b 0n:
      x
    case 1n+a 1n+b 1n+top:
      max_low(a, b, top, x, y)

def pick_low(it: Bool, n: Nat, top: Nat, h: If(it, Nat.is_le(n, top))) -> True_(Nat.is_le(Bool.pick(Nat, it, n, 0n), top)):
  match it:
    case True{}:
      h
    case False{}:
      none_le(top)

def le_both(a: Nat, b: Nat, x: True_(Nat.is_le(a, b)), y: True_(Nat.is_le(b, a))) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+b:
      Empty.absurd({0n == 1n+b : Nat}, never(y))
    case 1n+a 0n:
      Empty.absurd({1n+a == 0n : Nat}, never(x))
    case 1n+a 1n+b:
      Equal.cong(Nat, Nat, n => 1n+n, a, b, le_both(a, b, x, y))
