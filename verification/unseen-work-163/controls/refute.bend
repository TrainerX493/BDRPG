import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What the refutations share. controls.py puts this beside a broken subject.bend.

# The two laws as plain claims. law_is.bend checks that these are the laws.
def Law1() -> Type:
  @history: List<&2, M.Step> -> @step: M.Step -> @folder: Nat -> L.Respects(history, step, folder)

def Law2() -> Type:
  @history: List<&2, M.Step> -> @e: Nat -> @button: M.Button -> @id: Nat -> @path: Nat ->
    @version: Maybe<&2, M.Version> -> L.Quiet(history) ->
    {L.aim(M.run(history), L.screen(history, e), button, L.project(history, e)) == Some{L.Goal{path, version}} : Maybe<&2, L.Goal>} ->
    {M.look(M.run(history), path) == version : Maybe<&2, M.Version>} ->
    Exists(Nat, steps => L.Went(L.goes_on(steps, e, id, M.Choose{e, button} <> history), e, path,
      L.written(Some{L.Pressed{button, history}}, e)))

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def saves(history: List<&2, M.Step>, +e: Nat, button: M.Button, n: Nat, +id: Nat) -> List<&2, M.Step>:
  L.goes_on(n, e, id, M.Choose{e, button} <> history)

# Folder 1 is at path 1 and holds a project with work 10. Folder 2 is at path 2 and is empty.
# Editors 1 and 2 have both opened the project and changed it, to 11 and to 12.
def start() -> List<&2, M.Step>:
  tell([M.Repoint{1n, Some{1n}}, M.Rewrite{1n, Some{M.Manifest{100n, M.Project{10n}}}}, M.Repoint{2n, Some{2n}},
    M.Choose{1n, M.Open{1n}}, M.Choose{2n, M.Open{1n}}, M.Choose{1n, M.Edit{11n}}, M.Choose{2n, M.Edit{12n}}], Nil{})

# Things that can't be equal.
def versions_differ(+a: M.Version, +b: M.Version, no: {M.same_version(a, b) == False{} : Bool}, same: {a == b : M.Version}) -> Empty:
  F.clash(M.same_version(a, b), no, %same : F.True_(M.same_version(a, _)); F.version_refl(a))

def founds_differ(+a: Maybe<&2, M.Version>, +b: Maybe<&2, M.Version>, no: {M.same_found(a, b) == False{} : Bool},
    same: {a == b : Maybe<&2, M.Version>}) -> Empty:
  F.clash(M.same_found(a, b), no, %same : F.True_(M.same_found(a, _)); F.found_refl(a))

def files_differ(+a: Maybe<&2, M.Manifest>, +b: Maybe<&2, M.Manifest>,
    no: {M.same_found(M.version_in(0n, a), M.version_in(0n, b)) == False{} : Bool},
    same: {a == b : Maybe<&2, M.Manifest>}) -> Empty:
  founds_differ(M.version_in(0n, a), M.version_in(0n, b), no,
    Equal.cong(Maybe<&2, M.Manifest>, Maybe<&2, M.Version>, m => M.version_in(0n, m), a, b, same))

def content_or(m: Maybe<&2, M.Content>) -> M.Content:
  match m:
    case None{}:
      M.Barred{0n}
    case Some{c}:
      c

def contents_differ(+a: M.Content, +b: M.Content, no: {M.same_content(a, b) == False{} : Bool},
    same: {Some{a} == Some{b} : Maybe<&2, M.Content>}) -> Empty:
  F.clash(M.same_content(a, b), no,
    %Equal.cong(Maybe<&2, M.Content>, M.Content, m => content_or(m), Some{a}, Some{b}, same) :
      F.True_(M.same_content(a, _));
    F.content_refl(a))

# What the first law says about a step that says Saved. Going there through a history that isn't
# written out keeps the kernel from unfolding it over and over.
def saved(claim: Law1(), +history: List<&2, M.Step>, +e: Nat, +id: Nat, -path: Nat, +f: Nat, -file: M.Manifest,
    shown: {L.showed(M.Go{e, id}, history) == M.Saved{path, M.Version{f, file}} : M.Screen}) ->
    L.SavedRight(history, e, path, f, file, M.folder(M.run(M.Go{e, id} <> history), f)):
  %F.eq_refl(f) : L.Choice(_, L.SavedRight(history, e, path, f, file, M.folder(M.run(M.Go{e, id} <> history), f)),
      L.Untouched(history, f, M.folder(M.run(M.Go{e, id} <> history), f)))
  %shown : L.Rule(_, history, e, f, M.folder(M.run(M.Go{e, id} <> history), f))
  claim(history)(M.Go{e, id})(f)

def met(-history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat, -file: M.Manifest, -now: M.Folder,
    rule: L.SavedRight(history, e, path, f, file, now)) -> L.MetOne(L.goals(L.press(history, e), e), history, e, path, f, now):
  (_, rest) = rule
  (_, met) = rest
  met

# A save that replaced `old`, which is no goal of it, though nobody outside had touched the file.
def no_goal(goals: List<&2, L.Goal>, +old: M.Version) -> Bool:
  match goals:
    case Nil{}:
      True{}
    case Con{L.Goal{_, version}, rest}:
      Bool.and(Bool.not(M.same_found(Some{old}, version)), no_goal(rest, old))

def not_true(b: Bool, h: F.True_(Bool.not(b))) -> {b == False{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, F.never(h))

def not_one(+version: M.Version, +old: M.Version, -looked: Maybe<&2, M.Version>, -meddled: Bool,
    differ: {M.same_version(old, version) == False{} : Bool}, calm: {meddled == False{} : Bool},
    one: Or({old == version : M.Version}, Pair({looked == Some{version} : Maybe<&2, M.Version>}, {meddled == True{} : Bool}))) -> Empty:
  match one:
    case Inl{same}:
      versions_differ(old, version, differ, same)
    case Inr{(_, yes)}:
      F.clash(meddled, calm, yes)

def not_replaced(version: Maybe<&2, M.Version>, +old: M.Version, -looked: Maybe<&2, M.Version>, -meddled: Bool,
    -copies: List<&2, M.Content>, differ: {M.same_found(Some{old}, version) == False{} : Bool},
    calm: {meddled == False{} : Bool}, replaced: L.Replaced(Some{old}, version, looked, meddled, copies)) -> Empty:
  match version:
    case None{}:
      replaced
    case Some{+version}:
      (_, one) = replaced
      not_one(version, old, looked, meddled, differ, calm, one)

def not_met(goals: List<&2, L.Goal>, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat, -now: M.Folder,
    +old: M.Version, +is_old: {M.inside(M.run(history), f) == Some{old} : Maybe<&2, M.Version>},
    +differ: F.True_(no_goal(goals, old)), +calm: {L.meddled(history, e, f) == False{} : Bool},
    met: L.MetOne(goals, history, e, path, f, now)) -> Empty:
  match goals met:
    case Nil{} none:
      none
    case Con{L.Goal{_, +version}, +rest} Inl{(_, (_, replaced))}:
      not_replaced(version, old, M.inside(L.last(history, e), f), L.meddled(history, e, f), M.kept_of(now),
        not_true(M.same_found(Some{old}, version),
          F.first(Bool.not(M.same_found(Some{old}, version)), no_goal(rest, old), differ)), calm,
        %is_old : L.Replaced(_, version, M.inside(L.last(history, e), f), L.meddled(history, e, f), M.kept_of(now));
        replaced)
    case Con{L.Goal{_, +version}, +rest} Inr{later}:
      not_met(rest, history, e, path, f, now, old, is_old,
        F.second(Bool.not(M.same_found(Some{old}, version)), no_goal(rest, old), differ), calm, later)

def Never_agreed(-history: List<&2, M.Step>, -e: Nat, -old: M.Version) -> Data:
  F.True_(no_goal(L.goals(L.press(history, e), e), old))

def unseen(claim: Law1(), +history: List<&2, M.Step>, +e: Nat, +id: Nat, -path: Nat, +f: Nat, -file: M.Manifest,
    +old: M.Version, shown: {L.showed(M.Go{e, id}, history) == M.Saved{path, M.Version{f, file}} : M.Screen},
    is_old: {M.inside(M.run(history), f) == Some{old} : Maybe<&2, M.Version>},
    differ: Never_agreed(history, e, old),
    calm: {L.meddled(history, e, f) == False{} : Bool}) -> Empty:
  not_met(L.goals(L.press(history, e), e), history, e, path, f, M.folder(M.run(M.Go{e, id} <> history), f), old, is_old,
    differ, calm,
    met(history, e, path, f, file, M.folder(M.run(M.Go{e, id} <> history), f), saved(claim, history, e, id, path, f, file, shown)))

# A save that replaced an unreadable file, which was a goal of it, without a copy of its bytes.
def holds(+content: M.Content, copies: List<&2, M.Content>) -> Bool:
  match copies:
    case Nil{}:
      False{}
    case Con{first, rest}:
      Bool.or(M.same_content(first, content), holds(content, rest))

def or_false(a: Bool, -b: Bool, no: {Bool.or(a, b) == False{} : Bool}) -> {a == False{} : Bool}:
  match a:
    case False{}:
      {==}
    case True{}:
      no

def or_other(a: Bool, -b: Bool, no: {Bool.or(a, b) == False{} : Bool}) -> {b == False{} : Bool}:
  match a:
    case False{}:
      no
    case True{}:
      Empty.absurd({b == False{} : Bool}, F.clash(True{}, no, {==}))

def not_held(+content: M.Content, copies: List<&2, M.Content>, +no: {holds(content, copies) == False{} : Bool},
    held: L.Holds(content, copies)) -> Empty:
  match copies held:
    case Nil{} none:
      none
    case Con{+first, +rest} Inl{same}:
      contents_differ(first, content, or_false(M.same_content(first, content), holds(content, rest), no),
        Equal.cong(M.Content, Maybe<&2, M.Content>, c => Some{c}, first, content, same))
    case Con{+first, +rest} Inr{later}:
      not_held(content, rest, or_other(M.same_content(first, content), holds(content, rest), no), later)

def damaged() -> M.Version:
  M.Version{3n, M.Manifest{103n, M.Damaged{7n}}}

def opened() -> M.Version:
  M.Version{1n, M.Manifest{100n, M.Project{10n}}}

# The two goals of a Yes to the question about `damaged()`, by an editor that opened `opened()`.
def Asked(-history: List<&2, M.Step>, -now: M.Folder) -> Type:
  L.MetOne([L.Goal{3n, Some{damaged()}}, L.Goal{1n, Some{opened()}}], history, 1n, 3n, 3n, now)

def first_goal(-looked: Maybe<&2, M.Version>, -meddled: Bool, copies: List<&2, M.Content>,
    no: {holds(M.Damaged{7n}, copies) == False{} : Bool},
    replaced: L.Replaced(Some{damaged()}, Some{damaged()}, looked, meddled, copies)) -> Empty:
  (held, _) = replaced
  not_held(M.Damaged{7n}, copies, no, held)

def uncopied_goal(-history: List<&2, M.Step>, +now: M.Folder,
    is_old: {M.inside(M.run(history), 3n) == Some{damaged()} : Maybe<&2, M.Version>},
    calm: {L.meddled(history, 1n, 3n) == False{} : Bool},
    no: {holds(M.Damaged{7n}, M.kept_of(now)) == False{} : Bool}, met: Asked(history, now)) -> Empty:
  match met:
    case Inl{(_, (_, replaced))}:
      first_goal(M.inside(L.last(history, 1n), 3n), L.meddled(history, 1n, 3n), M.kept_of(now), no,
        %is_old : L.Replaced(_, Some{damaged()}, M.inside(L.last(history, 1n), 3n), L.meddled(history, 1n, 3n), M.kept_of(now));
        replaced)
    case Inr{Inl{(_, (_, replaced))}}:
      not_replaced(Some{opened()}, damaged(), M.inside(L.last(history, 1n), 3n), L.meddled(history, 1n, 3n), M.kept_of(now),
        {==}, calm,
        %is_old : L.Replaced(_, Some{opened()}, M.inside(L.last(history, 1n), 3n), L.meddled(history, 1n, 3n), M.kept_of(now));
        replaced)
    case Inr{Inr{none}}:
      none

def uncopied(claim: Law1(), +history: List<&2, M.Step>, -file: M.Manifest,
    shown: {L.showed(M.Go{1n, 101n}, history) == M.Saved{3n, M.Version{3n, file}} : M.Screen},
    is_old: {M.inside(M.run(history), 3n) == Some{damaged()} : Maybe<&2, M.Version>},
    calm: {L.meddled(history, 1n, 3n) == False{} : Bool},
    no: {holds(M.Damaged{7n}, M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history), 3n))) == False{} : Bool},
    goals: {L.goals(L.press(history, 1n), 1n) == [L.Goal{3n, Some{damaged()}}, L.Goal{1n, Some{opened()}}] : List<&2, L.Goal>}) ->
    Empty:
  uncopied_goal(history, M.folder(M.run(M.Go{1n, 101n} <> history), 3n), is_old, calm, no,
    %goals : L.MetOne(_, history, 1n, 3n, 3n, M.folder(M.run(M.Go{1n, 101n} <> history), 3n));
    met(history, 1n, 3n, 3n, file, M.folder(M.run(M.Go{1n, 101n} <> history), 3n),
      saved(claim, history, 1n, 101n, 3n, 3n, file, shown)))

# LAW 2. An editor that isn't saving and is left alone never says Saved.

def is_saved(screen: M.Screen) -> Bool:
  match screen:
    case M.Saved{_, _}:
      True{}
    case _:
      False{}

def not_saved(+screen: M.Screen, -path: Nat, no: {is_saved(screen) == False{} : Bool},
    says: Exists(M.Version, version => {screen == M.Saved{path, version} : M.Screen})) -> Empty:
  (version, same) = says
  F.clash(is_saved(screen), no, %Equal.sym(M.Screen, screen, M.Saved{path, version}, same) : F.True_(is_saved(_)); {==})

def says(-history: List<&2, M.Step>, -e: Nat, -path: Nat, -work: Maybe<&2, M.Content>, went: L.Went(history, e, path, work)) ->
    Exists(M.Version, version => {L.screen(history, e) == M.Saved{path, version} : M.Screen}):
  (version, rest) = went
  (says, _) = rest
  (version, says)

# An idle editor stays idle, and its screen stays as it is.
def Idle(-history: List<&2, M.Step>, -e: Nat, -held: M.Held) -> Data:
  {M.editor(M.run(history), e) == M.Editor{Some{held}, M.Idle{}} : M.Editor}

def Stopped(-history: List<&2, M.Step>, -e: Nat) -> Data:
  {is_saved(L.screen(history, e)) == False{} : Bool}

def idle_step(-history: List<&2, M.Step>, +e: Nat, -id: Nat, -held: M.Held, idle: Idle(history, e, held)) ->
    Idle(M.Go{e, id} <> history, e, held):
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{Some{held}, M.Idle{}}, idle) :
    {M.editor(M.changed(M.run(history), e, M.go(M.run(history), e, id, _)), e) == M.Editor{Some{held}, M.Idle{}} : M.Editor}
  %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) :
    {Bool.pick(M.Editor, _, M.Editor{Some{held}, M.Idle{}}, M.editor(M.run(history), e)) == M.Editor{Some{held}, M.Idle{}} : M.Editor}
  {==}

def stopped_step(-history: List<&2, M.Step>, +e: Nat, -id: Nat, -held: M.Held, idle: Idle(history, e, held),
    stopped: Stopped(history, e)) -> Stopped(M.Go{e, id} <> history, e):
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{Some{held}, M.Idle{}}, idle) :
    {is_saved(Bool.pick(M.Screen, Bool.and(Nat.is_eq(e, e), L.is_new(M.screen_of(M.go(M.run(history), e, id, _)))),
      M.screen_of(M.go(M.run(history), e, id, _)), L.screen(history, e))) == False{} : Bool}
  %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) :
    {is_saved(Bool.pick(M.Screen, Bool.and(_, False{}), M.Same{}, L.screen(history, e))) == False{} : Bool}
  stopped

def idle_on(n: Nat, -history: List<&2, M.Step>, +e: Nat, -id: Nat, -held: M.Held, idle: Idle(history, e, held)) ->
    Idle(L.goes_on(n, e, id, history), e, held):
  match n:
    case 0n:
      idle
    case 1n+p:
      idle_step(L.goes_on(p, e, id, history), e, id, held, idle_on(p, history, e, id, held, idle))

def stopped_on(+n: Nat, -history: List<&2, M.Step>, +e: Nat, -id: Nat, -held: M.Held, +idle: Idle(history, e, held),
    stopped: Stopped(history, e)) -> Stopped(L.goes_on(n, e, id, history), e):
  match n:
    case 0n:
      stopped
    case 1n+p:
      stopped_step(L.goes_on(p, e, id, history), e, id, held, idle_on(p, history, e, id, held, idle),
        stopped_on(p, history, e, id, held, idle, stopped))

def never_saves_after(+n: Nat, +history: List<&2, M.Step>, -held: M.Held, +e: Nat, +id: Nat, -path: Nat,
    -work: Maybe<&2, M.Content>, idle: Idle(history, e, held), stopped: Stopped(history, e),
    went: L.Went(L.goes_on(n, e, id, history), e, path, work)) -> Empty:
  not_saved(L.screen(L.goes_on(n, e, id, history), e), path, stopped_on(n, history, e, id, held, idle, stopped),
    says(L.goes_on(n, e, id, history), e, path, work, went))

def never_saves(+history: List<&2, M.Step>, -held: M.Held, -path: Nat, +id: Nat, -work: Maybe<&2, M.Content>,
    idle: Idle(history, 1n, held), stopped: Stopped(history, 1n),
    claim: Exists(Nat, n => L.Went(L.goes_on(n, 1n, id, history), 1n, path, work))) -> Empty:
  (+n, went) = claim
  never_saves_after(n, history, held, 1n, id, path, work, idle, stopped, went)

def goes_later(n: Nat, -e: Nat, -id: Nat, -history: List<&2, M.Step>) ->
    {L.goes_on(n, e, id, M.Go{e, id} <> history) == L.goes_on(1n+n, e, id, history) : List<&2, M.Step>}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(List<&2, M.Step>, List<&2, M.Step>, x => M.Go{e, id} <> x,
        L.goes_on(p, e, id, M.Go{e, id} <> history), L.goes_on(1n+p, e, id, history), goes_later(p, e, id, history))

def twice_later(+n: Nat, -e: Nat, -id: Nat, -history: List<&2, M.Step>, -path: Nat, -work: Maybe<&2, M.Content>,
    went: L.Went(L.goes_on(2n+n, e, id, history), e, path, work)) ->
    L.Went(L.goes_on(n, e, id, L.goes_on(2n, e, id, history)), e, path, work):
  %Equal.sym(List<&2, M.Step>, L.goes_on(n, e, id, L.goes_on(2n, e, id, history)),
      L.goes_on(1n+n, e, id, L.goes_on(1n, e, id, history)), goes_later(n, e, id, L.goes_on(1n, e, id, history))) :
    L.Went(_, e, path, work)
  %Equal.sym(List<&2, M.Step>, L.goes_on(1n+n, e, id, L.goes_on(1n, e, id, history)),
      L.goes_on(2n+n, e, id, history), goes_later(1n+n, e, id, history)) :
    L.Went(_, e, path, work)
  went

# Nobody is saving where no step showed that it was.
def no_saving(history: List<&2, M.Step>) -> Bool:
  match history:
    case Nil{}:
      True{}
    case Con{+step, +before}:
      Bool.and(Bool.not(L.saving(L.showed(step, before))), no_saving(before))

def pick_quiet(acted: Bool, -new: M.Screen, -earlier: M.Screen, a: {L.saving(new) == False{} : Bool},
    b: {L.saving(earlier) == False{} : Bool}) -> {L.saving(Bool.pick(M.Screen, acted, new, earlier)) == False{} : Bool}:
  match acted:
    case True{}:
      a
    case False{}:
      b

def quiet(history: List<&2, M.Step>, +x: Nat, +ok: F.True_(no_saving(history))) -> {L.saving(L.screen(history, x)) == False{} : Bool}:
  match history:
    case Nil{}:
      {==}
    case Con{+step, +before}:
      pick_quiet(L.acted(step, before, x), L.showed(step, before), L.screen(before, x),
        not_true(L.saving(L.showed(step, before)),
          F.first(Bool.not(L.saving(L.showed(step, before))), no_saving(before), ok)),
        quiet(before, x, F.second(Bool.not(L.saving(L.showed(step, before))), no_saving(before), ok)))

# Nor after a crash of editor `y`, where no other editor's step showed that it was saving.
def others_quiet(history: List<&2, M.Step>, +y: Nat) -> Bool:
  match history:
    case Nil{}:
      True{}
    case Con{+step, +before}:
      Bool.and(Bool.or(L.is_them(L.who(step), y), Bool.not(L.saving(L.showed(step, before)))), others_quiet(before, y))

def not_them(who: Maybe<&2, Nat>, +y: Nat, -x: Nat, yes: F.True_(L.is_them(who, y)), differ: {Nat.is_eq(y, x) == False{} : Bool}) ->
    {L.is_them(who, x) == False{} : Bool}:
  match who:
    case None{}:
      {==}
    case Some{+z}:
      %Equal.sym(Nat, z, y, F.eq_true(z, y, yes)) : {Nat.is_eq(_, x) == False{} : Bool}
      differ

def step_quiet(theirs: Bool, +step: M.Step, +before: List<&2, M.Step>, +y: Nat, +x: Nat,
    is_theirs: {L.is_them(L.who(step), y) == theirs : Bool}, differ: {Nat.is_eq(y, x) == False{} : Bool},
    ok: F.True_(Bool.or(theirs, Bool.not(L.saving(L.showed(step, before))))),
    earlier: {L.saving(L.screen(before, x)) == False{} : Bool}) ->
    {L.saving(Bool.pick(M.Screen, L.acted(step, before, x), L.showed(step, before), L.screen(before, x))) == False{} : Bool}:
  match theirs:
    case True{}:
      %Equal.sym(Bool, L.is_them(L.who(step), x), False{}, not_them(L.who(step), y, x, is_theirs, differ)) :
        {L.saving(Bool.pick(M.Screen, Bool.and(_, L.is_new(L.showed(step, before))), L.showed(step, before), L.screen(before, x))) == False{} : Bool}
      earlier
    case False{}:
      pick_quiet(L.acted(step, before, x), L.showed(step, before), L.screen(before, x),
        not_true(L.saving(L.showed(step, before)), ok), earlier)

def quiet_else(history: List<&2, M.Step>, +y: Nat, +x: Nat, +differ: {Nat.is_eq(y, x) == False{} : Bool},
    +ok: F.True_(others_quiet(history, y))) -> {L.saving(L.screen(history, x)) == False{} : Bool}:
  match history:
    case Nil{}:
      {==}
    case Con{+step, +before}:
      step_quiet(L.is_them(L.who(step), y), step, before, y, x, {==}, differ,
        F.first(Bool.or(L.is_them(L.who(step), y), Bool.not(L.saving(L.showed(step, before)))), others_quiet(before, y), ok),
        quiet_else(before, y, x, differ,
          F.second(Bool.or(L.is_them(L.who(step), y), Bool.not(L.saving(L.showed(step, before)))), others_quiet(before, y), ok)))

def crash_shows(-w: M.World, ed: M.Editor) -> {M.screen_of(M.crash(w, ed)) == M.Gone{} : M.Screen}:
  match ed:
    case M.Editor{_, _}:
      {==}

def quiet_at(same: Bool, +before: List<&2, M.Step>, +y: Nat, +x: Nat, +is_same: {Nat.is_eq(y, x) == same : Bool},
    ok: F.True_(others_quiet(before, y))) ->
    {L.saving(Bool.pick(M.Screen, same, M.Gone{}, L.screen(before, x))) == False{} : Bool}:
  match same:
    case True{}:
      {==}
    case False{}:
      quiet_else(before, y, x, is_same, ok)

def and_quiet(same: Bool, -earlier: M.Screen,
    ok: {L.saving(Bool.pick(M.Screen, same, M.Gone{}, earlier)) == False{} : Bool}) ->
    {L.saving(Bool.pick(M.Screen, Bool.and(same, True{}), M.Gone{}, earlier)) == False{} : Bool}:
  match same:
    case True{}:
      ok
    case False{}:
      ok

def quiet_after(+before: List<&2, M.Step>, +y: Nat, +x: Nat, ok: F.True_(others_quiet(before, y))) ->
    {L.saving(L.screen(M.Crash{y} <> before, x)) == False{} : Bool}:
  %Equal.sym(M.Screen, M.screen_of(M.crash(M.run(before), M.editor(M.run(before), y))), M.Gone{},
      crash_shows(M.run(before), M.editor(M.run(before), y))) :
    {L.saving(Bool.pick(M.Screen, Bool.and(Nat.is_eq(y, x), L.is_new(_)), _, L.screen(before, x))) == False{} : Bool}
  and_quiet(Nat.is_eq(y, x), L.screen(before, x), quiet_at(Nat.is_eq(y, x), before, y, x, {==}, ok))
