import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./supporting.bend as S
import ./refute.bend as R

# The claims that the refutations refute are the two laws and four of the supporting results: each
# of those gives its claim.

def law_1() -> R.Law1():
  history => step => folder => path => L.no_unseen_work_is_replaced(history, step, folder, path)

def law_2() -> R.Law2():
  history => e => button => id => path => version => quiet => wanted => there =>
    L.a_healthy_save_goes_through(history, e, button, id, path, version, quiet, wanted, there)

def result_4() -> R.Asks():
  history => e => path => held => version => calm => has => elsewhere => there => not_barred =>
    S.save_as_asks(history, e, path, held, version, calm, has, elsewhere, there, not_barred)

def result_5() -> R.KeepsEdits():
  history => step => e => kept => S.a_save_keeps_the_edits(history, step, e, kept)

def result_6() -> R.Ends():
  history => e => id => S.every_save_ends(history, e, id)

def result_7() -> R.NoCloses():
  history => e => path => found => asks => S.no_closes_the_question(history, e, path, found, asks)
