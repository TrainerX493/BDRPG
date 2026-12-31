import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./refute.bend as R

# The claims that the refutations refute are the laws: each gives the other. The laws come with
# their real proofs.

def first_law() -> R.All_is_saved():
  start => home => history => no_mark => L.no_mark_means_all_is_saved(start, home, history, no_mark)

def second_law() -> R.Goes_away():
  start => home => history => as_saved => no_new_name => L.the_mark_goes_away_again(start, home, history, as_saved, no_new_name)

def first_claim(claim: R.All_is_saved(), +start: List<&2, M.Sheet>, +home: Nat, +history: List<&2, M.Step>,
    no_mark: {M.mark(M.run(start, home, history)) == False{} : Bool}) ->
    {M.file(M.run(start, home, history), L.folder(home, history)) ==
      Some{L.project(start, history)} : Maybe<&2, List<&2, M.Sheet>>}:
  claim(start)(home)(history)(no_mark)

def second_claim(claim: R.Goes_away(), +start: List<&2, M.Sheet>, +home: Nat, +history: List<&2, M.Step>,
    as_saved: {L.project(start, history) == L.saved(start, history) : List<&2, M.Sheet>},
    no_new_name: {L.renamed(history) == False{} : Bool}) ->
    {M.mark(M.run(start, home, history)) == False{} : Bool}:
  claim(start)(home)(history)(as_saved)(no_new_name)
