import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./steps.bend as S
import ./rows.bend as W

# Along every history the number of a version says what is on it: no two versions of a map with
# different contents ever have the same number. That is what makes a late Yes safe.

# Claims that a proof may use more than once.
def Both(-A: Data, -B: Data) -> Data:
  Sigma<&2, &2, A, _ => B>

def left(-A: Data, -B: Data, both: Both(A, B)) -> A:
  (a, _) = both
  a

def right(-A: Data, -B: Data, both: Both(A, B)) -> B:
  (_, b) = both
  b

def content_of(map: Maybe<&2, M.Sheet>) -> Nat:
  match map:
    case None{}:
      0n
    case Some{M.Sheet{M.Version{_, content}, _, _}}:
      content

# What the version of this map with number `n` holds: what the map held when that number was new.
def named(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat, +n: Nat) -> Nat:
  match history:
    case Nil{}:
      content_of(S.sheet(M.run(start, Nil{}), map))
    case Con{+step, +before}:
      Bool.pick(Nat, Nat.is_le(n, S.last_of(M.run(start, before))), named(start, before, map, n),
        content_of(S.sheet(M.run(start, step <> before), map)))

# Every version of a map has a number up to the last one, and holds what `name` says.

def Known(-last: Nat, -name: Nat -> Nat, version: M.Version) -> Data:
  match version:
    case M.Version{+n, content}:
      Both(F.True_(Nat.is_le(n, last)), {name(n) == content : Nat})

def All(-last: Nat, -name: Nat -> Nat, versions: List<&2, M.Version>) -> Data:
  match versions:
    case Nil{}:
      Unit
    case Con{version, rest}:
      Both(Known(last, name, version), All(last, name, rest))

def Fits(-last: Nat, -name: Nat -> Nat, map: Maybe<&2, M.Sheet>) -> Data:
  match map:
    case None{}:
      Unit
    case Some{M.Sheet{now, past, future}}:
      Both(Known(last, name, now), Both(All(last, name, past), All(last, name, future)))

def fresh_fits(start: List<&2, Nat>, map: Nat) ->
    Fits(0n, _ => content_of(M.at(M.Sheet, M.fresh(start), map)), M.at(M.Sheet, M.fresh(start), map)):
  match start map:
    case Nil{} _:
      Unit{}
    case Con{_, _} 0n:
      (({==}, {==}), (Unit{}, Unit{}))
    case Con{_, rest} 1n+map:
      fresh_fits(rest, map)

# The names after a step: an old number keeps its name, and the next one is for `content`.
def next(last: Nat, name: Nat -> Nat, content: Nat) -> Nat -> Nat:
  +n => Bool.pick(Nat, Nat.is_le(n, last), name(n), content)

def used_up(new: Maybe<&2, M.Sheet>, n: Nat, last: Nat, h: F.True_(Nat.is_le(n, last))) -> F.True_(Nat.is_le(n, M.used(new, last))):
  match new:
    case None{}:
      h
    case Some{_}:
      F.le_up(n, last, h)

# So whatever fitted before a step still does.

def carry_one(+new: Maybe<&2, M.Sheet>, +last: Nat, -name: Nat -> Nat, -content: Nat,
    version: M.Version, h: Known(last, name, version)) ->
    Known(M.used(new, last), next(last, name, content), version):
  match version:
    case M.Version{+n, held}:
      (+low, named) = h
      (used_up(new, n, last, low),
        %Equal.sym(Bool, Nat.is_le(n, last), True{}, low) : {Bool.pick(Nat, _, name(n), content) == held : Nat}
        named)

def carry_all(versions: List<&2, M.Version>, +new: Maybe<&2, M.Sheet>, +last: Nat, -name: Nat -> Nat, -content: Nat,
    h: All(last, name, versions)) -> All(M.used(new, last), next(last, name, content), versions):
  match versions:
    case Nil{}:
      Unit{}
    case Con{version, rest}:
      (one, more) = h
      (carry_one(new, last, name, content, version, one), carry_all(rest, new, last, name, content, more))

def carry(sheet: Maybe<&2, M.Sheet>, +new: Maybe<&2, M.Sheet>, +last: Nat, -name: Nat -> Nat, -content: Nat,
    h: Fits(last, name, sheet)) -> Fits(M.used(new, last), next(last, name, content), sheet):
  match sheet:
    case None{}:
      Unit{}
    case Some{M.Sheet{now, past, future}}:
      (one, more) = h
      (before, after) = more
      (carry_one(new, last, name, content, now, one),
        (carry_all(past, new, last, name, content, before), carry_all(future, new, last, name, content, after)))

def all_first(versions: List<&2, M.Version>, n: Nat, -last: Nat, -name: Nat -> Nat, h: All(last, name, versions)) ->
    All(last, name, M.first(M.Version, versions, n)):
  match versions n:
    case Nil{} _:
      Unit{}
    case Con{_, _} 0n:
      Unit{}
    case Con{_, rest} 1n+n:
      (one, more) = h
      (one, all_first(rest, n, last, name, more))

# A new state of the open map fits too: a change gets the next number, and an Undo or a Redo only
# moves versions about.

def Moves(+map: Maybe<&2, M.Sheet>, +last: Nat, +effect: S.Effect, -name: Nat -> Nat) -> Data:
  Fits(S.last_after(map, last, effect),
    next(last, name, content_of(W.now_here(map, S.made(map, last, effect)))),
    W.now_here(map, S.made(map, last, effect)))

def commit_fits(same: Bool, +n: Nat, +old: Nat, +past: List<&2, M.Version>, +future: List<&2, M.Version>, +new: Nat, +last: Nat, -name: Nat -> Nat,
    h: Fits(last, name, Some{M.Sheet{M.Version{n, old}, past, future}})) ->
    Fits(M.used(M.commit.if(same, M.Version{n, old}, past, M.Version{1n+last, new}), last),
      next(last, name, content_of(W.now_here(Some{M.Sheet{M.Version{n, old}, past, future}}, M.commit.if(same, M.Version{n, old}, past, M.Version{1n+last, new})))),
      W.now_here(Some{M.Sheet{M.Version{n, old}, past, future}}, M.commit.if(same, M.Version{n, old}, past, M.Version{1n+last, new}))):
  match same:
    case True{}:
      carry(Some{M.Sheet{M.Version{n, old}, past, future}}, None{}, last, name, old, h)
    case False{}:
      (now, more) = h
      (before, _) = more
      ((F.le_refl(last), %Equal.sym(Bool, Nat.is_le(1n+last, last), False{}, F.next_is_new(last)) : {Bool.pick(Nat, _, name(1n+last), new) == new : Nat}
          {==}),
        (all_first(M.Version{n, old} <> past, 50n, 1n+last, next(last, name, new),
            (carry_one(Some{M.Sheet{M.Version{n, old}, Nil{}, Nil{}}}, last, name, new, M.Version{n, old}, now),
              carry_all(past, Some{M.Sheet{M.Version{n, old}, Nil{}, Nil{}}}, last, name, new, before))),
          Unit{}))

def effect_fits(+map: Maybe<&2, M.Sheet>, +last: Nat, effect: S.Effect, -name: Nat -> Nat, h: Fits(last, name, map)) ->
    Moves(map, last, effect, name):
  match map effect:
    case None{} S.Stays{}:
      Unit{}
    case None{} S.Made{_}:
      Unit{}
    case None{} S.Turned{_}:
      Unit{}
    case Some{map} S.Stays{}:
      carry(Some{map}, None{}, last, name, content_of(Some{map}), h)
    case Some{M.Sheet{M.Version{+n, +old}, +past, +future}} S.Made{None{}}:
      carry(Some{M.Sheet{M.Version{n, old}, past, future}}, None{}, last, name, old, h)
    case Some{M.Sheet{M.Version{+n, +old}, +past, +future}} S.Made{Some{+new}}:
      commit_fits(Nat.is_eq(new, old), n, old, past, future, new, last, name, h)
    case Some{M.Sheet{+now, Nil{}, +future}} S.Turned{False{}}:
      carry(Some{M.Sheet{now, Nil{}, future}}, None{}, last, name, content_of(Some{M.Sheet{now, Nil{}, future}}), h)
    case Some{M.Sheet{+now, Con{+older, +past}, +future}} S.Turned{False{}}:
      (one, more) = h
      (before, after) = more
      (two, rest) = before
      carry(Some{M.Sheet{older, past, now <> future}}, None{}, last, name, content_of(Some{M.Sheet{older, past, now <> future}}),
        (two, (rest, (one, after))))
    case Some{M.Sheet{+now, +past, Nil{}}} S.Turned{True{}}:
      carry(Some{M.Sheet{now, past, Nil{}}}, None{}, last, name, content_of(Some{M.Sheet{now, past, Nil{}}}), h)
    case Some{M.Sheet{+now, +past, Con{+newer, +future}}} S.Turned{True{}}:
      (one, more) = h
      (before, after) = more
      (two, rest) = after
      carry(Some{M.Sheet{newer, now <> past, future}}, None{}, last, name, content_of(Some{M.Sheet{newer, now <> past, future}}),
        (two, ((one, before), rest)))

# Now along every history.

def Named(+start: List<&2, Nat>, +history: List<&2, M.Step>, +map: Nat) -> Data:
  Fits(S.last_of(M.run(start, history)), n => named(start, history, map, n), S.sheet(M.run(start, history), map))

# What the versions of a map look like after a step, by the names before it.
def After(+w: M.World, +step: M.Step, +map: Nat, -name: Nat -> Nat) -> Data:
  Fits(S.last_of(M.step(w, step)), next(S.last_of(w), name, content_of(S.sheet(M.step(w, step), map))), S.sheet(M.step(w, step), map))

def step_fits_elsewhere(+w: M.World, +step: M.Step, +map: Nat, -name: Nat -> Nat, other: F.False_(Nat.is_eq(map, S.open_of(w))),
    h: Fits(S.last_of(w), name, S.sheet(w, map))) -> After(w, step, map, name):
  %Equal.sym(Nat, S.last_of(M.step(w, step)), S.last_after(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step)), S.step_last(w, step)) :
    Fits(_, next(S.last_of(w), name, content_of(S.sheet(M.step(w, step), map))), S.sheet(M.step(w, step), map))
  %Equal.sym(Maybe<&2, M.Sheet>, S.sheet(M.step(w, step), map), S.sheet(w, map), W.step_elsewhere(w, step, map, other)) :
    Fits(S.last_after(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step)), next(S.last_of(w), name, content_of(_)), _)
  carry(S.sheet(w, map), S.changed(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step)), S.last_of(w), name, content_of(S.sheet(w, map)), h)

def step_fits_here(+w: M.World, +step: M.Step, -name: Nat -> Nat, h: Fits(S.last_of(w), name, S.sheet(w, S.open_of(w)))) ->
    After(w, step, S.open_of(w), name):
  %Equal.sym(Nat, S.last_of(M.step(w, step)), S.last_after(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step)), S.step_last(w, step)) :
    Fits(_, next(S.last_of(w), name, content_of(S.sheet(M.step(w, step), S.open_of(w)))), S.sheet(M.step(w, step), S.open_of(w)))
  %Equal.sym(Maybe<&2, M.Sheet>, S.sheet(M.step(w, step), S.open_of(w)), W.now_here(S.sheet(w, S.open_of(w)), W.new(w, step)), W.step_here(w, step)) :
    Fits(S.last_after(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step)), next(S.last_of(w), name, content_of(_)), _)
  effect_fits(S.sheet(w, S.open_of(w)), S.last_of(w), S.effect(w, step), name, h)

def step_fits_at(+w: M.World, +step: M.Step, -map: Nat, -name: Nat -> Nat, open: {S.open_of(w) == map : Nat}) ->
    (Fits(S.last_of(w), name, S.sheet(w, map)) -> After(w, step, map, name)):
  %open : Fits(S.last_of(w), name, S.sheet(w, _)) -> After(w, step, _, name)
  h => step_fits_here(w, step, name, h)

def step_fits(here: Bool, +w: M.World, +step: M.Step, +map: Nat, -name: Nat -> Nat, is_here: {Nat.is_eq(map, S.open_of(w)) == here : Bool},
    h: Fits(S.last_of(w), name, S.sheet(w, map))) -> After(w, step, map, name):
  match here:
    case False{}:
      step_fits_elsewhere(w, step, map, name, is_here, h)
    case True{}:
      step_fits_at(w, step, map, name, Equal.sym(Nat, map, S.open_of(w), F.eq_true(map, S.open_of(w), is_here)))(h)

def fits(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat) -> Named(start, history, map):
  match history:
    case Nil{}:
      fresh_fits(start, map)
    case Con{+step, +before}:
      step_fits(Nat.is_eq(map, S.open_of(M.run(start, before))), M.run(start, before), step, map, n => named(start, before, map, n), {==},
        fits(start, before, map))

# A number that was given out when the question came up still names what it did then.

def Lasts(asked: Maybe<&2, L.Asked>, -start: List<&2, Nat>, -history: List<&2, M.Step>, -map: Nat, -n: Nat) -> Type:
  match asked:
    case None{}:
      Unit
    case Some{L.Asked{_, +before}}:
      F.True_(Nat.is_le(n, S.last_of(M.run(start, before)))) ->
        Both(F.True_(Nat.is_le(n, S.last_of(M.run(start, history)))), {named(start, history, map, n) == named(start, before, map, n) : Nat})

def lasts_one(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, -map: Nat, +n: Nat, +low: F.True_(Nat.is_le(n, S.last_of(M.run(start, before))))) ->
    Both(F.True_(Nat.is_le(n, S.last_of(M.run(start, step <> before)))), {named(start, step <> before, map, n) == named(start, before, map, n) : Nat}):
  (%Equal.sym(Nat, S.last_of(M.run(start, step <> before)),
        S.last_after(S.sheet(M.run(start, before), S.open_of(M.run(start, before))), S.last_of(M.run(start, before)), S.effect(M.run(start, before), step)),
        S.step_last(M.run(start, before), step)) : F.True_(Nat.is_le(n, _))
      used_up(S.changed(S.sheet(M.run(start, before), S.open_of(M.run(start, before))), S.last_of(M.run(start, before)), S.effect(M.run(start, before), step)),
        n, S.last_of(M.run(start, before)), low),
    %Equal.sym(Bool, Nat.is_le(n, S.last_of(M.run(start, before))), True{}, low) :
        {Bool.pick(Nat, _, named(start, before, map, n), content_of(S.sheet(M.run(start, step <> before), map))) == named(start, before, map, n) : Nat}
      {==})

def lasts_two(+start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, +first: List<&2, M.Step>, -map: Nat, +n: Nat,
    +h: Both(F.True_(Nat.is_le(n, S.last_of(M.run(start, before)))), {named(start, before, map, n) == named(start, first, map, n) : Nat})) ->
    Both(F.True_(Nat.is_le(n, S.last_of(M.run(start, step <> before)))), {named(start, step <> before, map, n) == named(start, first, map, n) : Nat}):
  (+low, same) = h
  %same : Both(F.True_(Nat.is_le(n, S.last_of(M.run(start, step <> before)))), {named(start, step <> before, map, n) == _ : Nat})
  lasts_one(start, step, before, map, n, low)

def lasts_more(asked: Maybe<&2, L.Asked>, +start: List<&2, Nat>, +step: M.Step, +before: List<&2, M.Step>, -map: Nat, +n: Nat,
    h: Lasts(asked, start, before, map, n)) -> Lasts(asked, start, step <> before, map, n):
  match asked:
    case None{}:
      Unit{}
    case Some{L.Asked{_, +first}}:
      low => lasts_two(start, step, before, first, map, n, h(low))

def lasts(+start: List<&2, Nat>, history: List<&2, M.Step>, +map: Nat, +n: Nat) -> Lasts(L.question(history), start, history, map, n):
  match history:
    case Nil{}:
      Unit{}
    case Con{M.Ask{+result}, +before}:
      low => lasts_one(start, M.Ask{result}, before, map, n, low)
    case Con{M.Grab{}, _}:
      Unit{}
    case Con{M.Yes{}, _}:
      Unit{}
    case Con{M.Cancel{}, _}:
      Unit{}
    case Con{M.Open{+opened}, +before}:
      lasts_more(L.question(before), start, M.Open{opened}, before, map, n, lasts(start, before, map, n))
    case Con{M.Edit{+result}, +before}:
      lasts_more(L.question(before), start, M.Edit{result}, before, map, n, lasts(start, before, map, n))
    case Con{M.Release{+result}, +before}:
      lasts_more(L.question(before), start, M.Release{result}, before, map, n, lasts(start, before, map, n))
    case Con{M.Undo{}, +before}:
      lasts_more(L.question(before), start, M.Undo{}, before, map, n, lasts(start, before, map, n))
    case Con{M.Redo{}, +before}:
      lasts_more(L.question(before), start, M.Redo{}, before, map, n, lasts(start, before, map, n))
