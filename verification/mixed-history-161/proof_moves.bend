import Base
import ./source/port.bend as K
import ./source/reference.bend as R
import ./proof_views.bend as V
import ./proof_carrier.bend as P

def undo_witness(+tag: K.Payload, +before: P.History, +key: K.MapKey, +ordinal: Nat) ->
    P.Witness(tag, before, key, ordinal, K.Undo{}):
  match before:
    case P.SamePayload{Nil{}, P.BareFrame{_, _, P.Mutable{_, _, _}}, _}:
      P.convey(tag, before, key, ordinal, K.Undo{},
        P.LocalWitness{before, K.Exhausted{}}, {==}, {==})
    case P.SamePayload{+previous <> +past,
        P.BareFrame{id, rev, P.Mutable{h, start, direction}}, +future}:
      now = {P.BareFrame{id, rev, P.Mutable{h, start, direction}} : P.Frame}
      P.convey(tag, before, key, ordinal, K.Undo{},
        P.LocalWitness{P.SamePayload{past, previous, now <> future}, K.Moved{}}, {==}, {==})

def position(line: R.Timeline) -> Nat:
  R.Indexed{_, i} = line
  i

def redo_lookup(+tag: K.Payload, +before: P.History, key: K.MapKey, ordinal: Nat,
    found: Maybe<&2, K.Frame>) -> R.Local:
  P.realize(tag, before, R.advance_if(found, 1n+position(P.timeline(tag, before))), key, ordinal)

def redo_witness(+tag: K.Payload, +before: P.History, +key: K.MapKey, +ordinal: Nat) ->
    P.Witness(tag, before, key, ordinal, K.Redo{}):
  match before:
    case P.SamePayload{+past, P.BareFrame{+id, +rev, P.Mutable{+h, +start, +direction}}, Nil{}}:
      +p = P.stack(past, tag)
      +c = P.frame(tag, P.BareFrame{id, rev, P.Mutable{h, start, direction}})
      P.convey(tag, before, key, ordinal, K.Redo{},
        P.LocalWitness{before, K.Exhausted{}}, {==},
        Equal.cong(Maybe<&2, K.Frame>, R.Local, found => redo_lookup(tag, before, key, ordinal, found),
          R.at(V.frames(p, c, Nil{}), 1n+V.depth(p)), None{}, V.actual_ahead(p, c, Nil{})))
    case P.SamePayload{+past, P.BareFrame{+id, +rev, P.Mutable{+h, +start, +direction}},
        +next <> +rest}:
      +now = {P.BareFrame{id, rev, P.Mutable{h, start, direction}} : P.Frame}
      +p = P.stack(past, tag)
      +c = P.frame(tag, now)
      +f = P.stack(next <> rest, tag)
      P.convey(tag, before, key, ordinal, K.Redo{},
        P.LocalWitness{P.SamePayload{now <> past, next, rest}, K.Moved{}}, {==},
        Equal.cong(Maybe<&2, K.Frame>, R.Local, found => redo_lookup(tag, before, key, ordinal, found),
          R.at(V.frames(p, c, f), 1n+V.depth(p)), Some{P.frame(tag, next)}, V.actual_ahead(p, c, f)))
