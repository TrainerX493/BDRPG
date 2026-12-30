import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./refute.bend as R

# The claims that the refutations refute are the laws: each gives the other. The laws come with
# their real proofs.

def first_law() -> R.Never_twice():
  history => kind => number => one => other => first => second =>
    L.a_number_is_never_given_twice(history, kind, number, one, other, first, second)

def second_law() -> R.Next_works():
  history => new => kind => L.the_next_numbers_work(history, new, kind)

def third_law() -> R.Keeps_number():
  history => kind => number => which => L.a_thing_keeps_its_number(history, kind, number, which)

def first_claim(claim: R.Never_twice(), history: List<&2, M.Step>, kind: Nat, number: Nat, one: Nat, other: Nat,
    first: {L.was(history, kind, number, one) == True{} : Bool}, second: {L.was(history, kind, number, other) == True{} : Bool}) ->
    {one == other : Nat}:
  claim(history)(kind)(number)(one)(other)(first)(second)

def second_claim(claim: R.Next_works(), +history: List<&2, M.Step>, +new: List<&2, L.New>, +kind: Nat) ->
    {M.on(M.run(M.Change{L.add(L.offered(history, new, kind))} <> history)) ==
      List.append(&2, M.Thing, M.on(M.run(history)), L.offered(history, new, kind)) : List<&2, M.Thing>}:
  claim(history)(new)(kind)

def third_claim(claim: R.Keeps_number(), +history: List<&2, M.Step>, +kind: Nat, +number: Nat, +which: Nat) ->
    {Nat.is_le(L.times(M.on(M.run(history)), kind, number, which), L.asked(history, kind, number, which)) == True{} : Bool}:
  claim(history)(kind)(number)(which)
