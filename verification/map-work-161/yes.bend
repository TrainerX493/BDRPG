import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./steps.bend as S
import ./rows.bend as W
import ./history.bend as H
import ./names.bend as N

# What a Yes does, by the question that the user sees.

# If every step since the question came up left the map as it was, the map still has that version.

def Quiet(asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, -history: List<&2, M.Step>, -map: Nat) -> Type:
  match asked:
    case None{}:
      Unit
    case Some{L.Asked{_, +before}}:
      L.Untouched(history, start, map) -> W.SameNumber(S.sheet(M.run(start, history), map), S.sheet(M.run(start, before), map))

def quiet_two(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, +first: List<&2, M.Step>, +map: Nat,
    same: L.Same(start, before, step, map), h: W.SameNumber(S.sheet(M.run(start, before), map), S.sheet(M.run(start, first), map))) ->
    W.SameNumber(S.sheet(M.run(start, step <> before), map), S.sheet(M.run(start, first), map)):
  Equal.trans(Nat, M.number(S.sheet(M.run(start, step <> before), map)), M.number(S.sheet(M.run(start, before), map)),
    M.number(S.sheet(M.run(start, first), map)), W.step_still(M.run(start, before), step, map, same), h)

def QuietMore(asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, -step: M.Step, -before: List<&2, M.Step>, -map: Nat) -> Type:
  match asked:
    case None{}:
      Unit
    case Some{L.Asked{_, +first}}:
      Pair(L.Same(start, before, step, map), L.Untouched(before, start, map)) ->
        W.SameNumber(S.sheet(M.run(start, step <> before), map), S.sheet(M.run(start, first), map))

def quiet_both(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, +first: List<&2, M.Step>, +map: Nat,
    h: L.Untouched(before, start, map) -> W.SameNumber(S.sheet(M.run(start, before), map), S.sheet(M.run(start, first), map)),
    left: Pair(L.Same(start, before, step, map), L.Untouched(before, start, map))) ->
    W.SameNumber(S.sheet(M.run(start, step <> before), map), S.sheet(M.run(start, first), map)):
  (same, rest) = left
  quiet_two(start, step, before, first, map, same, h(rest))

def quiet_more(asked: Maybe<&2, L.Asked>, +start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, +map: Nat,
    h: Quiet(asked, start, before, map)) -> QuietMore(asked, start, step, before, map):
  match asked:
    case None{}:
      Unit{}
    case Some{L.Asked{_, +first}}:
      left => quiet_both(start, step, before, first, map, h, left)

def quiet_ask(+start: List<&2, Nat>, +result: Maybe<&2, Nat>, +before: List<&2, M.Step>, +map: Nat) ->
    W.SameNumber(S.sheet(M.run(start, M.Ask{result} <> before), map), S.sheet(M.run(start, before), map)):
  Equal.cong(List<&2, M.Sheet>, Nat, maps => M.number(M.at(M.Sheet, maps, map)), L.maps(M.run(start, M.Ask{result} <> before)),
    L.maps(M.run(start, before)), S.step_maps(M.run(start, before), M.Ask{result}))

def as_quiet(asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, -step: M.Step, -before: List<&2, M.Step>, -map: Nat,
    same: {Pair(L.Same(start, before, step, map), L.Untouched(before, start, map)) == L.Untouched(step <> before, start, map) : Type},
    h: QuietMore(asked, start, step, before, map)) -> Quiet(asked, start, step <> before, map):
  match asked:
    case None{}:
      Unit{}
    case Some{L.Asked{_, +first}}:
      %same : _ -> W.SameNumber(S.sheet(M.run(start, step <> before), map), S.sheet(M.run(start, first), map))
      h

def quiet(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat) -> Quiet(L.question(history), start, history, map):
  match history:
    case Nil{}:
      Unit{}
    case Con{M.Ask{+result}, +before}:
      _ => quiet_ask(start, result, before, map)
    case Con{M.Grab{}, _}:
      Unit{}
    case Con{M.Yes{}, _}:
      Unit{}
    case Con{M.Cancel{}, _}:
      Unit{}
    case Con{M.Open{+opened}, +before}:
      as_quiet(L.question(before), start, M.Open{opened}, before, map, {==},
        quiet_more(L.question(before), start, M.Open{opened}, before, map, quiet(start, before, map)))
    case Con{M.Edit{+result}, +before}:
      as_quiet(L.question(before), start, M.Edit{result}, before, map, {==},
        quiet_more(L.question(before), start, M.Edit{result}, before, map, quiet(start, before, map)))
    case Con{M.Release{+result}, +before}:
      as_quiet(L.question(before), start, M.Release{result}, before, map, {==},
        quiet_more(L.question(before), start, M.Release{result}, before, map, quiet(start, before, map)))
    case Con{M.Undo{}, +before}:
      as_quiet(L.question(before), start, M.Undo{}, before, map, {==},
        quiet_more(L.question(before), start, M.Undo{}, before, map, quiet(start, before, map)))
    case Con{M.Redo{}, +before}:
      as_quiet(L.question(before), start, M.Redo{}, before, map, {==},
        quiet_more(L.question(before), start, M.Redo{}, before, map, quiet(start, before, map)))

# What a map holds is what the number of its version names, if the map is there.
def now_is(map: Maybe<&2, M.Sheet>, -last: Nat, -name: Nat -> Nat, h: N.Fits(last, name, map)) ->
    {L.now(L.row.of(map)) == Bool.pick(Maybe<&2, Nat>, M.is_some(M.Sheet, map), Some{name(M.number(map))}, None{}) : Maybe<&2, Nat>}:
  match map:
    case None{}:
      {==}
    case Some{M.Sheet{M.Version{+n, content}, _, _}}:
      (one, _) = h
      (_, named) = one
      %named : {Some{_} == Some{name(n)} : Maybe<&2, Nat>}
      {==}

def number_low(map: Maybe<&2, M.Sheet>, last: Nat, -name: Nat -> Nat, h: N.Fits(last, name, map)) -> F.True_(Nat.is_le(M.number(map), last)):
  match map:
    case None{}:
      F.le_zero(last)
    case Some{M.Sheet{M.Version{+n, _}, _, _}}:
      (one, _) = h
      (low, _) = one
      low

# So a map holds the same at two times if its version has the same number.
def SameNow(-start: List<&2, Nat>, -history: List<&2, M.Step>, -before: List<&2, M.Step>, -map: Nat) -> Data:
  {L.now(L.row(start, history, map)) == L.now(L.row(start, before, map)) : Maybe<&2, Nat>}

def same_now(+start: List<&2, Nat>, +history: List<&2, M.Step>, +before: List<&2, M.Step>, +map: Nat,
    lasts: F.True_(Nat.is_le(M.number(S.sheet(M.run(start, before), map)), S.last_of(M.run(start, before)))) ->
      N.Both(F.True_(Nat.is_le(M.number(S.sheet(M.run(start, before), map)), S.last_of(M.run(start, history)))),
        {N.named(start, history, map, M.number(S.sheet(M.run(start, before), map))) ==
          N.named(start, before, map, M.number(S.sheet(M.run(start, before), map))) : Nat}),
    number: W.SameNumber(S.sheet(M.run(start, history), map), S.sheet(M.run(start, before), map))) -> SameNow(start, history, before, map):
  %Equal.sym(Maybe<&2, Nat>, L.now(L.row(start, history, map)),
      Bool.pick(Maybe<&2, Nat>, M.is_some(M.Sheet, S.sheet(M.run(start, history), map)),
        Some{N.named(start, history, map, M.number(S.sheet(M.run(start, history), map)))}, None{}),
      now_is(S.sheet(M.run(start, history), map), S.last_of(M.run(start, history)), n => N.named(start, history, map, n), N.fits(start, history, map))) :
    {_ == L.now(L.row(start, before, map)) : Maybe<&2, Nat>}
  %Equal.sym(Maybe<&2, Nat>, L.now(L.row(start, before, map)),
      Bool.pick(Maybe<&2, Nat>, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)),
        Some{N.named(start, before, map, M.number(S.sheet(M.run(start, before), map)))}, None{}),
      now_is(S.sheet(M.run(start, before), map), S.last_of(M.run(start, before)), n => N.named(start, before, map, n), N.fits(start, before, map))) :
    {Bool.pick(Maybe<&2, Nat>, M.is_some(M.Sheet, S.sheet(M.run(start, history), map)),
        Some{N.named(start, history, map, M.number(S.sheet(M.run(start, history), map)))}, None{}) == _ : Maybe<&2, Nat>}
  %Equal.sym(Bool, M.is_some(M.Sheet, S.sheet(M.run(start, history), map)), L.has(start, map), H.there(start, history, map)) :
    {Bool.pick(Maybe<&2, Nat>, _, Some{N.named(start, history, map, M.number(S.sheet(M.run(start, history), map)))}, None{}) ==
      Bool.pick(Maybe<&2, Nat>, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)),
        Some{N.named(start, before, map, M.number(S.sheet(M.run(start, before), map)))}, None{}) : Maybe<&2, Nat>}
  %Equal.sym(Bool, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)), L.has(start, map), H.there(start, before, map)) :
    {Bool.pick(Maybe<&2, Nat>, L.has(start, map), Some{N.named(start, history, map, M.number(S.sheet(M.run(start, history), map)))}, None{}) ==
      Bool.pick(Maybe<&2, Nat>, _, Some{N.named(start, before, map, M.number(S.sheet(M.run(start, before), map)))}, None{}) : Maybe<&2, Nat>}
  %Equal.sym(Nat, M.number(S.sheet(M.run(start, history), map)), M.number(S.sheet(M.run(start, before), map)), number) :
    {Bool.pick(Maybe<&2, Nat>, L.has(start, map), Some{N.named(start, history, map, _)}, None{}) ==
      Bool.pick(Maybe<&2, Nat>, L.has(start, map), Some{N.named(start, before, map, M.number(S.sheet(M.run(start, before), map)))}, None{}) : Maybe<&2, Nat>}
  Equal.cong(Nat, Maybe<&2, Nat>, c => Bool.pick(Maybe<&2, Nat>, L.has(start, map), Some{c}, None{}),
    N.named(start, history, map, M.number(S.sheet(M.run(start, before), map))),
    N.named(start, before, map, M.number(S.sheet(M.run(start, before), map))),
    N.right(F.True_(Nat.is_le(M.number(S.sheet(M.run(start, before), map)), S.last_of(M.run(start, history)))),
      {N.named(start, history, map, M.number(S.sheet(M.run(start, before), map))) ==
        N.named(start, before, map, M.number(S.sheet(M.run(start, before), map))) : Nat},
      lasts(number_low(S.sheet(M.run(start, before), map), S.last_of(M.run(start, before)), n => N.named(start, before, map, n), N.fits(start, before, map)))))

# A Yes finds its version exactly when the same map is open and its number is still the same.

def finds_is(w: M.World, +map: Nat, +n: Nat) ->
    {S.finds(w, map, n) == Bool.and(Nat.is_eq(map, S.open_of(w)), Nat.is_eq(n, M.number(S.sheet(w, S.open_of(w))))) : Bool}:
  match w:
    case M.World{_, _, _, _}:
      {==}

# The number of the version that the question was about.
def asked_number(+start: List<&2, Nat>, +before: List<&2, M.Step>) -> Nat:
  M.number(S.sheet(M.run(start, before), L.open(start, before)))

def finds_true(+start: List<&2, Nat>, +history: List<&2, M.Step>, +before: List<&2, M.Step>, +map: Nat,
    open: {S.open_of(M.run(start, history)) == map : Nat}, +about: {L.open(start, before) == map : Nat},
    number: W.SameNumber(S.sheet(M.run(start, history), map), S.sheet(M.run(start, before), map))) ->
    F.True_(S.finds(M.run(start, history), L.open(start, before), asked_number(start, before))):
  %Equal.sym(Bool, S.finds(M.run(start, history), L.open(start, before), asked_number(start, before)),
      Bool.and(Nat.is_eq(L.open(start, before), S.open_of(M.run(start, history))),
        Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), S.open_of(M.run(start, history)))))),
      finds_is(M.run(start, history), L.open(start, before), asked_number(start, before))) : F.True_(_)
  %Equal.sym(Nat, S.open_of(M.run(start, history)), map, open) :
    F.True_(Bool.and(Nat.is_eq(L.open(start, before), _), Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), _)))))
  %Equal.sym(Nat, L.open(start, before), map, about) :
    F.True_(Bool.and(Nat.is_eq(_, map), Nat.is_eq(M.number(S.sheet(M.run(start, before), _)), M.number(S.sheet(M.run(start, history), map)))))
  %Equal.sym(Nat, M.number(S.sheet(M.run(start, history), map)), M.number(S.sheet(M.run(start, before), map)), number) :
    F.True_(Bool.and(Nat.is_eq(map, map), Nat.is_eq(M.number(S.sheet(M.run(start, before), map)), _)))
  F.both(Nat.is_eq(map, map), Nat.is_eq(M.number(S.sheet(M.run(start, before), map)), M.number(S.sheet(M.run(start, before), map))),
    F.eq_refl(map), F.eq_refl(M.number(S.sheet(M.run(start, before), map))))

# The other way round.
def found(+start: List<&2, Nat>, +history: List<&2, M.Step>, +before: List<&2, M.Step>, -map: Nat,
    open: {S.open_of(M.run(start, history)) == map : Nat},
    yes: F.True_(S.finds(M.run(start, history), L.open(start, before), asked_number(start, before)))) ->
    F.True_(Bool.and(Nat.is_eq(L.open(start, before), map), Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), map))))):
  %open : F.True_(Bool.and(Nat.is_eq(L.open(start, before), _), Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), _)))))
  %finds_is(M.run(start, history), L.open(start, before), asked_number(start, before)) : F.True_(_)
  yes

def found_number(+start: List<&2, Nat>, +history: List<&2, M.Step>, +before: List<&2, M.Step>, +map: Nat,
    about: {L.open(start, before) == map : Nat},
    same: {asked_number(start, before) == M.number(S.sheet(M.run(start, history), map)) : Nat}) ->
    W.SameNumber(S.sheet(M.run(start, history), map), S.sheet(M.run(start, before), map)):
  Equal.sym(Nat, M.number(S.sheet(M.run(start, before), map)), M.number(S.sheet(M.run(start, history), map)),
    %about : {M.number(S.sheet(M.run(start, before), _)) == M.number(S.sheet(M.run(start, history), map)) : Nat}
    same)

# What the law says of a Yes, once the model has looked whether the version is still there.

# L.Becomes, as a claim that may be used more than once.
def Turns(-start: List<&2, Nat>, -history: List<&2, M.Step>, -step: M.Step, -map: Nat, -new: Maybe<&2, L.Row>) -> Data:
  {L.row(start, step <> history, map) == new : Maybe<&2, L.Row>}

def Lasting(-asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, -history: List<&2, M.Step>, -map: Nat) -> Type:
  @n: Nat -> N.Lasts(asked, start, history, map, n)

def yes_found(+start: List<&2, Nat>, +history: List<&2, M.Step>, result: Maybe<&2, Nat>, +before: List<&2, M.Step>, +map: Nat,
    +row: Turns(start, history, M.Yes{}, map, L.edited(result, L.row(start, history, map))),
    lasts: Lasting(Some{L.Asked{result, before}}, start, history, map),
    +found: F.True_(Bool.and(Nat.is_eq(L.open(start, before), map), Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), map)))))) ->
    L.Answers(Some{L.Asked{result, before}}, start, history, map):
  +about = {F.eq_true(L.open(start, before), map, F.first(Nat.is_eq(L.open(start, before), map),
      Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), map))), found)) : {L.open(start, before) == map : Nat}}
  number = {found_number(start, history, before, map, about, F.eq_true(asked_number(start, before), M.number(S.sheet(M.run(start, history), map)),
      F.second(Nat.is_eq(L.open(start, before), map), Nat.is_eq(asked_number(start, before), M.number(S.sheet(M.run(start, history), map))), found))) :
    W.SameNumber(S.sheet(M.run(start, history), map), S.sheet(M.run(start, before), map))}
  (Inr{(about, (same_now(start, history, before, map, lasts(M.number(S.sheet(M.run(start, before), map))), number), row))},
    _ => _ => row)

def yes_if(ok: Bool, +start: List<&2, Nat>, +history: List<&2, M.Step>, +result: Maybe<&2, Nat>, +before: List<&2, M.Step>, +map: Nat,
    open: {S.open_of(M.run(start, history)) == map : Nat},
    +is_ok: {S.finds(M.run(start, history), L.open(start, before), asked_number(start, before)) == ok : Bool},
    +row: Turns(start, history, M.Yes{}, map, W.does(Bool.pick(S.Effect, ok, S.Made{result}, S.Stays{}), L.row(start, history, map))),
    lasts: Lasting(Some{L.Asked{result, before}}, start, history, map),
    quiet: Quiet(Some{L.Asked{result, before}}, start, history, map)) -> L.Answers(Some{L.Asked{result, before}}, start, history, map):
  match ok:
    case True{}:
      yes_found(start, history, result, before, map, row, lasts, found(start, history, before, map, open, is_ok))
    case False{}:
      (Inl{row}, about => untouched => Empty.absurd(L.Becomes(start, history, M.Yes{}, map, L.edited(result, L.row(start, history, map))),
        F.clash(S.finds(M.run(start, history), L.open(start, before), asked_number(start, before)), is_ok,
          finds_true(start, history, before, map, open, about, quiet(untouched)))))

def no_answer(-w: M.World, waiting: M.Waiting, -after: Maybe<&2, L.Row>, -row: Maybe<&2, L.Row>, none: F.False_(H.is_question(waiting)),
    h: {after == W.does(S.answered(w, waiting), row) : Maybe<&2, L.Row>}) -> {after == row : Maybe<&2, L.Row>}:
  match waiting:
    case M.Nothing{}:
      h
    case M.Drag{}:
      h
    case M.Question{_, _, _}:
      Empty.absurd({after == row : Maybe<&2, L.Row>}, F.clash(True{}, none, {==}))

def answers(asked: Maybe<&2, L.Asked>, +start: List<&2, Nat>, +history: List<&2, M.Step>, +map: Nat,
    open: {S.open_of(M.run(start, history)) == map : Nat},
    waits: H.Asks(S.waiting_of(M.run(start, history)), asked, start),
    row: L.Becomes(start, history, M.Yes{}, map,
      W.does(S.answered(M.run(start, history), S.waiting_of(M.run(start, history))), L.row(start, history, map))),
    lasts: Lasting(asked, start, history, map), quiet: Quiet(asked, start, history, map)) -> L.Answers(asked, start, history, map):
  match asked:
    case None{}:
      no_answer(M.run(start, history), S.waiting_of(M.run(start, history)), L.row(start, M.Yes{} <> history, map), L.row(start, history, map), waits, row)
    case Some{L.Asked{+result, +before}}:
      yes_if(S.finds(M.run(start, history), L.open(start, before), asked_number(start, before)), start, history, result, before, map, open, {==},
        %waits : L.Becomes(start, history, M.Yes{}, map, W.does(S.answered(M.run(start, history), _), L.row(start, history, map)))
        row,
        lasts, quiet)
