import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# Law 4: what Undo and Redo keep in the model is what `trail` works out from the maps. And what is on
# the map after a change.

def contents(maps: List<&2, M.Version>) -> List<&2, List<&2, M.Thing>>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{map, rest}:
      M.things(map) <> contents(rest)

def view(sheet: M.Sheet) -> L.Trail:
  match sheet:
    case M.Sheet{now, past, future}:
      L.Trail{M.things(now), contents(past), contents(future)}

def Trails(-a: L.Trail, -b: L.Trail) -> Data:
  {a == b : L.Trail}

def contents_take(maps: List<&2, M.Version>, n: Nat) -> {contents(List.take(&2, M.Version, maps, n)) == L.up_to(contents(maps), n) : List<&2, List<&2, M.Thing>>}:
  match maps n:
    case Nil{} 0n:
      {==}
    case Nil{} 1n+_:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{+map, +rest} 1n+(+n):
      Equal.cong(List<&2, List<&2, M.Thing>>, List<&2, List<&2, M.Thing>>, m => M.things(map) <> m,
        contents(List.take(&2, M.Version, rest, n)), L.up_to(contents(rest), n), contents_take(rest, n))

def settled.if(nothing: Bool, +new: M.Version, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>,
    e: {M.same_all(M.things(new), M.things(now)) == nothing : Bool}) ->
    Trails(view(M.commit.if(nothing, new, now, past, future)),
      L.moved(M.same_all(M.on_map(M.commit.if(nothing, new, now, past, future)), M.things(now)), M.on_map(M.commit.if(nothing, new, now, past, future)),
        view(M.Sheet{now, past, future}))):
  match nothing:
    case True{}:
      %Equal.sym(Bool, M.same_all(M.things(now), M.things(now)), True{}, F.all_refl(M.things(now))) :
        Trails(view(M.Sheet{now, past, future}), L.moved(_, M.things(now), view(M.Sheet{now, past, future})))
      {==}
    case False{}:
      %Equal.sym(Bool, M.same_all(M.things(new), M.things(now)), False{}, e) :
        Trails(view(M.Sheet{new, List.take(&2, M.Version, now <> past, 50n), Nil{}}), L.moved(_, M.things(new), view(M.Sheet{now, past, future})))
      Equal.cong(List<&2, List<&2, M.Thing>>, L.Trail, undos => L.Trail{M.things(new), undos, Nil{}},
        contents(List.take(&2, M.Version, now <> past, 50n)), L.up_to(contents(now <> past), 50n), contents_take(now <> past, 50n))

def settled(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>) ->
    Trails(view(M.commit(new, now, past, future)),
      L.moved(M.same_all(M.on_map(M.commit(new, now, past, future)), M.things(now)), M.on_map(M.commit(new, now, past, future)),
        view(M.Sheet{now, past, future}))):
  match new:
    case None{}:
      %Equal.sym(Bool, M.same_all(M.things(now), M.things(now)), True{}, F.all_refl(M.things(now))) :
        Trails(view(M.Sheet{now, past, future}), L.moved(_, M.things(now), view(M.Sheet{now, past, future})))
      {==}
    case Some{+new}:
      settled.if(M.same_all(M.things(new), M.things(now)), new, now, past, future, {==})

def restored(old: M.Version, now: M.Version) -> {M.things(M.restore(old, now)) == M.things(old) : List<&2, M.Thing>}:
  match old now:
    case M.Version{_, _, _, _} M.Version{_, _, _, _}:
      {==}

def undone(sheet: M.Sheet) -> Trails(view(M.step(sheet, M.Undo{})), L.back(view(sheet))):
  match sheet:
    case M.Sheet{+now, Con{+older, +past}, +future}:
      Equal.cong(List<&2, M.Thing>, L.Trail, m => L.Trail{m, contents(past), M.things(now) <> contents(future)}, M.things(M.restore(older, now)), M.things(older),
        restored(older, now))
    case M.Sheet{_, Nil{}, _}:
      {==}

def redone(sheet: M.Sheet) -> Trails(view(M.step(sheet, M.Redo{})), L.forth(view(sheet))):
  match sheet:
    case M.Sheet{+now, +past, Con{+newer, +future}}:
      Equal.cong(List<&2, M.Thing>, L.Trail, m => L.Trail{m, M.things(now) <> contents(past), contents(future)}, M.things(M.restore(newer, now)), M.things(newer),
        restored(newer, now))
    case M.Sheet{_, _, Nil{}}:
      {==}

def reopened(sheet: M.Sheet) -> Trails(view(M.step(sheet, M.Reopen{})), L.opened(view(sheet))):
  match sheet:
    case M.Sheet{_, _, _}:
      {==}

def on_view(sheet: M.Sheet) -> {M.on_map(sheet) == L.here(view(sheet)) : List<&2, M.Thing>}:
  match sheet:
    case M.Sheet{_, _, _}:
      {==}

def did(sheet: M.Sheet, +request: M.Request) ->
    Trails(view(M.step(sheet, M.Change{request})),
      L.moved(M.same_all(M.on_map(M.step(sheet, M.Change{request})), M.on_map(sheet)), M.on_map(M.step(sheet, M.Change{request})), view(sheet))):
  match sheet:
    case M.Sheet{+now, +past, +future}:
      settled(M.made(request, now), now, past, future)

def trails(+start: M.Version, history: List<&2, M.Step>) -> Trails(view(M.run(start, history)), L.trail(start, history)):
  match history:
    case Nil{}:
      {==}
    case Con{M.Change{+request}, +before}:
      %trails(start, before) : Trails(view(M.step(M.run(start, before), M.Change{request})),
        L.moved(M.same_all(L.after(start, before, request), L.now(start, before)), L.after(start, before, request), _))
      did(M.run(start, before), request)
    case Con{M.Undo{}, +before}:
      %trails(start, before) : Trails(view(M.step(M.run(start, before), M.Undo{})), L.back(_))
      undone(M.run(start, before))
    case Con{M.Redo{}, +before}:
      %trails(start, before) : Trails(view(M.step(M.run(start, before), M.Redo{})), L.forth(_))
      redone(M.run(start, before))
    case Con{M.Reopen{}, +before}:
      %trails(start, before) : Trails(view(M.step(M.run(start, before), M.Reopen{})), L.opened(_))
      reopened(M.run(start, before))

def comes_back(+start: M.Version, +history: List<&2, M.Step>) -> {L.now(start, history) == L.here(L.trail(start, history)) : List<&2, M.Thing>}:
  %trails(start, history) : {L.now(start, history) == L.here(_) : List<&2, M.Thing>}
  on_view(M.run(start, history))

# WHAT IS ON THE MAP AFTER A CHANGE: what was made of it, or what was there, when it's refused.

def present(sheet: M.Sheet) -> M.Version:
  match sheet:
    case M.Sheet{now, _, _}:
      now

def result(new: Maybe<&2, M.Version>, now: M.Version) -> List<&2, M.Thing>:
  match new:
    case None{}:
      M.things(now)
    case Some{new}:
      M.things(new)

# Also when it gives what is there already, which the model takes for no change.
def committed.if(nothing: Bool, +new: M.Version, +now: M.Version, past: List<&2, M.Version>, future: List<&2, M.Version>,
    e: {M.same_all(M.things(new), M.things(now)) == nothing : Bool}) ->
    {M.on_map(M.commit.if(nothing, new, now, past, future)) == M.things(new) : List<&2, M.Thing>}:
  match nothing:
    case True{}:
      Equal.sym(List<&2, M.Thing>, M.things(new), M.things(now), F.all_true(M.things(new), M.things(now), e))
    case False{}:
      {==}

def committed(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>) ->
    {M.on_map(M.commit(new, now, past, future)) == result(new, now) : List<&2, M.Thing>}:
  match new:
    case None{}:
      {==}
    case Some{+new}:
      committed.if(M.same_all(M.things(new), M.things(now)), new, now, past, future, {==})

def after_is(sheet: M.Sheet, +request: M.Request) ->
    {M.on_map(M.step(sheet, M.Change{request})) == result(M.made(request, present(sheet)), present(sheet)) : List<&2, M.Thing>}:
  match sheet:
    case M.Sheet{+now, +past, +future}:
      committed(M.made(request, now), now, past, future)

def now_is(sheet: M.Sheet) -> {M.on_map(sheet) == M.things(present(sheet)) : List<&2, M.Thing>}:
  match sheet:
    case M.Sheet{_, _, _}:
      {==}
