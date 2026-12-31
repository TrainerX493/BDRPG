import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./refute.bend as R

# The claims that the refutations refute are the laws: each gives the other. The laws come with
# their real proofs.

def first_law() -> R.Nothing_else_goes():
  start => history => request => thing => was => L.nothing_else_goes(start, history, request, thing, was)

def second_law() -> R.Picked_is_gone():
  start => history => floors => sides => thing => left => L.what_you_pick_is_gone(start, history, floors, sides, thing, left)

def third_law() -> R.Has_its_place():
  start => history => opened => L.everything_has_its_place(start, history, opened)

def fourth_law() -> R.Comes_back():
  start => history => L.it_all_comes_back(start, history)

def first_claim(claim: R.Nothing_else_goes(), start: M.Version, history: List<&2, M.Step>, request: M.Request, thing: M.Thing,
    was: {L.there(L.now(start, history), thing) == True{} : Bool}) -> {L.safe(request, L.after(start, history, request), thing) == True{} : Bool}:
  claim(start)(history)(request)(thing)(was)

def second_claim(claim: R.Picked_is_gone(), start: M.Version, history: List<&2, M.Step>, floors: List<&2, M.Place>, sides: List<&2, M.Line>, thing: M.Thing,
    left: {L.there(L.after(start, history, M.Erase{floors, sides}), thing) == True{} : Bool}) ->
    {Bool.and(L.there(L.now(start, history), thing), Bool.not(L.picked(floors, sides, thing))) == True{} : Bool}:
  claim(start)(history)(floors)(sides)(thing)(left)

def third_claim(claim: R.Has_its_place(), start: M.Version, history: List<&2, M.Step>, opened: {L.in_order(M.things(start)) == True{} : Bool}) ->
    {L.in_order(L.now(start, history)) == True{} : Bool}:
  claim(start)(history)(opened)

def fourth_claim(claim: R.Comes_back(), start: M.Version, history: List<&2, M.Step>) -> {L.now(start, history) == L.here(L.trail(start, history)) : List<&2, M.Thing>}:
  claim(start)(history)
