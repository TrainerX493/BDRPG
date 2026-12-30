import Base
import ./subject.bend as M
import ./facts.bend as F

# The list of the maps that aren't as they were saved: which numbers are in it after a comparison.

def has(numbers: List<&2, Nat>, +i: Nat) -> Bool:
  match numbers:
    case Nil{}:
      False{}
    case Con{x, rest}:
      Bool.or(Nat.is_eq(x, i), has(rest, i))

def dropped(e: Bool, -h: Bool) -> {Bool.pick(Bool, e, False{}, h) == Bool.pick(Bool, e, False{}, Bool.or(e, h)) : Bool}:
  match e:
    case True{}:
      {==}
    case False{}:
      {==}

# Another number than m stays in the list.
def kept(b: Bool, +x: Nat, +m: Nat, +i: Nat, -h: Bool, not_m: {Nat.is_eq(x, m) == False{} : Bool}, q: {Nat.is_eq(m, i) == b : Bool}) ->
    {Bool.or(Nat.is_eq(x, i), Bool.pick(Bool, b, False{}, h)) == Bool.pick(Bool, b, False{}, Bool.or(Nat.is_eq(x, i), h)) : Bool}:
  match b:
    case True{}:
      %F.eq_true(m, i, q) : {Bool.or(Nat.is_eq(x, _), False{}) == False{} : Bool}
      F.neither(Nat.is_eq(x, m), False{}, not_m, {==})
    case False{}:
      {==}

def has_without.if(b: Bool, +x: Nat, +m: Nat, +i: Nat, +rest: List<&2, Nat>, +q: {Nat.is_eq(x, m) == b : Bool},
    +so_far: {has(M.without(rest, m), i) == Bool.pick(Bool, Nat.is_eq(m, i), False{}, has(rest, i)) : Bool}) ->
    {has(Bool.pick(List<&2, Nat>, b, M.without(rest, m), x <> M.without(rest, m)), i) ==
      Bool.pick(Bool, Nat.is_eq(m, i), False{}, Bool.or(Nat.is_eq(x, i), has(rest, i))) : Bool}:
  match b:
    case True{}:
      %Equal.sym(Nat, x, m, F.eq_true(x, m, q)) : {has(M.without(rest, m), i) == Bool.pick(Bool, Nat.is_eq(m, i), False{}, Bool.or(Nat.is_eq(_, i), has(rest, i))) : Bool}
      %dropped(Nat.is_eq(m, i), has(rest, i)) : {has(M.without(rest, m), i) == _ : Bool}
      so_far
    case False{}:
      %Equal.sym(Bool, has(M.without(rest, m), i), Bool.pick(Bool, Nat.is_eq(m, i), False{}, has(rest, i)), so_far) :
        {Bool.or(Nat.is_eq(x, i), _) == Bool.pick(Bool, Nat.is_eq(m, i), False{}, Bool.or(Nat.is_eq(x, i), has(rest, i))) : Bool}
      kept(Nat.is_eq(m, i), x, m, i, has(rest, i), q, {==})

def nothing_there(b: Bool) -> {False{} == Bool.pick(Bool, b, False{}, False{}) : Bool}:
  match b:
    case True{}:
      {==}
    case False{}:
      {==}

# Taking m out: m isn't in the list any more, and every other number is as before.
def has_without(numbers: List<&2, Nat>, +m: Nat, +i: Nat) ->
    {has(M.without(numbers, m), i) == Bool.pick(Bool, Nat.is_eq(m, i), False{}, has(numbers, i)) : Bool}:
  match numbers:
    case Nil{}:
      nothing_there(Nat.is_eq(m, i))
    case Con{+x, +rest}:
      has_without.if(Nat.is_eq(x, m), x, m, i, rest, {==}, has_without(rest, m, i))

def put_first(e: Bool, -h: Bool) -> {Bool.or(e, h) == Bool.pick(Bool, e, True{}, h) : Bool}:
  match e:
    case True{}:
      {==}
    case False{}:
      {==}

# After comparing map m: m is in the list if it isn't the same, and every other number is as before.
def compared(same: Bool, +unsaved: List<&2, Nat>, +m: Nat, +i: Nat) ->
    {has(Bool.pick(List<&2, Nat>, same, M.without(unsaved, m), m <> unsaved), i) ==
      Bool.pick(Bool, Nat.is_eq(m, i), Bool.not(same), has(unsaved, i)) : Bool}:
  match same:
    case True{}:
      has_without(unsaved, m, i)
    case False{}:
      put_first(Nat.is_eq(m, i), has(unsaved, i))
