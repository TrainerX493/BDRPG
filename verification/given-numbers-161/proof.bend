import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./history.bend as H
import ./times.bend as O

# The three laws, from the files above. README.md says what each file proves.

def L.a_number_is_never_given_twice(history, kind, number, one, other, first, second):
  +one = one
  +other = other
  F.eq_true(one, other, H.same_thing(history, kind, number, one, other, first, second))

def L.the_next_numbers_work(history, new, kind):
  H.next_works(history, new, kind)

def L.a_thing_keeps_its_number(history, kind, number, which):
  O.keeps_its_number(history, kind, number, which)
