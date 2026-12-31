import Base
import ./subject.bend as M
import ./statements.bend as L

# What the refutations share. controls.py puts this beside a broken subject.bend.

# The laws as plain claims. law_is.bend checks that this is what they say.

def Nothing_else_goes() -> Type:
  @start: M.Version -> @history: List<&2, M.Step> -> @request: M.Request -> @thing: M.Thing ->
    {L.there(L.now(start, history), thing) == True{} : Bool} ->
    {L.safe(request, L.after(start, history, request), thing) == True{} : Bool}

def Picked_is_gone() -> Type:
  @start: M.Version -> @history: List<&2, M.Step> -> @floors: List<&2, M.Place> -> @sides: List<&2, M.Line> -> @thing: M.Thing ->
    {L.there(L.after(start, history, M.Erase{floors, sides}), thing) == True{} : Bool} ->
    {Bool.and(L.there(L.now(start, history), thing), Bool.not(L.picked(floors, sides, thing))) == True{} : Bool}

def Has_its_place() -> Type:
  @start: M.Version -> @history: List<&2, M.Step> ->
    {L.in_order(M.things(start)) == True{} : Bool} -> {L.in_order(L.now(start, history)) == True{} : Bool}

def Comes_back() -> Type:
  @start: M.Version -> @history: List<&2, M.Step> ->
    {L.now(start, history) == L.here(L.trail(start, history)) : List<&2, M.Thing>}

def If(b: Bool) -> Type:
  match b:
    case True{}:
      Unit
    case False{}:
      Empty

def Unless(b: Bool) -> Type:
  match b:
    case True{}:
      Empty
    case False{}:
      Unit

def false(is_true: {False{} == True{} : Bool}) -> Empty:
  %is_true : Unless(_)
  Unit{}

# Two lists that aren't the same.
def differ(-a: List<&2, M.Thing>, -b: List<&2, M.Thing>, itself: {M.same_all(a, a) == True{} : Bool}, not: {M.same_all(a, b) == False{} : Bool},
    claim: {a == b : List<&2, M.Thing>}) -> Empty:
  %not : If(_)
  %claim : If(M.same_all(a, _))
  %Equal.sym(Bool, M.same_all(a, a), True{}, itself) : If(_)
  Unit{}

# The fourth law is false for this start and this history.
def lost(+start: M.Version, +history: List<&2, M.Step>, itself: {M.same_all(L.now(start, history), L.now(start, history)) == True{} : Bool},
    not: {M.same_all(L.now(start, history), L.here(L.trail(start, history))) == False{} : Bool}, claim: Comes_back()) -> Empty:
  differ(L.now(start, history), L.here(L.trail(start, history)), itself, not, claim(start)(history))
