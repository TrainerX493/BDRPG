import Base
import ./subject.bend as M
import ./statements.bend as L

# What the refutations share. controls.py puts this beside a broken subject.bend.

# The laws as plain claims. law_is.bend checks that this is what they say.

def Never_twice() -> Type:
  @history: List<&2, M.Step> -> @kind: Nat -> @number: Nat -> @one: Nat -> @other: Nat ->
    {L.was(history, kind, number, one) == True{} : Bool} -> {L.was(history, kind, number, other) == True{} : Bool} ->
    {one == other : Nat}

def Next_works() -> Type:
  @history: List<&2, M.Step> -> @new: List<&2, L.New> -> @kind: Nat ->
    {M.on(M.run(M.Change{L.add(L.offered(history, new, kind))} <> history)) ==
      List.append(&2, M.Thing, M.on(M.run(history)), L.offered(history, new, kind)) : List<&2, M.Thing>}

def Keeps_number() -> Type:
  @history: List<&2, M.Step> -> @kind: Nat -> @number: Nat -> @which: Nat ->
    {Nat.is_le(L.times(M.on(M.run(history)), kind, number, which), L.asked(history, kind, number, which)) == True{} : Bool}

def If(b: Bool) -> Type:
  match b:
    case True{}:
      Unit
    case False{}:
      Empty

def not_the_same(same: {1n == 2n : Nat}) -> Empty:
  %same : If(Nat.is_eq(1n, _))
  Unit{}

def Unless(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def false(is_true: {False{} == True{} : Bool}) -> Empty:
  %is_true : Unless(_)
  Unit{}

def equal(a: List<&2, M.Thing>, b: List<&2, M.Thing>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{M.Thing{k, n, w, s}, a} Con{M.Thing{l, m, x, t}, b}:
      Bool.and(Bool.and(Nat.is_eq(k, l), Nat.is_eq(n, m)), Bool.and(Bool.and(Nat.is_eq(w, x), Nat.is_eq(s, t)), equal(a, b)))
    case _ _:
      False{}

# What is on the map after the new things were added, and what has to be there.
def got(+history: List<&2, M.Step>, new: List<&2, L.New>, kind: Nat) -> List<&2, M.Thing>:
  M.on(M.run(M.Change{L.add(L.offered(history, new, kind))} <> history))

def wanted(+history: List<&2, M.Step>, new: List<&2, L.New>, kind: Nat) -> List<&2, M.Thing>:
  List.append(&2, M.Thing, M.on(M.run(history)), L.offered(history, new, kind))

def next_fails(+history: List<&2, M.Step>, +new: List<&2, L.New>, +kind: Nat,
    itself: {equal(got(history, new, kind), got(history, new, kind)) == True{} : Bool},
    not: {equal(got(history, new, kind), wanted(history, new, kind)) == False{} : Bool}, claim: Next_works()) -> Empty:
  %not : If(_)
  %claim(history)(new)(kind) : If(equal(got(history, new, kind), _))
  %Equal.sym(Bool, equal(got(history, new, kind), got(history, new, kind)), True{}, itself) : If(_)
  Unit{}

# Steps in the order in which they happen.
def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

# One new thing.
def new(kind: Nat, number: Nat, which: Nat) -> M.Step:
  M.Change{[M.Add{kind, number, which, 0n}]}

def remove(kind: Nat, number: Nat) -> M.Step:
  M.Change{[M.Remove{kind, number}]}
