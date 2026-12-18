import Base
import ./source/port.bend as K
import ./source/admission.bend as D
import ./source/subject.bend as S
import ./source/reference.bend as R
import ./proof_logic.bend as L
import ./proof_views.bend as V
import ./proof_carrier.bend as P
import ./proof_local.bend as Local

type Next is Data:
  NextWorld{opened: K.MapKey, a: P.History, b: P.History, receipt: K.Receipt}

def opened(next: Next) -> K.MapKey:
  NextWorld{active, _, _, _} = next
  active

def left(next: Next) -> P.History:
  NextWorld{_, a, _, _} = next
  a

def right(next: Next) -> P.History:
  NextWorld{_, _, b, _} = next
  b

def receipt(next: Next) -> K.Receipt:
  NextWorld{_, _, _, result} = next
  result

def after(profile: K.Profile, next: Next) -> S.World:
  NextWorld{active, a, b, _} = next
  P.full_world(profile, active, a, b)

def planned_open(open: K.MapKey, request: K.Request) -> K.MapKey:
  match request:
    case K.Open{dest}:
      dest
    case K.Intended{_, _}:
      open

def permits(profile: K.Profile, open: K.MapKey, request: K.Request) -> Bool:
  match request:
    case K.Open{_}:
      True{}
    case K.Intended{+target, operation}:
      Bool.and(D.same_map(open, target), D.typed_arguments(profile, target, operation))

def assoc_and(+a: Bool, +b: Bool, +c: Bool) ->
    {Bool.and(a, Bool.and(b, c)) == Bool.and(Bool.and(a, b), c) : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      {==}

def grammar(+profile: K.Profile, +open: K.MapKey, +request: K.Request, +tail: List<&2, K.Request>) ->
    {D.planned_tape(request <> tail, profile, open) ==
      Bool.and(permits(profile, open, request), D.planned_tape(tail, profile, planned_open(open, request))) : Bool}:
  match request:
    case K.Open{_}:
      {==}
    case K.Intended{+key, operation}:
      assoc_and(D.same_map(open, key), D.typed_arguments(profile, key, operation),
        D.planned_tape(tail, profile, open))

def Effects(-profile: K.Profile, -open: K.MapKey, -a: P.History, -b: P.History,
    -request: K.Request, -ordinal: Nat, -next: Next) -> Type:
  {S.dispatch(P.full_world(profile, open, a, b), S.strip_intent(request), ordinal) ==
    S.Advanced{after(profile, next), receipt(next)} : S.Advance} &
  {R.expected_step(V.world(P.full_world(profile, open, a, b)), request, ordinal) ==
    Some{R.ExpectedAdvance{V.world(after(profile, next)), receipt(next)}} : Maybe<&2, R.Advance>} &
  {opened(next) == planned_open(open, request) : K.MapKey}

def Witness(-profile: K.Profile, -open: K.MapKey, -a: P.History, -b: P.History,
    -request: K.Request, -ordinal: Nat) -> Type:
  &next: Next -> Effects(profile, open, a, b, request, ordinal, next)

def exhibit_a(+profile: K.Profile, +a: P.History, +b: P.History,
    +op: K.Operation, +ordinal: Nat, +effect: P.Effect,
    direct: {S.typed_local(P.subject(P.payload(profile, K.A{}), a), op, K.A{}, ordinal) ==
      P.actual(P.payload(profile, K.A{}), effect) : S.Local},
    ordered: {R.expected_local(P.timeline(P.payload(profile, K.A{}), a), op, K.A{}, ordinal) ==
      Some{P.predicted(P.payload(profile, K.A{}), effect)} : Maybe<&2, R.Local>}) ->
    Witness(profile, K.A{}, a, b, K.Intended{K.A{}, op}, ordinal):
  match effect:
    case P.LocalWitness{next, outcome}:
      -ta = P.payload(profile, K.A{})
      -tb = P.payload(profile, K.B{})
      -b0 = P.subject(tb, b)
      -b1 = P.timeline(tb, b)
      (NextWorld{K.A{}, next, b, K.Said{K.UsedOn{K.A{}, op}, outcome}},
        (Equal.cong(S.Local, S.Advance, e => S.finish_a(e, b0, op),
            S.typed_local(P.subject(ta, a), op, K.A{}, ordinal), P.actual(ta, effect), direct),
          (Equal.cong(Maybe<&2, R.Local>, Maybe<&2, R.Advance>, e => R.set_a(e, K.A{}, b1, op),
            R.expected_local(P.timeline(ta, a), op, K.A{}, ordinal), Some{P.predicted(ta, effect)}, ordered),
            {==})))

def exhibit_b(+profile: K.Profile, +a: P.History, +b: P.History,
    +op: K.Operation, +ordinal: Nat, +effect: P.Effect,
    direct: {S.typed_local(P.subject(P.payload(profile, K.B{}), b), op, K.B{}, ordinal) ==
      P.actual(P.payload(profile, K.B{}), effect) : S.Local},
    ordered: {R.expected_local(P.timeline(P.payload(profile, K.B{}), b), op, K.B{}, ordinal) ==
      Some{P.predicted(P.payload(profile, K.B{}), effect)} : Maybe<&2, R.Local>}) ->
    Witness(profile, K.B{}, a, b, K.Intended{K.B{}, op}, ordinal):
  match effect:
    case P.LocalWitness{next, outcome}:
      -ta = P.payload(profile, K.A{})
      -tb = P.payload(profile, K.B{})
      -a0 = P.subject(ta, a)
      -a1 = P.timeline(ta, a)
      (NextWorld{K.B{}, a, next, K.Said{K.UsedOn{K.B{}, op}, outcome}},
        (Equal.cong(S.Local, S.Advance, e => S.finish_b(e, a0, op),
            S.typed_local(P.subject(tb, b), op, K.B{}, ordinal), P.actual(tb, effect), direct),
          (Equal.cong(Maybe<&2, R.Local>, Maybe<&2, R.Advance>, e => R.set_b(e, K.B{}, a1, op),
            R.expected_local(P.timeline(tb, b), op, K.B{}, ordinal), Some{P.predicted(tb, effect)}, ordered),
            {==})))

def finish_a(+profile: K.Profile, +a: P.History, +b: P.History,
    +op: K.Operation, +ordinal: Nat,
    established: P.Witness(P.payload(profile, K.A{}), a, K.A{}, ordinal, op)) ->
    Witness(profile, K.A{}, a, b, K.Intended{K.A{}, op}, ordinal):
  (effect, (direct, ordered)) = established
  exhibit_a(profile, a, b, op, ordinal, effect, direct, ordered)

def finish_b(+profile: K.Profile, +a: P.History, +b: P.History,
    +op: K.Operation, +ordinal: Nat,
    established: P.Witness(P.payload(profile, K.B{}), b, K.B{}, ordinal, op)) ->
    Witness(profile, K.B{}, a, b, K.Intended{K.B{}, op}, ordinal):
  (effect, (direct, ordered)) = established
  exhibit_b(profile, a, b, op, ordinal, effect, direct, ordered)

def one(+profile: K.Profile, +open: K.MapKey, +a: P.History, +b: P.History,
    +request: K.Request, +ordinal: Nat, admitted: {permits(profile, open, request) == True{} : Bool}) ->
    Witness(profile, open, a, b, request, ordinal):
  match open request:
    case _ K.Open{+destination}:
      (NextWorld{destination, a, b, K.Said{K.UsedOpen{destination}, K.Opened{}}},
        ({==}, ({==}, {==})))
    case K.A{} K.Intended{K.A{}, +op}:
      finish_a(profile, a, b, op, ordinal, Local.local(profile, a, K.A{}, ordinal, op, admitted))
    case K.B{} K.Intended{K.B{}, +op}:
      finish_b(profile, a, b, op, ordinal, Local.local(profile, b, K.B{}, ordinal, op, admitted))
    case K.A{} K.Intended{K.B{}, _}:
      L.impossible(Witness(profile, open, a, b, request, ordinal), admitted)
    case K.B{} K.Intended{K.A{}, _}:
      L.impossible(Witness(profile, open, a, b, request, ordinal), admitted)
