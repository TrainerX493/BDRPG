import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./steps.bend as S

# What one step does to each map: nothing to a map that isn't open, and to the open one what the
# law says of its row. A step that leaves the row leaves the version too.

def now_here(map: Maybe<&2, M.Sheet>, new: Maybe<&2, M.Sheet>) -> Maybe<&2, M.Sheet>:
  match new:
    case None{}:
      map
    case Some{new}:
      F.replaced(map, new)

def put_if_here(maps: List<&2, M.Sheet>, open: Nat, new: Maybe<&2, M.Sheet>) ->
    {M.at(M.Sheet, S.put_if(maps, open, new), open) == now_here(M.at(M.Sheet, maps, open), new) : Maybe<&2, M.Sheet>}:
  match new:
    case None{}:
      {==}
    case Some{new}:
      F.put_here(maps, open, new)

def put_if_elsewhere(maps: List<&2, M.Sheet>, open: Nat, map: Nat, new: Maybe<&2, M.Sheet>, other: F.False_(Nat.is_eq(map, open))) ->
    {M.at(M.Sheet, S.put_if(maps, open, new), map) == M.at(M.Sheet, maps, map) : Maybe<&2, M.Sheet>}:
  match new:
    case None{}:
      {==}
    case Some{new}:
      F.put_elsewhere(maps, open, map, new, other)

def put_if_there(maps: List<&2, M.Sheet>, open: Nat, map: Nat, new: Maybe<&2, M.Sheet>) ->
    {M.is_some(M.Sheet, M.at(M.Sheet, S.put_if(maps, open, new), map)) == M.is_some(M.Sheet, M.at(M.Sheet, maps, map)) : Bool}:
  match new:
    case None{}:
      {==}
    case Some{new}:
      F.put_there(maps, open, map, new)

# The new state that a step gives the open map, if any.
def new(+w: M.World, step: M.Step) -> Maybe<&2, M.Sheet>:
  S.made(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step))

def step_here(+w: M.World, +step: M.Step) ->
    {S.sheet(M.step(w, step), S.open_of(w)) == now_here(S.sheet(w, S.open_of(w)), new(w, step)) : Maybe<&2, M.Sheet>}:
  %Equal.sym(List<&2, M.Sheet>, L.maps(M.step(w, step)), S.put_if(L.maps(w), S.open_of(w), new(w, step)), S.step_maps(w, step)) :
    {M.at(M.Sheet, _, S.open_of(w)) == now_here(S.sheet(w, S.open_of(w)), new(w, step)) : Maybe<&2, M.Sheet>}
  put_if_here(L.maps(w), S.open_of(w), new(w, step))

def step_elsewhere(+w: M.World, +step: M.Step, +map: Nat, other: F.False_(Nat.is_eq(map, S.open_of(w)))) ->
    {S.sheet(M.step(w, step), map) == S.sheet(w, map) : Maybe<&2, M.Sheet>}:
  %Equal.sym(List<&2, M.Sheet>, L.maps(M.step(w, step)), S.put_if(L.maps(w), S.open_of(w), new(w, step)), S.step_maps(w, step)) :
    {M.at(M.Sheet, _, map) == S.sheet(w, map) : Maybe<&2, M.Sheet>}
  put_if_elsewhere(L.maps(w), S.open_of(w), map, new(w, step), other)

# No step adds a map or takes one away.
def step_there(+w: M.World, +step: M.Step, +map: Nat) ->
    {M.is_some(M.Sheet, S.sheet(M.step(w, step), map)) == M.is_some(M.Sheet, S.sheet(w, map)) : Bool}:
  %Equal.sym(List<&2, M.Sheet>, L.maps(M.step(w, step)), S.put_if(L.maps(w), S.open_of(w), new(w, step)), S.step_maps(w, step)) :
    {M.is_some(M.Sheet, M.at(M.Sheet, _, map)) == M.is_some(M.Sheet, S.sheet(w, map)) : Bool}
  put_if_there(L.maps(w), S.open_of(w), map, new(w, step))

# What the law says of a row, for each effect.
def does(effect: S.Effect, row: Maybe<&2, L.Row>) -> Maybe<&2, L.Row>:
  match effect:
    case S.Stays{}:
      row
    case S.Made{result}:
      L.edited(result, row)
    case S.Turned{False{}}:
      L.undone(row)
    case S.Turned{True{}}:
      L.redone(row)

def commit_row(same: Bool, +n: Nat, +old: Nat, +past: List<&2, M.Version>, -future: List<&2, M.Version>, -number: Nat, +new: Nat) ->
    {L.row.of(now_here(Some{M.Sheet{M.Version{n, old}, past, future}}, M.commit.if(same, M.Version{n, old}, past, M.Version{number, new}))) ==
      Some{L.edited.if(same, new, old, L.contents(past), L.contents(future))} : Maybe<&2, L.Row>}:
  match same:
    case True{}:
      {==}
    case False{}:
      Equal.cong(List<&2, Nat>, Maybe<&2, L.Row>, undos => Some{L.Row{new, undos, Nil{}}},
        L.contents(M.first(M.Version, M.Version{n, old} <> past, M.limit())), L.up_to(old <> L.contents(past), 50n),
        F.contents_first(M.Version{n, old} <> past, 50n))

def effect_row(map: Maybe<&2, M.Sheet>, -last: Nat, effect: S.Effect) ->
    {L.row.of(now_here(map, S.made(map, last, effect))) == does(effect, L.row.of(map)) : Maybe<&2, L.Row>}:
  match map effect:
    case _ S.Stays{}:
      {==}
    case None{} S.Made{None{}}:
      {==}
    case None{} S.Made{Some{_}}:
      {==}
    case None{} S.Turned{False{}}:
      {==}
    case None{} S.Turned{True{}}:
      {==}
    case Some{M.Sheet{M.Version{_, _}, _, _}} S.Made{None{}}:
      {==}
    case Some{M.Sheet{M.Version{+n, +old}, +past, +future}} S.Made{Some{+new}}:
      commit_row(Nat.is_eq(new, old), n, old, past, future, 1n+last, new)
    case Some{M.Sheet{M.Version{_, _}, Nil{}, _}} S.Turned{False{}}:
      {==}
    case Some{M.Sheet{M.Version{_, _}, Con{M.Version{_, _}, _}, _}} S.Turned{False{}}:
      {==}
    case Some{M.Sheet{M.Version{_, _}, _, Nil{}}} S.Turned{True{}}:
      {==}
    case Some{M.Sheet{M.Version{_, _}, _, Con{M.Version{_, _}, _}}} S.Turned{True{}}:
      {==}

# The row of the open map after any step.
def step_row(+w: M.World, +step: M.Step) ->
    {L.row.of(S.sheet(M.step(w, step), S.open_of(w))) == does(S.effect(w, step), L.row.of(S.sheet(w, S.open_of(w)))) : Maybe<&2, L.Row>}:
  %Equal.sym(Maybe<&2, M.Sheet>, S.sheet(M.step(w, step), S.open_of(w)), now_here(S.sheet(w, S.open_of(w)), new(w, step)), step_here(w, step)) :
    {L.row.of(_) == does(S.effect(w, step), L.row.of(S.sheet(w, S.open_of(w)))) : Maybe<&2, L.Row>}
  effect_row(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step))

# A step that leaves the row of a map leaves its version. A change has another content, and an Undo
# or a Redo has one step less on one side.

def now_of(row: Maybe<&2, L.Row>) -> Nat:
  match row:
    case None{}:
      0n
    case Some{L.Row{now, _, _}}:
      now

def undos_of(row: Maybe<&2, L.Row>) -> List<&2, Nat>:
  match row:
    case None{}:
      Nil{}
    case Some{L.Row{_, undos, _}}:
      undos

def redos_of(row: Maybe<&2, L.Row>) -> List<&2, Nat>:
  match row:
    case None{}:
      Nil{}
    case Some{L.Row{_, _, redos}}:
      redos

def SameRow(-a: Maybe<&2, M.Sheet>, -b: Maybe<&2, M.Sheet>) -> Data:
  {L.row.of(a) == L.row.of(b) : Maybe<&2, L.Row>}

def SameNumber(-a: Maybe<&2, M.Sheet>, -b: Maybe<&2, M.Sheet>) -> Data:
  {M.number(a) == M.number(b) : Nat}

def commit_still(same: Bool, -n: Nat, -old: Nat, -past: List<&2, M.Version>, -future: List<&2, M.Version>, -number: Nat, +new: Nat,
    is_same: {Nat.is_eq(new, old) == same : Bool},
    row: SameRow(now_here(Some{M.Sheet{M.Version{n, old}, past, future}}, M.commit.if(same, M.Version{n, old}, past, M.Version{number, new})),
      Some{M.Sheet{M.Version{n, old}, past, future}})) ->
    SameNumber(now_here(Some{M.Sheet{M.Version{n, old}, past, future}}, M.commit.if(same, M.Version{n, old}, past, M.Version{number, new})),
      Some{M.Sheet{M.Version{n, old}, past, future}}):
  match same:
    case True{}:
      {==}
    case False{}:
      Empty.absurd({number == n : Nat}, F.clash(Nat.is_eq(new, old), is_same,
        %Equal.cong(Maybe<&2, L.Row>, Nat, r => now_of(r),
            Some{L.Row{new, L.contents(M.first(M.Version, M.Version{n, old} <> past, M.limit())), Nil{}}},
            Some{L.Row{old, L.contents(past), L.contents(future)}}, row) : F.True_(Nat.is_eq(new, _))
        F.eq_refl(new)))

def effect_still(map: Maybe<&2, M.Sheet>, -last: Nat, effect: S.Effect,
    row: SameRow(now_here(map, S.made(map, last, effect)), map)) -> SameNumber(now_here(map, S.made(map, last, effect)), map):
  match map effect:
    case _ S.Stays{}:
      {==}
    case None{} S.Made{None{}}:
      {==}
    case None{} S.Made{Some{_}}:
      {==}
    case None{} S.Turned{False{}}:
      {==}
    case None{} S.Turned{True{}}:
      {==}
    case Some{M.Sheet{M.Version{_, _}, _, _}} S.Made{None{}}:
      {==}
    case Some{M.Sheet{M.Version{+n, +old}, +past, +future}} S.Made{Some{+new}}:
      commit_still(Nat.is_eq(new, old), n, old, past, future, 1n+last, new, {==}, row)
    case Some{M.Sheet{M.Version{_, _}, Nil{}, _}} S.Turned{False{}}:
      {==}
    case Some{M.Sheet{M.Version{n, now}, Con{M.Version{m, older}, +past}, future}} S.Turned{False{}}:
      Empty.absurd({m == n : Nat}, F.longer(L.contents(past), older,
        Equal.cong(Maybe<&2, L.Row>, List<&2, Nat>, r => undos_of(r),
          Some{L.Row{older, L.contents(past), now <> L.contents(future)}},
          Some{L.Row{now, older <> L.contents(past), L.contents(future)}}, row)))
    case Some{M.Sheet{M.Version{_, _}, _, Nil{}}} S.Turned{True{}}:
      {==}
    case Some{M.Sheet{M.Version{n, now}, past, Con{M.Version{m, newer}, +future}}} S.Turned{True{}}:
      Empty.absurd({m == n : Nat}, F.longer(L.contents(future), newer,
        Equal.cong(Maybe<&2, L.Row>, List<&2, Nat>, r => redos_of(r),
          Some{L.Row{newer, now <> L.contents(past), L.contents(future)}},
          Some{L.Row{now, L.contents(past), newer <> L.contents(future)}}, row)))

def step_still_here(+w: M.World, +step: M.Step, row: SameRow(S.sheet(M.step(w, step), S.open_of(w)), S.sheet(w, S.open_of(w)))) ->
    SameNumber(S.sheet(M.step(w, step), S.open_of(w)), S.sheet(w, S.open_of(w))):
  %Equal.sym(Maybe<&2, M.Sheet>, S.sheet(M.step(w, step), S.open_of(w)), now_here(S.sheet(w, S.open_of(w)), new(w, step)), step_here(w, step)) :
    SameNumber(_, S.sheet(w, S.open_of(w)))
  effect_still(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step),
    %step_here(w, step) : SameRow(_, S.sheet(w, S.open_of(w)))
    row)

def step_still_at(+w: M.World, +step: M.Step, -map: Nat, open: {S.open_of(w) == map : Nat}) ->
    (SameRow(S.sheet(M.step(w, step), map), S.sheet(w, map)) -> SameNumber(S.sheet(M.step(w, step), map), S.sheet(w, map))):
  %open : SameRow(S.sheet(M.step(w, step), _), S.sheet(w, _)) -> SameNumber(S.sheet(M.step(w, step), _), S.sheet(w, _))
  row => step_still_here(w, step, row)

def step_still_if(here: Bool, +w: M.World, +step: M.Step, +map: Nat, is_here: {Nat.is_eq(map, S.open_of(w)) == here : Bool},
    row: SameRow(S.sheet(M.step(w, step), map), S.sheet(w, map))) -> SameNumber(S.sheet(M.step(w, step), map), S.sheet(w, map)):
  match here:
    case False{}:
      Equal.cong(Maybe<&2, M.Sheet>, Nat, s => M.number(s), S.sheet(M.step(w, step), map), S.sheet(w, map),
        step_elsewhere(w, step, map, is_here))
    case True{}:
      step_still_at(w, step, map, Equal.sym(Nat, map, S.open_of(w), F.eq_true(map, S.open_of(w), is_here)))(row)

def step_still(+w: M.World, +step: M.Step, +map: Nat, row: SameRow(S.sheet(M.step(w, step), map), S.sheet(w, map))) ->
    SameNumber(S.sheet(M.step(w, step), map), S.sheet(w, map)):
  step_still_if(Nat.is_eq(map, S.open_of(w)), w, step, map, {==}, row)
