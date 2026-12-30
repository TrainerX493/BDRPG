import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./undo.bend as N
import ./erase.bend as E
import ./tools.bend as W
import ./paint.bend as P
import ./paste.bend as C

# The proofs of the four laws of statements.bend, for every start and every history.

# LAW 1, for one change

def safe(request: M.Request, +map: M.Version, +thing: M.Thing, +h: F.True_(L.there(M.things(map), thing))) -> F.True_(L.safe(request, N.result(M.made(request, map), map), thing)):
  match request map:
    case M.Erase{+floors, +sides} M.Version{+things, _, _, _}:
      E.safe(things, floors, sides, thing, h)
    case M.Paint{+cells, +height, +finish, +moves} +map:
      P.paint_safe(moves, map, cells, height, finish, thing, h)
    case M.Draw{+lines, +sort} +map:
      W.draw_safe(lines, map, sort, thing, h)
    case M.Connect{+pairs, +finish} M.Version{+things, _, _, _}:
      W.connect_safe(pairs, things, finish, thing, h)
    case M.Begin{+floor} M.Version{+things, _, _, _}:
      W.begin_safe(M.starts(things, floor), M.has(things, floor), things, floor, thing, {==}, {==}, h)
    case M.Face{+facing} M.Version{+things, _, _, _}:
      W.face_safe(things, facing, thing, h)
    case M.Set{+kind, +number, +state} M.Version{+things, _, _, _}:
      W.set_safe(M.is_set(things, kind, number), things, kind, number, state, thing, h)
    case M.Paste{+floors, +sides, +finishes, +portals} +map:
      +new = M.lay_portals(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors))
      F.left(L.there(N.result(new, map), thing), L.there(N.result(new, map), L.changed(M.Paste{floors, sides, finishes, portals}, N.result(new, map), thing)),
        C.result_there(new, map, thing, h, C.paste_there(floors, sides, finishes, portals, map, thing, h)))

def L.nothing_else_goes(start, history, request, thing, was):
  +start = start
  +history = history
  +request = request
  +thing = thing
  +sheet = M.run(start, history)
  %Equal.sym(List<&2, M.Thing>, L.after(start, history, request), N.result(M.made(request, N.present(sheet)), N.present(sheet)), N.after_is(sheet, request)) : F.True_(L.safe(request, _, thing))
  safe(request, N.present(sheet), thing, {%N.now_is(sheet) : F.True_(L.there(_, thing)); was : F.True_(L.there(M.things(N.present(sheet)), thing))})

# LAW 2

def erased(sheet: M.Sheet, +floors: List<&2, M.Place>, +sides: List<&2, M.Line>) ->
    {M.on_map(M.step(sheet, M.Change{M.Erase{floors, sides}})) == M.erase(M.on_map(sheet), floors, sides) : List<&2, M.Thing>}:
  match sheet:
    case M.Sheet{M.Version{+things, +f, +s, +p}, +past, +future}:
      N.committed(Some{M.Version{M.erase(things, floors, sides), f, s, p}}, M.Version{things, f, s, p}, past, future)

def L.what_you_pick_is_gone(start, history, floors, sides, thing, left):
  +start = start
  +history = history
  +floors = floors
  +sides = sides
  +thing = thing
  E.really_gone(L.now(start, history), floors, sides, thing,
    {%erased(M.run(start, history), floors, sides) : F.True_(L.there(_, thing)); left : F.True_(L.there(M.erase(L.now(start, history), floors, sides), thing))})

# LAW 3, for one change

def order(request: M.Request, +map: M.Version, +h: F.True_(L.in_order(M.things(map)))) -> F.True_(L.in_order(N.result(M.made(request, map), map))):
  match request map:
    case M.Erase{+floors, +sides} M.Version{+things, _, _, _}:
      E.in_order(things, floors, sides, h)
    case M.Paint{+cells, +height, +finish, +moves} +map:
      P.paint_order(moves, map, cells, height, finish, h)
    case M.Draw{+lines, +sort} +map:
      W.draw_order(lines, map, sort, h)
    case M.Connect{+pairs, +finish} M.Version{+things, _, _, _}:
      W.connect_order(pairs, things, finish, h)
    case M.Begin{+floor} M.Version{+things, _, _, _}:
      W.begin_order(M.starts(things, floor), M.has(things, floor), things, floor, {==}, h)
    case M.Face{+facing} M.Version{+things, _, _, _}:
      W.face_order(things, facing, h)
    case M.Set{+kind, +number, +state} M.Version{+things, _, _, _}:
      W.set_order(M.is_set(things, kind, number), things, kind, number, state, h)
    case M.Paste{+floors, +sides, +finishes, +portals} +map:
      C.result_order(M.lay_portals(portals, M.lay_finishes(finishes, M.lay_sides(sides, M.lay_floors(floors, Some{map})), floors)), map, h, C.paste_order(floors, sides, finishes, portals, map, h))

# And for a whole history: every map that Undo and Redo keep is in order too.

def all_order(maps: List<&2, M.Version>) -> Bool:
  match maps:
    case Nil{}:
      True{}
    case Con{map, rest}:
      Bool.and(L.in_order(M.things(map)), all_order(rest))

def whole(sheet: M.Sheet) -> Bool:
  match sheet:
    case M.Sheet{now, past, future}:
      Bool.and(L.in_order(M.things(now)), Bool.and(all_order(past), all_order(future)))

def take_order(maps: List<&2, M.Version>, n: Nat, +h: F.True_(all_order(maps))) -> F.True_(all_order(List.take(&2, M.Version, maps, n))):
  match maps n:
    case Nil{} 0n:
      {==}
    case Nil{} 1n+_:
      {==}
    case Con{_, _} 0n:
      {==}
    case Con{+map, +rest} 1n+n:
      F.both(L.in_order(M.things(map)), all_order(List.take(&2, M.Version, rest, n)), F.first(L.in_order(M.things(map)), all_order(rest), h),
        take_order(rest, n, F.second(L.in_order(M.things(map)), all_order(rest), h)))

def commit_order.if(nothing: Bool, +new: M.Version, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, n: F.True_(L.in_order(M.things(new))),
    +h: F.True_(whole(M.Sheet{now, past, future}))) -> F.True_(whole(M.commit.if(nothing, new, now, past, future))):
  match nothing:
    case True{}:
      h
    case False{}:
      +a = L.in_order(M.things(now))
      +older = List.take(&2, M.Version, now <> past, M.limit())
      F.both(L.in_order(M.things(new)), Bool.and(all_order(older), True{}), n, F.both(all_order(older), True{}, take_order(now <> past, M.limit(),
        F.both(a, all_order(past), F.first(a, Bool.and(all_order(past), all_order(future)), h),
          F.first(all_order(past), all_order(future), F.second(a, Bool.and(all_order(past), all_order(future)), h)))), {==}))

def commit_order(new: Maybe<&2, M.Version>, +now: M.Version, +past: List<&2, M.Version>, +future: List<&2, M.Version>, n: F.True_(L.in_order(N.result(new, now))),
    +h: F.True_(whole(M.Sheet{now, past, future}))) -> F.True_(whole(M.commit(new, now, past, future))):
  match new:
    case None{}:
      h
    case Some{+new}:
      commit_order.if(M.same_all(M.things(new), M.things(now)), new, now, past, future, n, h)

def restored(+old: M.Version, +now: M.Version, h: F.True_(L.in_order(M.things(old)))) -> F.True_(L.in_order(M.things(M.restore(old, now)))):
  %Equal.sym(List<&2, M.Thing>, M.things(M.restore(old, now)), M.things(old), N.restored(old, now)) : F.True_(L.in_order(_))
  h

def step_order(sheet: M.Sheet, step: M.Step, +h: F.True_(whole(sheet))) -> F.True_(whole(M.step(sheet, step))):
  match sheet step:
    case M.Sheet{+now, +past, +future} M.Change{+request}:
      commit_order(M.made(request, now), now, past, future, order(request, now, F.first(L.in_order(M.things(now)), Bool.and(all_order(past), all_order(future)), h)), h)
    case M.Sheet{+now, Nil{}, +future} M.Undo{}:
      h
    case M.Sheet{+now, Con{+older, +past}, +future} M.Undo{}:
      +a = L.in_order(M.things(now))
      +b = L.in_order(M.things(older))
      +rest = {F.second(a, Bool.and(Bool.and(b, all_order(past)), all_order(future)), h) : F.True_(Bool.and(Bool.and(b, all_order(past)), all_order(future)))}
      +back = {F.first(Bool.and(b, all_order(past)), all_order(future), rest) : F.True_(Bool.and(b, all_order(past)))}
      F.both(L.in_order(M.things(M.restore(older, now))), Bool.and(all_order(past), Bool.and(a, all_order(future))), restored(older, now, F.first(b, all_order(past), back)),
        F.both(all_order(past), Bool.and(a, all_order(future)), F.second(b, all_order(past), back),
          F.both(a, all_order(future), F.first(a, Bool.and(Bool.and(b, all_order(past)), all_order(future)), h), F.second(Bool.and(b, all_order(past)), all_order(future), rest))))
    case M.Sheet{+now, +past, Nil{}} M.Redo{}:
      h
    case M.Sheet{+now, +past, Con{+newer, +future}} M.Redo{}:
      +a = L.in_order(M.things(now))
      +b = L.in_order(M.things(newer))
      +rest = {F.second(a, Bool.and(all_order(past), Bool.and(b, all_order(future))), h) : F.True_(Bool.and(all_order(past), Bool.and(b, all_order(future))))}
      +forth = {F.second(all_order(past), Bool.and(b, all_order(future)), rest) : F.True_(Bool.and(b, all_order(future)))}
      F.both(L.in_order(M.things(M.restore(newer, now))), Bool.and(Bool.and(a, all_order(past)), all_order(future)), restored(newer, now, F.first(b, all_order(future), forth)),
        F.both(Bool.and(a, all_order(past)), all_order(future),
          F.both(a, all_order(past), F.first(a, Bool.and(all_order(past), Bool.and(b, all_order(future))), h), F.first(all_order(past), Bool.and(b, all_order(future)), rest)),
          F.second(b, all_order(future), forth)))
    case M.Sheet{+now, +past, +future} M.Reopen{}:
      F.both(L.in_order(M.things(now)), True{}, F.first(L.in_order(M.things(now)), Bool.and(all_order(past), all_order(future)), h), {==})

def run_order(+start: M.Version, history: List<&2, M.Step>, +h: F.True_(L.in_order(M.things(start)))) -> F.True_(whole(M.run(start, history))):
  match history:
    case Nil{}:
      F.both(L.in_order(M.things(start)), True{}, h, {==})
    case Con{+latest, +before}:
      step_order(M.run(start, before), latest, run_order(start, before, h))

def now_order(sheet: M.Sheet, h: F.True_(whole(sheet))) -> F.True_(L.in_order(M.on_map(sheet))):
  match sheet:
    case M.Sheet{+now, +past, +future}:
      F.first(L.in_order(M.things(now)), Bool.and(all_order(past), all_order(future)), h)

def L.everything_has_its_place(start, history, opened):
  +start = start
  +history = history
  now_order(M.run(start, history), run_order(start, history, opened))

# LAW 4

def L.it_all_comes_back(start, history):
  N.comes_back(start, history)
