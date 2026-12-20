import Base

# All arithmetic below is about the approved Base's unbounded naturals.
def add_zero(a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def add_succ(a: Nat, -b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 1n+b), 1n+Nat.add(p, b), add_succ(p, b))

def add_comm(a: Nat, +b: Nat) -> {Nat.add(a, b) == Nat.add(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.add(b, 0n), b, add_zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.add(b, 1n+p), 1n+Nat.add(b, p), add_succ(b, p)) :
        {1n+Nat.add(p, b) == _ : Nat}
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, b), Nat.add(b, p), add_comm(p, b))

def add_assoc(a: Nat, -b: Nat, -c: Nat) ->
    {Nat.add(Nat.add(a, b), c) == Nat.add(a, Nat.add(b, c)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(Nat.add(p, b), c), Nat.add(p, Nat.add(b, c)),
        add_assoc(p, b, c))

def swap_first(+a: Nat, +b: Nat, -tail: Nat) ->
    {Nat.add(a, Nat.add(b, tail)) == Nat.add(b, Nat.add(a, tail)) : Nat}:
  %add_assoc(a, b, tail) : {_ == Nat.add(b, Nat.add(a, tail)) : Nat}
  %add_comm(b, a) : {Nat.add(_, tail) == Nat.add(b, Nat.add(a, tail)) : Nat}
  add_assoc(b, a, tail)

def mul_zero(a: Nat) -> {Nat.mul(a, 0n) == 0n : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      mul_zero(p)

def mul_succ(+a: Nat, +b: Nat) -> {Nat.mul(a, 1n+b) == Nat.add(a, Nat.mul(a, b)) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(p, 1n+b), Nat.add(p, Nat.mul(p, b)), mul_succ(p, b)) :
        {1n+Nat.add(b, _) == 1n+Nat.add(p, Nat.add(b, Nat.mul(p, b))) : Nat}
      Equal.cong(Nat, Nat, x => 1n+x,
        Nat.add(b, Nat.add(p, Nat.mul(p, b))), Nat.add(p, Nat.add(b, Nat.mul(p, b))),
        swap_first(b, p, Nat.mul(p, b)))

def mul_comm(+a: Nat, +b: Nat) -> {Nat.mul(a, b) == Nat.mul(b, a) : Nat}:
  match a:
    case 0n:
      Equal.sym(Nat, Nat.mul(b, 0n), 0n, mul_zero(b))
    case 1n+p:
      %Equal.sym(Nat, Nat.mul(b, 1n+p), Nat.add(b, Nat.mul(b, p)), mul_succ(b, p)) :
        {Nat.add(b, Nat.mul(p, b)) == _ : Nat}
      Equal.cong(Nat, Nat, x => Nat.add(b, x), Nat.mul(p, b), Nat.mul(b, p), mul_comm(p, b))

def false_is_unit(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def false_not_true(e: {False{} == True{} : Bool}) -> Empty:
  %e : false_is_unit(_)
  Unit{}

def eq_refl(a: Nat) -> {Nat.is_eq(a, a) == True{} : Bool}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

def eq_sound(a: Nat, b: Nat, yes: {Nat.is_eq(a, b) == True{} : Bool}) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, false_not_true(yes))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, false_not_true(yes))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, eq_sound(p, q, yes))

def eq_complete(+a: Nat, -b: Nat, same: {a == b : Nat}) -> {Nat.is_eq(a, b) == True{} : Bool}:
  %same : {Nat.is_eq(a, _) == True{} : Bool}
  eq_refl(a)

def Gap(-a: Nat, -b: Nat) -> Type:
  Exists(Nat, g => {Nat.add(a, g) == b : Nat})

def gap_step(-a: Nat, -b: Nat, r: Gap(a, b)) -> Gap(1n+a, 1n+b):
  (g, e) = r
  (g, Equal.cong(Nat, Nat, x => 1n+x, Nat.add(a, g), b, e))

def le_sound(a: Nat, b: Nat, yes: {Nat.is_le(a, b) == True{} : Bool}) -> Gap(a, b):
  match a b:
    case 0n 0n:
      (0n, {==})
    case 0n 1n+q:
      (1n+q, {==})
    case 1n+p 0n:
      Empty.absurd(Gap(1n+p, 0n), false_not_true(yes))
    case 1n+p 1n+q:
      gap_step(p, q, le_sound(p, q, yes))

def le_zero(b: Nat) -> {Nat.is_le(0n, b) == True{} : Bool}:
  match b:
    case 0n:
      {==}
    case 1n+_:
      {==}

def le_add(a: Nat, b: Nat) -> {Nat.is_le(a, Nat.add(a, b)) == True{} : Bool}:
  match a:
    case 0n:
      le_zero(b)
    case 1n+p:
      le_add(p, b)

def le_complete(+a: Nat, -b: Nat, proof: Gap(a, b)) -> {Nat.is_le(a, b) == True{} : Bool}:
  (+g, e) = proof
  %e : {Nat.is_le(a, _) == True{} : Bool}
  le_add(a, g)
