import Base
import ./domain.bend as D
import ./subject.bend as S
import ./prior_r3/identity_helpers.bend as I
import ./prior_r3/port.bend as P

def false_from_exclusion(b: Bool, exclude: {b == True{} : Bool} -> Empty) ->
    {b == False{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, exclude({==}))

def not_truth_false(b: Bool, truth: {Bool.not(b) == True{} : Bool}) ->
    {b == False{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, I.false_not_true(truth))

def not_from_false(b: Bool, falsehood: {b == False{} : Bool}) ->
    {Bool.not(b) == True{} : Bool}:
  %Equal.sym(Bool, b, False{}, falsehood) : {Bool.not(_) == True{} : Bool}
  {==}

def transition_self(a: D.TransitionId) -> {S.same_transition(a, a) == True{} : Bool}:
  D.TransitionId{+bits} = a
  I.word_eq_complete(64n, bits, bits, {==})

def transition_complete(a: D.TransitionId, -b: D.TransitionId,
    same: {a == b : D.TransitionId}) -> {S.same_transition(a, b) == True{} : Bool}:
  %same : {S.same_transition(a, _) == True{} : Bool}
  transition_self(a)

def transition_sound(a: D.TransitionId, b: D.TransitionId,
    yes: {S.same_transition(a, b) == True{} : Bool}) -> {a == b : D.TransitionId}:
  D.TransitionId{+x} = a
  D.TransitionId{+y} = b
  Equal.cong(Word(64n), D.TransitionId, w => D.TransitionId{w}, x, y,
    I.word_eq_sound(64n, x, y, yes))

def transition_absent(+stored: D.TransitionId, +asked: D.TransitionId,
    absent: {asked == stored : D.TransitionId} -> Empty) ->
    {S.same_transition(stored, asked) == False{} : Bool}:
  false_from_exclusion(S.same_transition(stored, asked),
    yes => absent(Equal.sym(D.TransitionId, stored, asked,
      transition_sound(stored, asked, yes))))

def reverse_tile_neq(+a: P.TileId, +b: P.TileId, no: {P.same_tile(a, b) == False{} : Bool}) ->
    {P.same_tile(b, a) == False{} : Bool}:
  false_from_exclusion(P.same_tile(b, a),
    yes => I.false_not_true(Equal.trans(Bool, False{}, P.same_tile(a, b), True{},
      Equal.sym(Bool, P.same_tile(a, b), False{}, no),
      I.tile_complete(a, b, Equal.sym(P.TileId, b, a, I.tile_sound(b, a, yes))))))
