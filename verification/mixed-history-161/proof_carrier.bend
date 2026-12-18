import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_views.bend as V

# A proof carrier for the single unchanged payload of a given map.
# It is not a third history implementation: only projections and witnesses.
type Values is Data:
  Mutable{height: U32, start: U32, direction: K.Facing}

type Frame is Data:
  BareFrame{id: K.FrameId, revision: K.Revision, values: Values}

type History is Data:
  SamePayload{past: List<&2, Frame>, now: Frame, future: List<&2, Frame>}

type Effect is Data:
  LocalWitness{next: History, status: K.Outcome}

def payload(profile: K.Profile, key: K.MapKey) -> K.Payload:
  match key:
    case K.A{}:
      K.payload_a(profile)
    case K.B{}:
      K.SeedB{}

def authored(tag: K.Payload, data: Values) -> K.Authored:
  Mutable{h, s, d} = data
  K.Fields{tag, h, s, d}

def frame(tag: K.Payload, thin: Frame) -> K.Frame:
  BareFrame{id, rev, data} = thin
  K.StoredFrame{id, rev, authored(tag, data)}

def stack(xs: List<&2, Frame>, +tag: K.Payload) -> List<&2, K.Frame>:
  match xs:
    case Nil{}:
      Nil{}
    case h <> rest:
      frame(tag, h) <> stack(rest, tag)

def subject(+tag: K.Payload, history: History) -> S.History:
  SamePayload{past, now, future} = history
  S.Stacks{stack(past, tag), frame(tag, now), stack(future, tag)}

def timeline(tag: K.Payload, history: History) -> R.Timeline:
  V.line(subject(tag, history))

def current_values(history: History) -> Values:
  SamePayload{_, BareFrame{_, _, data}, _} = history
  data

def current(tag: K.Payload, history: History) -> K.Authored:
  authored(tag, current_values(history))

def fresh(+key: K.MapKey, +ordinal: Nat, data: Values) -> Frame:
  BareFrame{K.FrameName{key, ordinal}, K.RevisionName{key, ordinal}, data}

def fork(history: History, key: K.MapKey, ordinal: Nat, data: Values) -> History:
  SamePayload{past, now, _} = history
  SamePayload{now <> past, fresh(key, ordinal, data), Nil{}}

def actual(tag: K.Payload, effect: Effect) -> S.Local:
  LocalWitness{next, status} = effect
  S.MapEffect{subject(tag, next), status}

def predicted(tag: K.Payload, effect: Effect) -> R.Local:
  LocalWitness{next, status} = effect
  R.ExpectedLocal{timeline(tag, next), status}

def read_next(effect: Effect) -> History:
  LocalWitness{history, _} = effect
  history

def status(effect: Effect) -> K.Outcome:
  LocalWitness{_, result} = effect
  result

def Agreements(-tag: K.Payload, -history: History, -key: K.MapKey,
    -ordinal: Nat, -op: K.Operation, -effect: Effect) -> Type:
  {S.typed_local(subject(tag, history), op, key, ordinal) == actual(tag, effect) : S.Local} &
  {R.expected_local(timeline(tag, history), op, key, ordinal) ==
    Some{predicted(tag, effect)} : Maybe<&2, R.Local>}

def Witness(-tag: K.Payload, -history: History, -key: K.MapKey,
    -ordinal: Nat, -op: K.Operation) -> Type:
  &effect: Effect -> Agreements(tag, history, key, ordinal, op, effect)

def local_tile_agrees(+profile: K.Profile, +key: K.MapKey, +id: U32) ->
    {S.local_tile(payload(profile, key), id) == D.tile_of(profile, key, id) : Bool}:
  match profile key:
    case K.Disjoint{} K.A{}:
      {==}
    case K.Shared18{} K.A{}:
      {==}
    case K.Disjoint{} K.B{}:
      {==}
    case K.Shared18{} K.B{}:
      {==}

def plan(+tag: K.Payload, +history: History, op: K.Operation) -> R.Plan:
  R.prescribe(current(tag, history), timeline(tag, history), op)

def realize(+tag: K.Payload, +history: History, chosen: R.Plan,
    key: K.MapKey, ordinal: Nat) -> R.Local:
  R.enact(chosen, timeline(tag, history), current(tag, history), key, ordinal)

def local_at_current(+tag: K.Payload, +history: History, +op: K.Operation,
    +key: K.MapKey, +ordinal: Nat) ->
    {R.expected_local(timeline(tag, history), op, key, ordinal) ==
      Some{realize(tag, history, plan(tag, history, op), key, ordinal)} : Maybe<&2, R.Local>}:
  match history:
    case SamePayload{+past, BareFrame{+id, +rev, +data}, +future}:
      +p = stack(past, tag)
      +f = stack(future, tag)
      +c = frame(tag, BareFrame{id, rev, data})
      -row = timeline(tag, history)
      Equal.cong(Maybe<&2, K.Frame>, Maybe<&2, R.Local>,
        seen => R.with_current(seen, row, op, key, ordinal),
        R.at(V.frames(p, c, f), V.depth(p)), Some{c}, V.actual_current(p, c, f))

def convey(+tag: K.Payload, +history: History, +key: K.MapKey, +ordinal: Nat,
    +op: K.Operation, +effect: Effect,
    subject_exact: {S.typed_local(subject(tag, history), op, key, ordinal) ==
      actual(tag, effect) : S.Local},
    reference_exact: {realize(tag, history, plan(tag, history, op), key, ordinal) ==
      predicted(tag, effect) : R.Local}) -> Witness(tag, history, key, ordinal, op):
  -chosen = plan(tag, history, op)
  -produced = realize(tag, history, chosen, key, ordinal)
  -expected = predicted(tag, effect)
  (effect, (subject_exact,
    Equal.trans(Maybe<&2, R.Local>, R.expected_local(timeline(tag, history), op, key, ordinal),
      Some{produced}, Some{expected}, local_at_current(tag, history, op, key, ordinal),
      Equal.cong(R.Local, Maybe<&2, R.Local>, result => Some{result},
        produced, expected, reference_exact))))

def subject_fork(+tag: K.Payload, +history: History, +key: K.MapKey,
    +ordinal: Nat, +data: Values) ->
    {S.record(S.Branch{authored(tag, data)}, subject(tag, history), key, ordinal) ==
      actual(tag, LocalWitness{fork(history, key, ordinal, data), K.Changed{}}) : S.Local}:
  match history:
    case SamePayload{_, _, _}:
      {==}

def reference_fork(+tag: K.Payload, +history: History, +key: K.MapKey,
    +ordinal: Nat, +data: Values) ->
    {R.authored_branch(False{}, timeline(tag, history), authored(tag, data), key, ordinal) ==
      predicted(tag, LocalWitness{fork(history, key, ordinal, data), K.Changed{}}) : R.Local}:
  match history:
    case SamePayload{+past, +now, +future}:
      +p = stack(past, tag)
      +c = frame(tag, now)
      +f = stack(future, tag)
      +n = frame(tag, fresh(key, ordinal, data))
      -i = {1n+V.depth(p) : Nat}
      Equal.cong(List<&2, K.Frame>, R.Local,
        row => R.ExpectedLocal{R.Indexed{row, i}, K.Changed{}},
        V.join(V.take(V.frames(p, c, f), i), n <> Nil{}), V.frames(c <> p, n, Nil{}),
        V.branch_frames(p, c, f, n))

def seed_a() -> History:
  SamePayload{Nil{},
    BareFrame{K.FrameName{K.A{}, 0n}, K.RevisionName{K.A{}, 0n},
      Mutable{3000, 7, K.East{}}}, Nil{}}

def seed_b() -> History:
  SamePayload{Nil{},
    BareFrame{K.FrameName{K.B{}, 0n}, K.RevisionName{K.B{}, 0n},
      Mutable{3000, 16, K.West{}}}, Nil{}}

def full_world(+profile: K.Profile, open: K.MapKey, a: History, b: History) -> S.World:
  S.Live{open, subject(payload(profile, K.A{}), a), subject(payload(profile, K.B{}), b)}
