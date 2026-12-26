import Base
import ../../highest-support-162/order.bend as O

# Facts that can be used more than once. `Yes(b)` says that a test comes out True.

def Yes(b: Bool) -> Data:
  match b:
    case True{}:
      Unit
    case False{}:
      Empty

def No(b: Bool) -> Data:
  Yes(Bool.not(b))

def Le(a: Nat, b: Nat) -> Data:
  Yes(Nat.is_le(a, b))

def Same(a: Nat, b: Nat) -> Data:
  Yes(Nat.is_eq(a, b))

def Both(-A: Data, -B: Data) -> Data:
  Sigma<&2, &2, A, {_ => B : @-x: A -> Data}>

def Some(-A: Data, -B: @-x: A -> Data) -> Data:
  Sigma<&2, &2, A, {B : @-x: A -> Data}>

def One(-A: Data, -B: Data) -> Data:
  Either<&2, &2, A, B>

def yes(-b: Bool, e: {b == True{} : Bool}) -> Yes(b):
  %Equal.sym(Bool, b, True{}, e) : Yes(_)
  Unit{}

def true(b: Bool, e: Yes(b)) -> {b == True{} : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      Empty.absurd({False{} == True{} : Bool}, e)

def either(b: Bool) -> One(Yes(b), No(b)):
  match b:
    case True{}:
      Inl{Unit{}}
    case False{}:
      Inr{Unit{}}

# Goes on in both cases.
def by(-A: Data, -B: Data, -C: Type, c: One(A, B), f: A -> C, g: B -> C) -> C:
  match c:
    case Inl{a}:
      f(a)
    case Inr{b}:
      g(b)

# Either a is at most b, or it isn't.
def order(+a: Nat, +b: Nat) -> One(Le(a, b), No(Nat.is_le(a, b))):
  either(Nat.is_le(a, b))

# Goes on in both orders.
def cases(-C: Type, +a: Nat, +b: Nat, f: Le(a, b) -> C, g: No(Nat.is_le(a, b)) -> C) -> C:
  by(Le(a, b), No(Nat.is_le(a, b)), C, order(a, b), f, g)

def false(b: Bool, e: No(b)) -> {b == False{} : Bool}:
  match b:
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, e)
    case False{}:
      {==}

def neither(a: Bool, -b: Bool, no: No(a || b)) -> Both(No(a), No(b)):
  match a:
    case True{}:
      Empty.absurd(Both(No(True{}), No(b)), no)
    case False{}:
      (Unit{}, no)
