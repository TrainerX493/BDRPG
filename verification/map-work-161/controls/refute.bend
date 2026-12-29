import Base
import ./subject.bend as M
import ./statements.bend as L

# What the refutations share. controls.py puts this beside a broken subject.bend.

# The law as a plain claim. law_is.bend checks that this is what it says.
def Law() -> Type:
  @start: List<&2, Nat> -> @history: List<&2, M.Step> -> @map: Nat -> L.Keeps(start, history, map)

# Steps in the order in which they happen.
def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def after(steps: List<&2, M.Step>) -> List<&2, M.Step>:
  tell(steps, Nil{})

# Maps 0 and 1 hold 10 and 20.
def two() -> List<&2, Nat>:
  [10n, 20n]

# Rows that can't be equal.

def same_list(a: List<&2, Nat>, b: List<&2, Nat>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case Con{x, xs} Con{y, ys}:
      Bool.and(Nat.is_eq(x, y), same_list(xs, ys))
    case _ _:
      False{}

def same_row(a: Maybe<&2, L.Row>, b: Maybe<&2, L.Row>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{L.Row{x, xs, us}} Some{L.Row{y, ys, vs}}:
      Bool.and(Nat.is_eq(x, y), Bool.and(same_list(xs, ys), same_list(us, vs)))
    case _ _:
      False{}

def Holds(b: Bool) -> Type:
  match b:
    case True{}:
      Unit
    case False{}:
      Empty

def differ(-a: Maybe<&2, L.Row>, -b: Maybe<&2, L.Row>, same: {same_row(a, a) == True{} : Bool},
    not: {same_row(a, b) == False{} : Bool}, equal: {a == b : Maybe<&2, L.Row>}) -> Empty:
  %not : Holds(_)
  %equal : Holds(same_row(a, _))
  %Equal.sym(Bool, same_row(a, a), True{}, same) : Holds(_)
  Unit{}

# A Yes on map 1 to a question that was about map 0.
def wrong_map(asked: {0n == 1n : Nat}) -> Empty:
  %asked : Holds(Nat.is_eq(0n, _))
  Unit{}

def value(content: Maybe<&2, Nat>) -> Nat:
  match content:
    case None{}:
      0n
    case Some{n}:
      n

# The map no longer holds what it held then.
def other_content(-now: Nat, -then: Nat, not: {Nat.is_eq(now, then) == False{} : Bool},
    shown: {Some{now} == Some{then} : Maybe<&2, Nat>}, same: {Nat.is_eq(then, then) == True{} : Bool}) -> Empty:
  %not : Holds(_)
  %Equal.sym(Maybe<&2, Nat>, Some{now}, Some{then}, shown) : Holds(Nat.is_eq(value(_), then))
  %Equal.sym(Bool, Nat.is_eq(then, then), True{}, same) : Holds(_)
  Unit{}

def neither(-A: Type, -B: Type, claim: Or(A, B), a: A -> Empty, b: B -> Empty) -> Empty:
  match claim:
    case Inl{x}:
      a(x)
    case Inr{x}:
      b(x)

def left(-A: Type, -B: Type, both: Pair(A, B)) -> A:
  match both:
    case (a, _):
      a

def right(-A: Type, -B: Type, both: Pair(A, B)) -> B:
  match both:
    case (_, b):
      b

# A long history, one step at a time: the kernel would unfold a history that is written out over and
# over. `w` is the world after it.

def next(-history: List<&2, M.Step>, -step: M.Step, -w: M.World, now: {M.run(two(), history) == w : M.World}) ->
    {M.run(two(), step <> history) == M.step(w, step) : M.World}:
  %now : {M.step(M.run(two(), history), step) == M.step(_, step) : M.World}
  {==}

# What the law says of a change of map 0 then.
def then_edit(claim: Law(), history: List<&2, M.Step>, -w: M.World, new: Nat, now: {M.run(two(), history) == w : M.World},
    open: {L.open(two(), history) == 0n : Nat}) ->
    {L.row.of(M.at(M.Sheet, L.maps(M.step(w, M.Edit{Some{new}})), 0n)) ==
      L.edited(Some{new}, L.row.of(M.at(M.Sheet, L.maps(w), 0n))) : Maybe<&2, L.Row>}:
  %now : {L.row.of(M.at(M.Sheet, L.maps(M.step(_, M.Edit{Some{new}})), 0n)) ==
      L.edited(Some{new}, L.row.of(M.at(M.Sheet, L.maps(_), 0n))) : Maybe<&2, L.Row>}
  %open : L.Choice(Nat.is_eq(0n, _), L.Does(M.Edit{Some{new}}, two(), history, 0n), L.Same(two(), history, M.Edit{Some{new}}, 0n))
  claim(two())(M.Edit{Some{new}} <> history)(0n)
