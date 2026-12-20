import Base
import ./domain.bend as D
import ./fast_literal_statements.bend as L
import ./proof_identity.bend as Q
import ./witnesses.bend as W
import ./prior_r3/identity_helpers.bend as I

def missing_word_is_distinct(same: {W.absent_alias() == W.present() : D.TransitionId}) ->
    Empty:
  I.false_not_true(Q.transition_complete(W.present(), W.absent_alias(),
    Equal.sym(D.TransitionId, W.absent_alias(), W.present(), same)))

def L.absent_high_word_witness():
  (missing_word_is_distinct, ({==}, {==}))

