import Base
import ./subject.bend as M
import ./statements.bend as L

# Facts about truth values, numbers, lists and rows that the proof uses.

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

def eq_refl(n: Nat) -> True_(Nat.is_eq(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+p:
      eq_refl(p)

def eq_true(a: Nat, b: Nat, h: True_(Nat.is_eq(a, b))) -> {a == b : Nat}:
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+q:
      Empty.absurd({0n == 1n+q : Nat}, never(h))
    case 1n+p 0n:
      Empty.absurd({1n+p == 0n : Nat}, never(h))
    case 1n+p 1n+q:
      Equal.cong(Nat, Nat, x => 1n+x, p, q, eq_true(p, q, h))

# A number that is below or at `last` is so for the next one too, and the next one isn't.

def le_zero(n: Nat) -> True_(Nat.is_le(0n, n)):
  match n:
    case 0n:
      {==}
    case 1n+_:
      {==}

def le_refl(n: Nat) -> True_(Nat.is_le(n, n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      le_refl(n)

def le_up(n: Nat, last: Nat, h: True_(Nat.is_le(n, last))) -> True_(Nat.is_le(n, 1n+last)):
  match n last:
    case 0n _:
      {==}
    case 1n+n 0n:
      Empty.absurd(True_(Nat.is_le(1n+n, 1n)), never(h))
    case 1n+n 1n+last:
      le_up(n, last, h)

def next_is_new(last: Nat) -> False_(Nat.is_le(1n+last, last)):
  match last:
    case 0n:
      {==}
    case 1n+last:
      next_is_new(last)

# The table of maps. `put` changes one place that is there, and nothing else.

def replaced(old: Maybe<&2, M.Sheet>, new: M.Sheet) -> Maybe<&2, M.Sheet>:
  match old:
    case None{}:
      None{}
    case Some{_}:
      Some{new}

def put_here(maps: List<&2, M.Sheet>, i: Nat, -new: M.Sheet) ->
    {M.at(M.Sheet, M.put(M.Sheet, maps, i, new), i) == replaced(M.at(M.Sheet, maps, i), new) : Maybe<&2, M.Sheet>}:
  match maps i:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{_, rest} 1n+i:
      put_here(rest, i, new)

def put_elsewhere(maps: List<&2, M.Sheet>, i: Nat, map: Nat, -new: M.Sheet, other: False_(Nat.is_eq(map, i))) ->
    {M.at(M.Sheet, M.put(M.Sheet, maps, i, new), map) == M.at(M.Sheet, maps, map) : Maybe<&2, M.Sheet>}:
  match maps i map:
    case Nil{} _ _:
      {==}
    case Con{first, rest} 0n 0n:
      Empty.absurd({Some{new} == Some{first} : Maybe<&2, M.Sheet>}, clash(True{}, other, {==}))
    case Con{_, _} 0n 1n+_:
      {==}
    case Con{_, _} 1n+_ 0n:
      {==}
    case Con{_, rest} 1n+i 1n+map:
      put_elsewhere(rest, i, map, new, other)

def put_there(maps: List<&2, M.Sheet>, i: Nat, map: Nat, -new: M.Sheet) ->
    {M.is_some(M.Sheet, M.at(M.Sheet, M.put(M.Sheet, maps, i, new), map)) == M.is_some(M.Sheet, M.at(M.Sheet, maps, map)) : Bool}:
  match maps i map:
    case Nil{} _ _:
      {==}
    case Con{_, _} 0n 0n:
      {==}
    case Con{_, _} 0n 1n+_:
      {==}
    case Con{_, _} 1n+_ 0n:
      {==}
    case Con{_, rest} 1n+i 1n+map:
      put_there(rest, i, map, new)

# A project as it is opened.

def opens(start: List<&2, Nat>, map: Nat) -> {L.row.of(M.at(M.Sheet, M.fresh(start), map)) == L.opened(start, map) : Maybe<&2, L.Row>}:
  match start map:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{_, rest} 1n+map:
      opens(rest, map)

def opens_there(start: List<&2, Nat>, map: Nat) -> {M.is_some(M.Sheet, M.at(M.Sheet, M.fresh(start), map)) == L.has(start, map) : Bool}:
  match start map:
    case Nil{} _:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{_, rest} 1n+map:
      opens_there(rest, map)

# The first versions hold what the first contents say.
def contents_first(versions: List<&2, M.Version>, n: Nat) ->
    {L.contents(M.first(M.Version, versions, n)) == L.up_to(L.contents(versions), n) : List<&2, Nat>}:
  match versions n:
    case Nil{} _:
      {==}
    case Con{M.Version{_, _}, _} 0n:
      {==}
    case Con{M.Version{_, +content}, +rest} 1n+(+n):
      Equal.cong(List<&2, Nat>, List<&2, Nat>, xs => content <> xs, L.contents(M.first(M.Version, rest, n)),
        L.up_to(L.contents(rest), n), contents_first(rest, n))

# Two rows with the same number of steps can't be one longer than each other.

def count(items: List<&2, Nat>) -> Nat:
  match items:
    case Nil{}:
      0n
    case Con{_, rest}:
      1n+count(rest)

def not_next(n: Nat) -> False_(Nat.is_eq(n, 1n+n)):
  match n:
    case 0n:
      {==}
    case 1n+n:
      not_next(n)

def longer(+rest: List<&2, Nat>, -first: Nat, same: {rest == first <> rest : List<&2, Nat>}) -> Empty:
  clash(Nat.is_eq(count(rest), 1n+count(rest)), not_next(count(rest)),
    %same : True_(Nat.is_eq(count(rest), count(_)))
    eq_refl(count(rest)))
