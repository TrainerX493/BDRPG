import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./steps.bend as S
import ./hands.bend as H

# P.Fits holds for every editor after every history.

def Good(history: List<&2, M.Step>, +e: Nat) -> Type:
  P.Fits(M.editor(M.run(history), e), L.project(history, e), L.screen(history, e), L.press(history, e),
    M.run(history), e, L.last(history, e), x => L.meddled(history, e, x))

# The same after a step of editor `x` with this effect. `mine` says whether `x` is `e`.
def Next(effect: M.Effect, mine: Bool, -step: M.Step, -before: List<&2, M.Step>, w: M.World, -x: Nat, +e: Nat,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool) -> Type:
  match effect:
    case M.Effect{ed, disk, new}:
      P.Fits(Bool.pick(M.Editor, mine, ed, M.editor(w, e)),
        L.project.newer(Bool.and(mine, L.is_new(new)), new, project),
        Bool.pick(M.Screen, Bool.and(mine, L.is_new(new)), new, screen),
        L.press.newer(Bool.and(mine, L.is_new(new)), step, before, press),
        M.changed(w, x, M.Effect{ed, disk, new}), e,
        Bool.pick(M.World, Bool.and(mine, L.is_new(new)), M.changed(w, x, M.Effect{ed, disk, new}), last),
        y => Bool.pick(Bool, Bool.and(mine, L.is_new(new)), False{}, meddled(y)))

# What `Good` says after that step.
def Form(+effect: M.Effect, -step: M.Step, -before: List<&2, M.Step>, w: M.World, x: Nat, +e: Nat,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool) -> Type:
  P.Fits(M.editor(M.changed(w, x, effect), e),
    L.project.newer(Bool.and(Nat.is_eq(x, e), L.is_new(M.screen_of(effect))), M.screen_of(effect), project),
    Bool.pick(M.Screen, Bool.and(Nat.is_eq(x, e), L.is_new(M.screen_of(effect))), M.screen_of(effect), screen),
    L.press.newer(Bool.and(Nat.is_eq(x, e), L.is_new(M.screen_of(effect))), step, before, press),
    M.changed(w, x, effect), e,
    Bool.pick(M.World, Bool.and(Nat.is_eq(x, e), L.is_new(M.screen_of(effect))), M.changed(w, x, effect), last),
    y => Bool.pick(Bool, Bool.and(Nat.is_eq(x, e), L.is_new(M.screen_of(effect))), False{}, meddled(y)))

def form(effect: M.Effect, -step: M.Step, -before: List<&2, M.Step>, -w: M.World, -x: Nat, -e: Nat,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool,
    ok: Next(effect, Nat.is_eq(x, e), step, before, w, x, e, project, screen, press, last, meddled)) ->
    Form(effect, step, before, w, x, e, project, screen, press, last, meddled):
  match effect:
    case M.Effect{_, _, _}:
      ok

def own(effect: M.Effect, -step: M.Step, -before: List<&2, M.Step>, -w: M.World, +e: Nat,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool,
    ok: P.After(P.Now{w, e, step, before, screen, press, last, meddled}, project, effect)) ->
    Form(effect, step, before, w, e, e, project, screen, press, last, meddled):
  match effect:
    case M.Effect{+ed, +disk, +new}:
      form(M.Effect{ed, disk, new}, step, before, w, e, e, project, screen, press, last, meddled,
        %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) :
          Next(M.Effect{ed, disk, new}, _, step, before, w, e, e, project, screen, press, last, meddled);
        ok)

# A step of somebody else. The folder that editor `e` works in keeps its lock and its copies,
# and either keeps its file or an outside program rewrote it.
def Kindly(-old: M.Folder, -new: M.Folder, -m: Bool, -m2: Bool) -> Data:
  P.Both({M.lock_of(new) == M.lock_of(old) : Maybe<&2, Nat>},
    P.Both({M.kept_of(new) == M.kept_of(old) : List<&2, M.Content>},
      P.One(P.Both({M.file_of(new) == M.file_of(old) : Maybe<&2, M.Manifest>}, {m2 == m : Bool}),
        {m2 == True{} : Bool})))

def Moved(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat) -> Data:
  Kindly(M.folder(w, f), M.folder(w2, f), meddled(f), meddled2(f))

def held_still(-w: M.World, -w2: M.World, -f: Nat, -e: Nat,
    same: {M.lock_of(M.folder(w2, f)) == M.lock_of(M.folder(w, f)) : Maybe<&2, Nat>}, hold: P.Holding(w, f, e)) ->
    P.Holding(w2, f, e):
  Equal.trans(Maybe<&2, Nat>, M.lock_of(M.folder(w2, f)), M.lock_of(M.folder(w, f)), Some{e}, same, hold)

def kept_still(version: Maybe<&2, M.Version>, -a: List<&2, M.Content>, -b: List<&2, M.Content>,
    same: {b == a : List<&2, M.Content>}, kept: P.Kept(version, a)) -> P.Kept(version, b):
  %Equal.sym(List<&2, M.Content>, b, a, same) : P.Kept(version, _)
  kept

def now_still(-a: Maybe<&2, M.Manifest>, -b: Maybe<&2, M.Manifest>, -f: Nat, -version: Maybe<&2, M.Version>,
    -m: Bool, -m2: Bool, file: {b == a : Maybe<&2, M.Manifest>}, same: {m2 == m : Bool},
    now: Or({M.version_in(f, a) == version : Maybe<&2, M.Version>}, {m == True{} : Bool})) ->
    Or({M.version_in(f, b) == version : Maybe<&2, M.Version>}, {m2 == True{} : Bool}):
  match now:
    case Inl{there}:
      Inl{Equal.trans(Maybe<&2, M.Version>, M.version_in(f, b), M.version_in(f, a), version,
        Equal.cong(Maybe<&2, M.Manifest>, Maybe<&2, M.Version>, x => M.version_in(f, x), b, a, file), there)}
    case Inr{yes}:
      Inr{Equal.trans(Bool, m2, m, True{}, same, yes)}

def looked_still(job: M.Job, -f: Nat, -w: M.World, -w2: M.World, -last: M.World, -meddled: @x: Nat -> Bool,
    -meddled2: @x: Nat -> Bool, moved: P.One(P.Both({M.file_of(M.folder(w2, f)) == M.file_of(M.folder(w, f)) : Maybe<&2, M.Manifest>},
          {meddled2(f) == meddled(f) : Bool}), {meddled2(f) == True{} : Bool}),
    looked: P.Looked(job, f, w, last, meddled)) -> P.Looked(job, f, w2, last, meddled2):
  match job moved:
    case M.Job{_, _, _, _} Inr{yes}:
      (at, rest) = looked
      (found, _) = rest
      (at, (found, Inr{yes}))
    case M.Job{_, _, +version, _} Inl{(file, same)}:
      (at, rest) = looked
      (found, now) = rest
      (at, (found, now_still(M.file_of(M.folder(w, f)), M.file_of(M.folder(w2, f)), f, version, meddled(f),
        meddled2(f), file, same, now)))

def SameLock(-w: M.World, -w2: M.World, -f: Nat) -> Data:
  {M.lock_of(M.folder(w2, f)) == M.lock_of(M.folder(w, f)) : Maybe<&2, Nat>}

def SameKept(-w: M.World, -w2: M.World, -f: Nat) -> Data:
  {M.kept_of(M.folder(w2, f)) == M.kept_of(M.folder(w, f)) : List<&2, M.Content>}

def SameFile(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat) -> Data:
  P.One(P.Both({M.file_of(M.folder(w2, f)) == M.file_of(M.folder(w, f)) : Maybe<&2, M.Manifest>},
    {meddled2(f) == meddled(f) : Bool}), {meddled2(f) == True{} : Bool})

def carry_hold(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat,
    -e: Nat, moved: Moved(w, w2, meddled, meddled2, f), hold: P.Holding(w, f, e)) -> P.Holding(w2, f, e):
  (lock, _) = moved
  held_still(w, w2, f, e, lock, hold)

def carry_kept(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat,
    version: Maybe<&2, M.Version>, moved: Moved(w, w2, meddled, meddled2, f),
    kept: P.Kept(version, M.kept_of(M.folder(w, f)))) -> P.Kept(version, M.kept_of(M.folder(w2, f))):
  (_, rest) = moved
  (same, _) = rest
  kept_still(version, M.kept_of(M.folder(w, f)), M.kept_of(M.folder(w2, f)), same, kept)

def carry_looked(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat,
    -last: M.World, job: M.Job, moved: Moved(w, w2, meddled, meddled2, f),
    looked: P.Looked(job, f, w, last, meddled)) -> P.Looked(job, f, w2, last, meddled2):
  (_, rest) = moved
  (_, file) = rest
  looked_still(job, f, w, w2, last, meddled, meddled2, file, looked)

# What the phases with a lock know, carried over.
def carry_two(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat,
    -e: Nat, version: Maybe<&2, M.Version>, +moved: Moved(w, w2, meddled, meddled2, f), hold: P.Holding(w, f, e),
    kept: P.Kept(version, M.kept_of(M.folder(w, f)))) ->
    Pair(P.Holding(w2, f, e), P.Kept(version, M.kept_of(M.folder(w2, f)))):
  (carry_hold(w, w2, meddled, meddled2, f, e, moved, hold),
    carry_kept(w, w2, meddled, meddled2, f, version, moved, kept))

def carry_three(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -f: Nat,
    -e: Nat, -last: M.World, +job: M.Job, +moved: Moved(w, w2, meddled, meddled2, f), hold: P.Holding(w, f, e),
    kept: P.Kept(P.version_of(job), M.kept_of(M.folder(w, f))), looked: P.Looked(job, f, w, last, meddled)) ->
    Pair(P.Holding(w2, f, e), Pair(P.Kept(P.version_of(job), M.kept_of(M.folder(w2, f))),
      P.Looked(job, f, w2, last, meddled2))):
  (carry_hold(w, w2, meddled, meddled2, f, e, moved, hold),
    (carry_kept(w, w2, meddled, meddled2, f, P.version_of(job), moved, kept),
      carry_looked(w, w2, meddled, meddled2, f, last, job, moved, looked)))

# `moved` is asked only about the folder that this editor has locked.
def Still(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, -e: Nat) -> Type:
  @f: Nat -> P.Holding(w, f, e) -> Moved(w, w2, meddled, meddled2, f)

def carry_1(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, f: Nat, -e: Nat,
    moved: Still(w, w2, meddled, meddled2, e), +hold: P.Holding(w, f, e)) -> P.Holding(w2, f, e):
  carry_hold(w, w2, meddled, meddled2, f, e, moved(f, hold), hold)

def carry_2(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, f: Nat,
    -e: Nat, version: Maybe<&2, M.Version>, moved: Still(w, w2, meddled, meddled2, e), +hold: P.Holding(w, f, e),
    kept: P.Kept(version, M.kept_of(M.folder(w, f)))) ->
    Pair(P.Holding(w2, f, e), P.Kept(version, M.kept_of(M.folder(w2, f)))):
  carry_two(w, w2, meddled, meddled2, f, e, version, moved(f, hold), hold, kept)

def carry_3(-w: M.World, -w2: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool, f: Nat,
    -e: Nat, -last: M.World, job: M.Job, moved: Still(w, w2, meddled, meddled2, e), +hold: P.Holding(w, f, e),
    kept: P.Kept(P.version_of(job), M.kept_of(M.folder(w, f))), looked: P.Looked(job, f, w, last, meddled)) ->
    Pair(P.Holding(w2, f, e), Pair(P.Kept(P.version_of(job), M.kept_of(M.folder(w2, f))),
      P.Looked(job, f, w2, last, meddled2))):
  carry_three(w, w2, meddled, meddled2, f, e, last, job, moved(f, hold), hold, kept, looked)

def carry(phase: M.Phase, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -w: M.World, -w2: M.World, -e: Nat, -last: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool,
    moved: Still(w, w2, meddled, meddled2, e),
    ok: P.PhaseOk(phase, project, screen, press, w, e, last, meddled)) ->
    P.PhaseOk(phase, project, screen, press, w2, e, last, meddled2):
  match phase:
    case M.Idle{}:
      ok
    case M.Asking{_, _}:
      ok
    case M.Looking{_}:
      ok
    case M.Placing{_}:
      ok
    case M.Entering{_}:
      ok
    case M.Locking{_, _}:
      ok
    case M.Checking{_, f}:
      (shows, rest) = ok
      (allowed, hold) = rest
      (shows, (allowed, carry_1(w, w2, meddled, meddled2, f, e, moved, hold)))
    case M.Staging{_, f}:
      (shows, rest) = ok
      (allowed, hold) = rest
      (shows, (allowed, carry_1(w, w2, meddled, meddled2, f, e, moved, hold)))
    case M.Rechecking{job, f}:
      (shows, rest) = ok
      (allowed, rest2) = rest
      (hold, kept) = rest2
      (shows, (allowed, carry_2(w, w2, meddled, meddled2, f, e, P.version_of(job), moved, hold, kept)))
    case M.Renaming{job, f}:
      (shows, rest) = ok
      (allowed, rest2) = rest
      (hold, rest3) = rest2
      (kept, looked) = rest3
      (shows, (allowed, carry_3(w, w2, meddled, meddled2, f, e, last, job, moved, hold, kept, looked)))

def some_only(m: Maybe<&2, Nat>) -> Type:
  match m:
    case None{}:
      Unit
    case Some{_}:
      Empty

def not_some(-x: Nat, h: {None{} == Some{x} : Maybe<&2, Nat>}) -> Empty:
  %h : some_only(_)
  Unit{}

def value(m: Maybe<&2, Nat>) -> Nat:
  match m:
    case None{}:
      0n
    case Some{x}:
      x

# Two editors can't hold one lock.
def one_holder(x: Nat, +e: Nat, -lock: Maybe<&2, Nat>, differ: {Nat.is_eq(x, e) == False{} : Bool},
    a: {lock == Some{x} : Maybe<&2, Nat>}, b: {lock == Some{e} : Maybe<&2, Nat>}) -> Empty:
  F.clash(Nat.is_eq(x, e), differ,
    %Equal.cong(Maybe<&2, Nat>, Nat, m => value(m), Some{e}, Some{x},
        Equal.trans(Maybe<&2, Nat>, Some{e}, lock, Some{x}, Equal.sym(Maybe<&2, Nat>, lock, Some{e}, b), a)) :
      F.True_(Nat.is_eq(_, e));
    F.eq_refl(e))

# The step of another editor `x` leaves alone a folder that editor `e` has locked.
def apart(same: Bool, +g: Nat, +f: Nat, -now: M.Folder, -w: M.World, x: Nat, +e: Nat, -phase: M.Phase, -m: Bool,
    is_same: {Nat.is_eq(g, f) == same : Bool}, differ: {Nat.is_eq(x, e) == False{} : Bool},
    tame: P.One(P.Both(H.Works(phase, None{}), H.Locked(M.folder(w, g), None{})),
      P.Both(H.Works(phase, Some{g}), H.Locked(M.folder(w, g), Some{x}))),
    hold: P.Holding(w, f, e)) -> Kindly(M.folder(w, f), Bool.pick(M.Folder, same, now, M.folder(w, f)), m, m):
  match same tame:
    case False{} _:
      ({==}, ({==}, Inl{({==}, {==})}))
    case True{} Inl{(_, free)}:
      Empty.absurd(Kindly(M.folder(w, f), now, m, m), not_some(e,
        Equal.trans(Maybe<&2, Nat>, None{}, M.lock_of(M.folder(w, g)), Some{e},
          Equal.sym(Maybe<&2, Nat>, M.lock_of(M.folder(w, g)), None{}, free),
          %Equal.sym(Nat, g, f, F.eq_true(g, f, is_same)) : P.Holding(w, _, e);
          hold)))
    case True{} Inr{(_, theirs)}:
      Empty.absurd(Kindly(M.folder(w, f), now, m, m), one_holder(x, e, M.lock_of(M.folder(w, g)), differ, theirs,
        %Equal.sym(Nat, g, f, F.eq_true(g, f, is_same)) : P.Holding(w, _, e);
        hold))

def others(effect: M.Effect, -w: M.World, x: Nat, +e: Nat, -phase: M.Phase, -meddled: @y: Nat -> Bool, +f: Nat,
    differ: {Nat.is_eq(x, e) == False{} : Bool}, tame: H.Tame(effect, w, x, phase), hold: P.Holding(w, f, e)) ->
    Moved(w, M.changed(w, x, effect), meddled, meddled, f):
  match effect:
    case M.Effect{_, M.Untouched{}, _}:
      ({==}, ({==}, Inl{({==}, {==})}))
    case M.Effect{_, M.Named{_, _}, _}:
      ({==}, ({==}, Inl{({==}, {==})}))
    case M.Effect{_, M.Changed{+g, +now}, _}:
      (before, _) = tame
      apart(Nat.is_eq(g, f), g, f, now, w, x, e, phase, meddled(f), {==}, differ, before, hold)

def fits_still(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -w: M.World, -w2: M.World, -e: Nat, -last: M.World, -meddled: @x: Nat -> Bool, -meddled2: @x: Nat -> Bool,
    moved: Still(w, w2, meddled, meddled2, e), ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    P.Fits(ed, project, screen, press, w2, e, last, meddled2):
  match ed:
    case M.Editor{+open, phase}:
      (same, rest) = ok
      (same, carry(phase, open, screen, press, w, w2, e, last, meddled, meddled2, moved, rest))

def theirs(+effect: M.Effect, -step: M.Step, -before: List<&2, M.Step>, w: M.World, +x: Nat, +e: Nat,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool, -phase: M.Phase, +differ: {Nat.is_eq(x, e) == False{} : Bool},
    tame: H.Tame(effect, w, x, phase),
    ok: P.Fits(M.editor(w, e), project, screen, press, w, e, last, meddled)) ->
    Form(effect, step, before, w, x, e, project, screen, press, last, meddled):
  match effect:
    case M.Effect{+ed, +disk, +new}:
      form(M.Effect{ed, disk, new}, step, before, w, x, e, project, screen, press, last, meddled,
        %Equal.sym(Bool, Nat.is_eq(x, e), False{}, differ) :
          Next(M.Effect{ed, disk, new}, _, step, before, w, x, e, project, screen, press, last, meddled);
        fits_still(M.editor(w, e), project, screen, press, w, M.changed(w, x, M.Effect{ed, disk, new}), e, last,
          meddled, meddled, +f => hold => others(M.Effect{ed, disk, new}, w, x, e, phase, meddled, f, differ, tame, hold),
          ok))

# So does an outside program, but for the project file.
def rewritten(same: Bool, +g: Nat, +f: Nat, -file: Maybe<&2, M.Manifest>, -w: M.World, -m: Bool,
    is_same: {Nat.is_eq(g, f) == same : Bool}) ->
    Kindly(M.folder(w, f), Bool.pick(M.Folder, same,
      M.Folder{file, M.lock_of(M.folder(w, g)), M.kept_of(M.folder(w, g))}, M.folder(w, f)), m, Bool.or(same, m)):
  match same:
    case False{}:
      ({==}, ({==}, Inl{({==}, {==})}))
    case True{}:
      %F.eq_true(g, f, is_same) : Kindly(M.folder(w, _),
        M.Folder{file, M.lock_of(M.folder(w, g)), M.kept_of(M.folder(w, g))}, m, True{})
      ({==}, ({==}, Inr{{==}}))

# One step of each kind, from what holds before it.

def go_own(+w: M.World, +e: Nat, -id: Nat, ed: M.Editor, -before: List<&2, M.Step>,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool, ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    P.After(P.Now{w, e, M.Go{e, id}, before, screen, press, last, meddled}, project, M.go(w, e, id, ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (same, rest) = ok
      %same : P.After(P.Now{w, e, M.Go{e, id}, before, screen, press, last, meddled}, _,
        M.go(w, e, id, M.Editor{open, phase}))
      S.go_phase(w, e, id, before, screen, press, last, meddled, open, phase, rest)

def press_own(+w: M.World, +e: Nat, +button: M.Button, ed: M.Editor, -before: List<&2, M.Step>,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool,
    ok: P.Fits(ed, L.project(before, e), L.screen(before, e), press, w, e, last, meddled)) ->
    P.After(P.Now{w, e, M.Choose{e, button}, before, L.screen(before, e), press, last, meddled},
      L.project(before, e), M.press(w, ed, button)):
  match ed:
    case M.Editor{+open, +phase}:
      (+same, rest) = ok
      %same : P.After(P.Now{w, e, M.Choose{e, button}, before, L.screen(before, e), press, last, meddled}, _,
        M.press(w, M.Editor{open, phase}, button))
      S.press_phase(w, e, button, before, press, last, meddled, open, phase, same, rest)

def break_own(-w: M.World, -e: Nat, ed: M.Editor, -before: List<&2, M.Step>,
    -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>, -last: M.World,
    -meddled: @x: Nat -> Bool, ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    P.After(P.Now{w, e, M.Break{e}, before, screen, press, last, meddled}, project, M.break(w, ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (same, rest) = ok
      %same : P.After(P.Now{w, e, M.Break{e}, before, screen, press, last, meddled}, _,
        M.break(w, M.Editor{open, phase}))
      S.break_phase(w, e, before, screen, press, last, meddled, open, phase, rest)

# What each step of an editor does to a folder.

def go_tame(+w: M.World, +e: Nat, -id: Nat, ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool,
    ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    H.Tame(M.go(w, e, id, ed), w, e, H.phase_of(ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      H.go_tame(w, e, id, open, phase, screen, press, last, meddled, rest)

def press_tame(+w: M.World, -e: Nat, +button: M.Button, ed: M.Editor) ->
    H.Tame(M.press(w, ed, button), w, e, H.phase_of(ed)):
  match ed:
    case M.Editor{+open, +phase}:
      H.press_tame(w, e, button, open, phase)

def break_tame(-w: M.World, -e: Nat, ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool,
    ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    H.Tame(M.break(w, ed), w, e, H.phase_of(ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      H.break_tame(w, e, open, phase, screen, press, last, meddled, rest)

def crash_tame(-w: M.World, -e: Nat, ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool,
    ok: P.Fits(ed, project, screen, press, w, e, last, meddled)) ->
    H.Tame(M.crash(w, ed), w, e, H.phase_of(ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      H.let_go_tame(w, e, open, phase, screen, press, last, meddled, None{}, M.Gone{}, {==}, rest)

# The same step in a history, taken by editor `x`, as editor `e` sees it.

def good_go(same: Bool, +x: Nat, +id: Nat, +before: List<&2, M.Step>, +e: Nat,
    +is_same: {Nat.is_eq(x, e) == same : Bool}, mine: Good(before, e), theirs_: Good(before, x)) ->
    Good(M.Go{x, id} <> before, e):
  match same:
    case True{}:
      %Equal.sym(Nat, x, e, F.eq_true(x, e, is_same)) : Good(M.Go{_, id} <> before, e)
      own(M.go(M.run(before), e, id, M.editor(M.run(before), e)), M.Go{e, id}, before, M.run(before), e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y),
        go_own(M.run(before), e, id, M.editor(M.run(before), e), before, L.project(before, e),
          L.screen(before, e), L.press(before, e), L.last(before, e), y => L.meddled(before, e, y), mine))
    case False{}:
      theirs(M.go(M.run(before), x, id, M.editor(M.run(before), x)), M.Go{x, id}, before, M.run(before), x, e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y), H.phase_of(M.editor(M.run(before), x)), is_same,
        go_tame(M.run(before), x, id, M.editor(M.run(before), x), L.project(before, x), L.screen(before, x),
          L.press(before, x), L.last(before, x), y => L.meddled(before, x, y), theirs_), mine)

def good_press(same: Bool, +x: Nat, +button: M.Button, +before: List<&2, M.Step>, +e: Nat,
    +is_same: {Nat.is_eq(x, e) == same : Bool}, mine: Good(before, e), theirs_: Good(before, x)) ->
    Good(M.Choose{x, button} <> before, e):
  match same:
    case True{}:
      %Equal.sym(Nat, x, e, F.eq_true(x, e, is_same)) : Good(M.Choose{_, button} <> before, e)
      own(M.press(M.run(before), M.editor(M.run(before), e), button), M.Choose{e, button}, before, M.run(before), e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y),
        press_own(M.run(before), e, button, M.editor(M.run(before), e), before, L.press(before, e),
          L.last(before, e), y => L.meddled(before, e, y), mine))
    case False{}:
      theirs(M.press(M.run(before), M.editor(M.run(before), x), button), M.Choose{x, button}, before, M.run(before), x, e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y), H.phase_of(M.editor(M.run(before), x)), is_same,
        press_tame(M.run(before), x, button, M.editor(M.run(before), x)), mine)

def good_break(same: Bool, +x: Nat, +before: List<&2, M.Step>, +e: Nat,
    +is_same: {Nat.is_eq(x, e) == same : Bool}, mine: Good(before, e), theirs_: Good(before, x)) ->
    Good(M.Break{x} <> before, e):
  match same:
    case True{}:
      %Equal.sym(Nat, x, e, F.eq_true(x, e, is_same)) : Good(M.Break{_} <> before, e)
      own(M.break(M.run(before), M.editor(M.run(before), e)), M.Break{e}, before, M.run(before), e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y),
        break_own(M.run(before), e, M.editor(M.run(before), e), before, L.project(before, e),
          L.screen(before, e), L.press(before, e), L.last(before, e), y => L.meddled(before, e, y), mine))
    case False{}:
      theirs(M.break(M.run(before), M.editor(M.run(before), x)), M.Break{x}, before, M.run(before), x, e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y), H.phase_of(M.editor(M.run(before), x)), is_same,
        break_tame(M.run(before), x, M.editor(M.run(before), x), L.project(before, x), L.screen(before, x),
          L.press(before, x), L.last(before, x), y => L.meddled(before, x, y), theirs_), mine)

def good_crash(same: Bool, +x: Nat, +before: List<&2, M.Step>, +e: Nat,
    +is_same: {Nat.is_eq(x, e) == same : Bool}, mine: Good(before, e), theirs_: Good(before, x)) ->
    Good(M.Crash{x} <> before, e):
  match same:
    case True{}:
      %Equal.sym(Nat, x, e, F.eq_true(x, e, is_same)) : Good(M.Crash{_} <> before, e)
      own(M.crash(M.run(before), M.editor(M.run(before), e)), M.Crash{e}, before, M.run(before), e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y),
        S.crash_fits(P.Now{M.run(before), e, M.Crash{e}, before, L.screen(before, e), L.press(before, e),
          L.last(before, e), y => L.meddled(before, e, y)}, M.editor(M.run(before), e), L.project(before, e)))
    case False{}:
      theirs(M.crash(M.run(before), M.editor(M.run(before), x)), M.Crash{x}, before, M.run(before), x, e,
        L.project(before, e), L.screen(before, e), L.press(before, e), L.last(before, e),
        y => L.meddled(before, e, y), H.phase_of(M.editor(M.run(before), x)), is_same,
        crash_tame(M.run(before), x, M.editor(M.run(before), x), L.project(before, x), L.screen(before, x),
          L.press(before, x), L.last(before, x), y => L.meddled(before, x, y), theirs_), mine)

def good(history: List<&2, M.Step>, +e: Nat) -> Good(history, e):
  match history:
    case Nil{}:
      ({==}, {==})
    case Con{M.Choose{+x, +button}, +before}:
      good_press(Nat.is_eq(x, e), x, button, before, e, {==}, good(before, e), good(before, x))
    case Con{M.Go{+x, +id}, +before}:
      good_go(Nat.is_eq(x, e), x, id, before, e, {==}, good(before, e), good(before, x))
    case Con{M.Break{+x}, +before}:
      good_break(Nat.is_eq(x, e), x, before, e, {==}, good(before, e), good(before, x))
    case Con{M.Crash{+x}, +before}:
      good_crash(Nat.is_eq(x, e), x, before, e, {==}, good(before, e), good(before, x))
    case Con{M.Rewrite{+g, +file}, +before}:
      fits_still(M.editor(M.run(before), e), L.project(before, e), L.screen(before, e), L.press(before, e),
        M.run(before), M.run(M.Rewrite{g, file} <> before), e, L.last(before, e), y => L.meddled(before, e, y),
        y => L.meddled(M.Rewrite{g, file} <> before, e, y),
        +f => hold => rewritten(Nat.is_eq(g, f), g, f, file, M.run(before), L.meddled(before, e, f), {==}),
        good(before, e))
    case Con{M.Repoint{+path, +place}, +before}:
      fits_still(M.editor(M.run(before), e), L.project(before, e), L.screen(before, e), L.press(before, e),
        M.run(before), M.run(M.Repoint{path, place} <> before), e, L.last(before, e), y => L.meddled(before, e, y),
        y => L.meddled(M.Repoint{path, place} <> before, e, y),
        f => hold => ({==}, ({==}, Inl{({==}, {==})})), good(before, e))
