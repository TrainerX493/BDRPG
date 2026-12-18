import Base

# Logic lemmas. Every branch is constructive; no new assumptions.
def contradiction_shape(b: Bool) -> Type:
  match b:
    case False{}:
      Unit
    case True{}:
      Empty

def impossible(-P: Type, e: {False{} == True{} : Bool}) -> P:
  Empty.absurd(P, %e : contradiction_shape(_); Unit{})

def impossible_rev(-P: Type, e: {True{} == False{} : Bool}) -> P:
  impossible(P, Equal.sym(Bool, True{}, False{}, e))

def and_left(a: Bool, -b: Bool, e: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool}:
  match a:
    case False{}:
      e
    case True{}:
      {==}

def and_right(a: Bool, b: Bool, e: {Bool.and(a, b) == True{} : Bool}) ->
    {b == True{} : Bool}:
  match a b:
    case False{} False{}:
      e
    case False{} True{}:
      {==}
    case True{} _:
      e

def split_and(+a: Bool, +b: Bool, e: {Bool.and(a, b) == True{} : Bool}) ->
    {a == True{} : Bool} & {b == True{} : Bool}:
  match a:
    case False{}:
      impossible({a == True{} : Bool} & {b == True{} : Bool}, e)
    case True{}:
      ({==}, e)

def when_or(a: Bool, -b: Bool, -P: Type, e: {Bool.or(a, b) == True{} : Bool},
    left: {a == True{} : Bool} -> P, right: {b == True{} : Bool} -> P) -> P:
  match a:
    case False{}:
      right(e)
    case True{}:
      left({==})

def copy_true(a: Bool, e: {a == True{} : Bool}) ->
    {a == True{} : Bool} & {a == True{} : Bool}:
  match a:
    case False{}:
      impossible({a == True{} : Bool} & {a == True{} : Bool}, e)
    case True{}:
      ({==}, {==})

def add_zero(+a: Nat) -> {Nat.add(a, 0n) == a : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 0n), p, add_zero(p))

def add_succ(+a: Nat, +b: Nat) -> {Nat.add(a, 1n+b) == 1n+Nat.add(a, b) : Nat}:
  match a:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(Nat, Nat, x => 1n+x, Nat.add(p, 1n+b), 1n+Nat.add(p, b), add_succ(p, b))

def and_true_right(+a: Bool) -> {Bool.and(a, True{}) == a : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}
