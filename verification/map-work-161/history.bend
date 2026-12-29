import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./steps.bend as S
import ./rows.bend as W

# What stays true along every history: the model has the same map open, the same drag and the same
# question as the law, which only looks at what the user did.

# The maps that the project has never change.
def there(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat) ->
    {M.is_some(M.Sheet, S.sheet(M.run(start, history), map)) == L.has(start, map) : Bool}:
  match history:
    case Nil{}:
      F.opens_there(start, map)
    case Con{+step, +before}:
      Equal.trans(Bool, M.is_some(M.Sheet, S.sheet(M.run(start, step <> before), map)),
        M.is_some(M.Sheet, S.sheet(M.run(start, before), map)), L.has(start, map),
        W.step_there(M.run(start, before), step, map), there(start, before, map))

# The open map.

def open_after(step: M.Step, +w: M.World) -> Nat:
  match step:
    case M.Open{+map}:
      Bool.pick(Nat, M.is_some(M.Sheet, S.sheet(w, map)), map, S.open_of(w))
    case _:
      S.open_of(w)

def go_open(same: Bool, there: Bool, -maps: List<&2, M.Sheet>, -open: Nat, -last: Nat, -waiting: M.Waiting, -map: Nat,
    is_same: {same == True{} : Bool} -> {map == open : Nat}) ->
    {S.open_of(M.go.if(same, there, maps, open, last, waiting, map)) == Bool.pick(Nat, there, map, open) : Nat}:
  match same there:
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} True{}:
      Equal.sym(Nat, map, open, is_same({==}))
    case True{} False{}:
      {==}

def yes_open(ok: Bool, +maps: List<&2, M.Sheet>, +open: Nat, +last: Nat, +result: Maybe<&2, Nat>) ->
    {S.open_of(M.yes.if(ok, maps, open, last, result)) == open : Nat}:
  match ok:
    case True{}:
      S.keep_open(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case False{}:
      {==}

def step_open(w: M.World, step: M.Step) -> {S.open_of(M.step(w, step)) == open_after(step, w) : Nat}:
  match w step:
    case M.World{+maps, +open, +last, +waiting} M.Open{+map}:
      go_open(Nat.is_eq(map, open), M.is_some(M.Sheet, M.at(M.Sheet, maps, map)), maps, open, last, waiting, map,
        h => F.eq_true(map, open, h))
    case M.World{+maps, +open, +last, +waiting} M.Edit{+result}:
      S.keep_open(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.no_drag(waiting))
    case M.World{_, _, _, _} M.Grab{}:
      {==}
    case M.World{+maps, +open, +last, M.Drag{}} M.Release{+result}:
      S.keep_open(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case M.World{_, _, _, M.Nothing{}} M.Release{_}:
      {==}
    case M.World{_, _, _, M.Question{_, _, _}} M.Release{_}:
      {==}
    case M.World{_, _, _, _} M.Ask{_}:
      {==}
    case M.World{_, _, _, M.Nothing{}} M.Yes{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Yes{}:
      {==}
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Yes{}:
      yes_open(Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, M.number(M.at(M.Sheet, maps, open)))), maps, open, last, result)
    case M.World{_, _, _, _} M.Cancel{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Undo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Undo{}:
      S.keep_open(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Undo{}:
      S.keep_open(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Question{map, n, result})
    case M.World{_, _, _, M.Drag{}} M.Redo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Redo{}:
      S.keep_open(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Redo{}:
      S.keep_open(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Question{map, n, result})

def SameOpen(-start: List<&2, Nat>, -history: List<&2, M.Step>) -> Data:
  {S.open_of(M.run(start, history)) == L.open(start, history) : Nat}

# A step that opens nothing leaves the open map.
def stays_open(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>,
    keeps: {open_after(step, M.run(start, before)) == S.open_of(M.run(start, before)) : Nat},
    earlier: SameOpen(start, before)) -> {S.open_of(M.run(start, step <> before)) == L.open(start, before) : Nat}:
  Equal.trans(Nat, S.open_of(M.run(start, step <> before)), open_after(step, M.run(start, before)), L.open(start, before),
    step_open(M.run(start, before), step),
    Equal.trans(Nat, open_after(step, M.run(start, before)), S.open_of(M.run(start, before)), L.open(start, before), keeps, earlier))

def opens(+start: List<&2, Nat>, history: List<&2, M.Step>) -> SameOpen(start, history):
  match history:
    case Nil{}:
      {==}
    case Con{M.Open{+map}, +before}:
      %there(start, before, map) :
        {S.open_of(M.run(start, M.Open{map} <> before)) == Bool.pick(Nat, _, map, L.open(start, before)) : Nat}
      %opens(start, before) :
        {S.open_of(M.run(start, M.Open{map} <> before)) ==
          Bool.pick(Nat, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)), map, _) : Nat}
      step_open(M.run(start, before), M.Open{map})
    case Con{M.Edit{+result}, +before}:
      stays_open(start, M.Edit{result}, before, {==}, opens(start, before))
    case Con{M.Grab{}, +before}:
      stays_open(start, M.Grab{}, before, {==}, opens(start, before))
    case Con{M.Release{+result}, +before}:
      stays_open(start, M.Release{result}, before, {==}, opens(start, before))
    case Con{M.Ask{+result}, +before}:
      stays_open(start, M.Ask{result}, before, {==}, opens(start, before))
    case Con{M.Yes{}, +before}:
      stays_open(start, M.Yes{}, before, {==}, opens(start, before))
    case Con{M.Cancel{}, +before}:
      stays_open(start, M.Cancel{}, before, {==}, opens(start, before))
    case Con{M.Undo{}, +before}:
      stays_open(start, M.Undo{}, before, {==}, opens(start, before))
    case Con{M.Redo{}, +before}:
      stays_open(start, M.Redo{}, before, {==}, opens(start, before))

# The drag and the question.

def settled(waiting: M.Waiting) -> M.Waiting:
  match waiting:
    case M.Question{_, _, _}:
      M.Nothing{}
    case waiting:
      waiting

def waiting_after(step: M.Step, +w: M.World) -> M.Waiting:
  match step:
    case M.Open{+map}:
      Bool.pick(M.Waiting, Bool.and(Bool.not(Nat.is_eq(map, S.open_of(w))), M.is_some(M.Sheet, S.sheet(w, map))),
        M.no_drag(S.waiting_of(w)), S.waiting_of(w))
    case M.Grab{}:
      M.Drag{}
    case M.Ask{result}:
      M.Question{S.open_of(w), M.number(S.sheet(w, S.open_of(w))), result}
    case M.Yes{}:
      settled(S.waiting_of(w))
    case M.Cancel{}:
      M.Nothing{}
    case _:
      M.no_drag(S.waiting_of(w))

def go_waiting(same: Bool, there: Bool, -maps: List<&2, M.Sheet>, -open: Nat, -last: Nat, -waiting: M.Waiting, -map: Nat) ->
    {S.waiting_of(M.go.if(same, there, maps, open, last, waiting, map)) ==
      Bool.pick(M.Waiting, Bool.and(Bool.not(same), there), M.no_drag(waiting), waiting) : M.Waiting}:
  match same there:
    case False{} True{}:
      {==}
    case False{} False{}:
      {==}
    case True{} True{}:
      {==}
    case True{} False{}:
      {==}

def yes_waiting(ok: Bool, +maps: List<&2, M.Sheet>, +open: Nat, +last: Nat, +result: Maybe<&2, Nat>) ->
    {S.waiting_of(M.yes.if(ok, maps, open, last, result)) == M.Nothing{} : M.Waiting}:
  match ok:
    case True{}:
      S.keep_waiting(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case False{}:
      {==}

def step_waiting(w: M.World, step: M.Step) -> {S.waiting_of(M.step(w, step)) == waiting_after(step, w) : M.Waiting}:
  match w step:
    case M.World{+maps, +open, +last, +waiting} M.Open{+map}:
      go_waiting(Nat.is_eq(map, open), M.is_some(M.Sheet, M.at(M.Sheet, maps, map)), maps, open, last, waiting, map)
    case M.World{+maps, +open, +last, +waiting} M.Edit{+result}:
      S.keep_waiting(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.no_drag(waiting))
    case M.World{_, _, _, _} M.Grab{}:
      {==}
    case M.World{+maps, +open, +last, M.Drag{}} M.Release{+result}:
      S.keep_waiting(maps, open, M.change(M.at(M.Sheet, maps, open), result, 1n+last),
        M.used(M.change(M.at(M.Sheet, maps, open), result, 1n+last), last), M.Nothing{})
    case M.World{_, _, _, M.Nothing{}} M.Release{_}:
      {==}
    case M.World{_, _, _, M.Question{_, _, _}} M.Release{_}:
      {==}
    case M.World{_, _, _, _} M.Ask{_}:
      {==}
    case M.World{_, _, _, M.Nothing{}} M.Yes{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Yes{}:
      {==}
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Yes{}:
      yes_waiting(Bool.and(Nat.is_eq(map, open), Nat.is_eq(n, M.number(M.at(M.Sheet, maps, open)))), maps, open, last, result)
    case M.World{_, _, _, _} M.Cancel{}:
      {==}
    case M.World{_, _, _, M.Drag{}} M.Undo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Undo{}:
      S.keep_waiting(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Undo{}:
      S.keep_waiting(maps, open, M.turn(M.at(M.Sheet, maps, open), False{}), last, M.Question{map, n, result})
    case M.World{_, _, _, M.Drag{}} M.Redo{}:
      {==}
    case M.World{+maps, +open, +last, M.Nothing{}} M.Redo{}:
      S.keep_waiting(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Nothing{})
    case M.World{+maps, +open, +last, M.Question{+map, +n, +result}} M.Redo{}:
      S.keep_waiting(maps, open, M.turn(M.at(M.Sheet, maps, open), True{}), last, M.Question{map, n, result})

def no_drag_left(waiting: M.Waiting) -> F.False_(S.is_drag(M.no_drag(waiting))):
  match waiting:
    case M.Nothing{}:
      {==}
    case M.Drag{}:
      {==}
    case M.Question{_, _, _}:
      {==}

def settled_drag(waiting: M.Waiting) -> {S.is_drag(settled(waiting)) == S.is_drag(waiting) : Bool}:
  match waiting:
    case M.Nothing{}:
      {==}
    case M.Drag{}:
      {==}
    case M.Question{_, _, _}:
      {==}

def open_drag(same: Bool, there: Bool, waiting: M.Waiting, -map: Nat, +open: Nat, is_same: {Nat.is_eq(map, open) == same : Bool}) ->
    {S.is_drag(Bool.pick(M.Waiting, Bool.and(Bool.not(same), there), M.no_drag(waiting), waiting)) ==
      Bool.and(Nat.is_eq(Bool.pick(Nat, there, map, open), open), S.is_drag(waiting)) : Bool}:
  match same there:
    case False{} True{}:
      %Equal.sym(Bool, Nat.is_eq(map, open), False{}, is_same) :
        {S.is_drag(M.no_drag(waiting)) == Bool.and(_, S.is_drag(waiting)) : Bool}
      no_drag_left(waiting)
    case False{} False{}:
      %Equal.sym(Bool, Nat.is_eq(open, open), True{}, F.eq_refl(open)) :
        {S.is_drag(waiting) == Bool.and(_, S.is_drag(waiting)) : Bool}
      {==}
    case True{} True{}:
      %Equal.sym(Bool, Nat.is_eq(map, open), True{}, is_same) :
        {S.is_drag(waiting) == Bool.and(_, S.is_drag(waiting)) : Bool}
      {==}
    case True{} False{}:
      %Equal.sym(Bool, Nat.is_eq(open, open), True{}, F.eq_refl(open)) :
        {S.is_drag(waiting) == Bool.and(_, S.is_drag(waiting)) : Bool}
      {==}

def SameDrag(-start: List<&2, Nat>, -history: List<&2, M.Step>) -> Data:
  {S.is_drag(S.waiting_of(M.run(start, history))) == L.dragging(start, history) : Bool}

# A step after which the wait of the model is `next`.
def drag_is(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, -drag: Bool,
    after: {S.is_drag(waiting_after(step, M.run(start, before))) == drag : Bool}) ->
    {S.is_drag(S.waiting_of(M.run(start, step <> before))) == drag : Bool}:
  %Equal.sym(M.Waiting, S.waiting_of(M.run(start, step <> before)), waiting_after(step, M.run(start, before)),
      step_waiting(M.run(start, before), step)) :
    {S.is_drag(_) == drag : Bool}
  after

def drags(+start: List<&2, Nat>, history: List<&2, M.Step>) -> SameDrag(start, history):
  match history:
    case Nil{}:
      {==}
    case Con{M.Open{+map}, +before}:
      %drags(start, before) :
        {S.is_drag(S.waiting_of(M.run(start, M.Open{map} <> before))) ==
          Bool.and(Nat.is_eq(Bool.pick(Nat, L.has(start, map), map, L.open(start, before)), L.open(start, before)), _) : Bool}
      %there(start, before, map) :
        {S.is_drag(S.waiting_of(M.run(start, M.Open{map} <> before))) ==
          Bool.and(Nat.is_eq(Bool.pick(Nat, _, map, L.open(start, before)), L.open(start, before)),
            S.is_drag(S.waiting_of(M.run(start, before)))) : Bool}
      %opens(start, before) :
        {S.is_drag(S.waiting_of(M.run(start, M.Open{map} <> before))) ==
          Bool.and(Nat.is_eq(Bool.pick(Nat, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)), map, _), _),
            S.is_drag(S.waiting_of(M.run(start, before)))) : Bool}
      drag_is(start, M.Open{map}, before,
        Bool.and(Nat.is_eq(Bool.pick(Nat, M.is_some(M.Sheet, S.sheet(M.run(start, before), map)), map, S.open_of(M.run(start, before))),
          S.open_of(M.run(start, before))), S.is_drag(S.waiting_of(M.run(start, before)))),
        open_drag(Nat.is_eq(map, S.open_of(M.run(start, before))), M.is_some(M.Sheet, S.sheet(M.run(start, before), map)),
          S.waiting_of(M.run(start, before)), map, S.open_of(M.run(start, before)), {==}))
    case Con{M.Grab{}, +before}:
      drag_is(start, M.Grab{}, before, True{}, {==})
    case Con{M.Yes{}, +before}:
      Equal.trans(Bool, S.is_drag(S.waiting_of(M.run(start, M.Yes{} <> before))), S.is_drag(S.waiting_of(M.run(start, before))),
        L.dragging(start, before),
        drag_is(start, M.Yes{}, before, S.is_drag(S.waiting_of(M.run(start, before))), settled_drag(S.waiting_of(M.run(start, before)))),
        drags(start, before))
    case Con{M.Edit{+result}, +before}:
      drag_is(start, M.Edit{result}, before, False{}, no_drag_left(S.waiting_of(M.run(start, before))))
    case Con{M.Release{+result}, +before}:
      drag_is(start, M.Release{result}, before, False{}, no_drag_left(S.waiting_of(M.run(start, before))))
    case Con{M.Ask{+result}, +before}:
      drag_is(start, M.Ask{result}, before, False{}, {==})
    case Con{M.Cancel{}, +before}:
      drag_is(start, M.Cancel{}, before, False{}, {==})
    case Con{M.Undo{}, +before}:
      drag_is(start, M.Undo{}, before, False{}, no_drag_left(S.waiting_of(M.run(start, before))))
    case Con{M.Redo{}, +before}:
      drag_is(start, M.Redo{}, before, False{}, no_drag_left(S.waiting_of(M.run(start, before))))

# The question that the model remembers: the one that came up last, with the map that was open then
# and the number of its version.

def is_question(waiting: M.Waiting) -> Bool:
  match waiting:
    case M.Question{_, _, _}:
      True{}
    case _:
      False{}

def Asks(-waiting: M.Waiting, asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>) -> Data:
  match asked:
    case None{}:
      F.False_(is_question(waiting))
    case Some{L.Asked{result, +before}}:
      {waiting == M.Question{L.open(start, before), M.number(S.sheet(M.run(start, before), L.open(start, before))), result} : M.Waiting}

# Without a drag the same question waits.
def no_drag_asks(waiting: M.Waiting, asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, h: Asks(waiting, asked, start)) ->
    Asks(M.no_drag(waiting), asked, start):
  match waiting asked:
    case M.Nothing{} None{}:
      {==}
    case M.Drag{} None{}:
      {==}
    case M.Question{_, _, _} None{}:
      h
    case waiting Some{L.Asked{+result, +before}}:
      Equal.cong(M.Waiting, M.Waiting, w => M.no_drag(w), waiting,
        M.Question{L.open(start, before), M.number(S.sheet(M.run(start, before), L.open(start, before))), result}, h)

def open_asks(ends: Bool, waiting: M.Waiting, asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, h: Asks(waiting, asked, start)) ->
    Asks(Bool.pick(M.Waiting, ends, M.no_drag(waiting), waiting), asked, start):
  match ends:
    case True{}:
      no_drag_asks(waiting, asked, start, h)
    case False{}:
      h

def settled_asks(waiting: M.Waiting) -> F.False_(is_question(settled(waiting))):
  match waiting:
    case M.Nothing{}:
      {==}
    case M.Drag{}:
      {==}
    case M.Question{_, _, _}:
      {==}

def asks_is(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, -asked: Maybe<&2, L.Asked>,
    after: Asks(waiting_after(step, M.run(start, before)), asked, start)) ->
    Asks(S.waiting_of(M.run(start, step <> before)), asked, start):
  %Equal.sym(M.Waiting, S.waiting_of(M.run(start, step <> before)), waiting_after(step, M.run(start, before)),
      step_waiting(M.run(start, before), step)) :
    Asks(_, asked, start)
  after

def asks(+start: List<&2, Nat>, history: List<&2, M.Step>) ->
    Asks(S.waiting_of(M.run(start, history)), L.question(history), start):
  match history:
    case Nil{}:
      {==}
    case Con{M.Open{+map}, +before}:
      asks_is(start, M.Open{map}, before, L.question(before),
        open_asks(Bool.and(Bool.not(Nat.is_eq(map, S.open_of(M.run(start, before)))), M.is_some(M.Sheet, S.sheet(M.run(start, before), map))),
          S.waiting_of(M.run(start, before)), L.question(before), start, asks(start, before)))
    case Con{M.Edit{+result}, +before}:
      asks_is(start, M.Edit{result}, before, L.question(before),
        no_drag_asks(S.waiting_of(M.run(start, before)), L.question(before), start, asks(start, before)))
    case Con{M.Release{+result}, +before}:
      asks_is(start, M.Release{result}, before, L.question(before),
        no_drag_asks(S.waiting_of(M.run(start, before)), L.question(before), start, asks(start, before)))
    case Con{M.Undo{}, +before}:
      asks_is(start, M.Undo{}, before, L.question(before),
        no_drag_asks(S.waiting_of(M.run(start, before)), L.question(before), start, asks(start, before)))
    case Con{M.Redo{}, +before}:
      asks_is(start, M.Redo{}, before, L.question(before),
        no_drag_asks(S.waiting_of(M.run(start, before)), L.question(before), start, asks(start, before)))
    case Con{M.Ask{+result}, +before}:
      asks_is(start, M.Ask{result}, before, Some{L.Asked{result, before}},
        %opens(start, before) :
          {waiting_after(M.Ask{result}, M.run(start, before)) == M.Question{_, M.number(S.sheet(M.run(start, before), _)), result} : M.Waiting}
        {==})
    case Con{M.Grab{}, +before}:
      asks_is(start, M.Grab{}, before, None{}, {==})
    case Con{M.Yes{}, +before}:
      asks_is(start, M.Yes{}, before, None{}, settled_asks(S.waiting_of(M.run(start, before))))
    case Con{M.Cancel{}, +before}:
      asks_is(start, M.Cancel{}, before, None{}, {==})
