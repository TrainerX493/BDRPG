import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./locks.bend as H
import ./history.bend as Y

# A lock is held only by an editor that is in the middle of a save in that folder. So no
# lock outlives its save, whether that ends well, fails or crashes.

def some_injective(a: Nat, -b: Nat, h: {Some{a} == Some{b} : Maybe<&2, Nat>}) -> {a == b : Nat}:
  Equal.cong(Maybe<&2, Nat>, Nat, m => Y.value(m), Some{a}, Some{b}, h)

def At(-w: M.World, -f: Nat, -x: Nat) -> Data:
  {M.lock_of(M.folder(w, f)) == Some{x} : Maybe<&2, Nat>}

def Busy(ed: M.Editor, -f: Nat) -> Data:
  H.Works(H.phase_of(ed), Some{f})

# After a step of editor `y` with this effect.
def holder_other(-mine: Bool, -ed: M.Editor, -old: M.Editor, -f: Nat, no: {mine == False{} : Bool}, busy: Busy(old, f)) ->
    Busy(Bool.pick(M.Editor, mine, ed, old), f):
  %Equal.sym(Bool, mine, False{}, no) : Busy(Bool.pick(M.Editor, _, ed, old), f)
  busy

def holder_mine(-mine: Bool, -ed: M.Editor, -old: M.Editor, -f: Nat, yes: F.True_(mine), busy: Busy(ed, f)) ->
    Busy(Bool.pick(M.Editor, mine, ed, old), f):
  %Equal.sym(Bool, mine, True{}, yes) : Busy(Bool.pick(M.Editor, _, ed, old), f)
  busy

# The lock and the editor when the step touches another folder or none.
def holder_calm(mine: Bool, -ed: M.Editor, -w: M.World, +y: Nat, +x: Nat, -f: Nat,
    is_mine: {Nat.is_eq(y, x) == mine : Bool},
    stays: H.Works(H.phase_of(ed), H.works(H.phase_of(M.editor(w, y)))), busy: Busy(M.editor(w, x), f)) ->
    Busy(Bool.pick(M.Editor, mine, ed, M.editor(w, x)), f):
  match mine:
    case False{}:
      busy
    case True{}:
      Equal.trans(Maybe<&2, Nat>, H.works(H.phase_of(ed)), H.works(H.phase_of(M.editor(w, y))), Some{f}, stays,
        %Equal.sym(Nat, y, x, F.eq_true(y, x, is_mine)) : Busy(M.editor(w, _), f);
        busy)

def same_number(-a: Nat, +b: Nat, same: {a == b : Nat}) -> F.True_(Nat.is_eq(a, b)):
  %Equal.sym(Nat, a, b, same) : F.True_(Nat.is_eq(_, b))
  F.eq_refl(b)

def holder_changed(same: Bool, mine: Bool, +g: Nat, +f: Nat, -now: M.Folder, -ed: M.Editor, -w: M.World,
    +y: Nat, +x: Nat, +is_same: {Nat.is_eq(g, f) == same : Bool}, +is_mine: {Nat.is_eq(y, x) == mine : Bool},
    before: P.One(P.Both(H.Works(H.phase_of(M.editor(w, y)), None{}), H.Locked(M.folder(w, g), None{})),
      P.Both(H.Works(H.phase_of(M.editor(w, y)), Some{g}), H.Locked(M.folder(w, g), Some{y}))),
    after: P.One(H.Locked(now, None{}), P.Both(H.Locked(now, Some{y}), H.Works(H.phase_of(ed), Some{g}))),
    lock: {M.lock_of(Bool.pick(M.Folder, same, now, M.folder(w, f))) == Some{x} : Maybe<&2, Nat>},
    busy: At(w, f, x) -> Busy(M.editor(w, x), f)) ->
    Busy(Bool.pick(M.Editor, mine, ed, M.editor(w, x)), f):
  match same mine before after:
    case False{} False{} _ _:
      busy(lock)
    case False{} True{} Inl{(idle, _)} _:
      Empty.absurd(Busy(ed, f), Y.not_some(f,
        Equal.trans(Maybe<&2, Nat>, None{}, H.works(H.phase_of(M.editor(w, y))), Some{f},
          Equal.sym(Maybe<&2, Nat>, H.works(H.phase_of(M.editor(w, y))), None{}, idle),
          %Equal.sym(Nat, y, x, F.eq_true(y, x, is_mine)) : Busy(M.editor(w, _), f);
          busy(lock))))
    case False{} True{} Inr{(there, _)} _:
      Empty.absurd(Busy(ed, f), F.clash(Nat.is_eq(g, f), is_same, same_number(g, f, some_injective(g, f,
        Equal.trans(Maybe<&2, Nat>, Some{g}, H.works(H.phase_of(M.editor(w, y))), Some{f},
          Equal.sym(Maybe<&2, Nat>, H.works(H.phase_of(M.editor(w, y))), Some{g}, there),
          %Equal.sym(Nat, y, x, F.eq_true(y, x, is_mine)) : Busy(M.editor(w, _), f);
          busy(lock))))))
    case True{} +mine _ Inl{free}:
      Empty.absurd(Busy(Bool.pick(M.Editor, mine, ed, M.editor(w, x)), f), Y.not_some(x,
        Equal.trans(Maybe<&2, Nat>, None{}, M.lock_of(now), Some{x},
          Equal.sym(Maybe<&2, Nat>, M.lock_of(now), None{}, free), lock)))
    case True{} True{} _ Inr{(_, there)}:
      %F.eq_true(g, f, is_same) : Busy(ed, _)
      there
    case True{} False{} _ Inr{(theirs, _)}:
      Empty.absurd(Busy(M.editor(w, x), f), F.clash(Nat.is_eq(y, x), is_mine, same_number(y, x,
        some_injective(y, x, Equal.trans(Maybe<&2, Nat>, Some{y}, M.lock_of(now), Some{x},
          Equal.sym(Maybe<&2, Nat>, M.lock_of(now), Some{y}, theirs), lock)))))

def holder_step(effect: M.Effect, -w: M.World, +y: Nat, +x: Nat, +f: Nat,
    tame: H.Tame(effect, w, y, H.phase_of(M.editor(w, y))), lock: At(M.changed(w, y, effect), f, x),
    busy: At(w, f, x) -> Busy(M.editor(w, x), f)) -> Busy(M.editor(M.changed(w, y, effect), x), f):
  match effect:
    case M.Effect{+ed, M.Untouched{}, _}:
      (stays, _) = tame
      holder_calm(Nat.is_eq(y, x), ed, w, y, x, f, {==}, stays, busy(lock))
    case M.Effect{+ed, M.Named{_, _}, _}:
      (stays, _) = tame
      holder_calm(Nat.is_eq(y, x), ed, w, y, x, f, {==}, stays, busy(lock))
    case M.Effect{+ed, M.Changed{+g, +now}, _}:
      (before, rest) = tame
      (after, _) = rest
      holder_changed(Nat.is_eq(g, f), Nat.is_eq(y, x), g, f, now, ed, w, y, x, {==}, {==}, before, after, lock, busy)

def rewritten_lock(same: Bool, +g: Nat, +f: Nat, -file: Maybe<&2, M.Manifest>, -w: M.World, -x: Nat,
    is_same: {Nat.is_eq(g, f) == same : Bool},
    lock: {M.lock_of(Bool.pick(M.Folder, same, M.Folder{file, M.lock_of(M.folder(w, g)), M.kept_of(M.folder(w, g))},
      M.folder(w, f))) == Some{x} : Maybe<&2, Nat>}) -> At(w, f, x):
  match same:
    case False{}:
      lock
    case True{}:
      %F.eq_true(g, f, is_same) : At(w, _, x)
      lock

def blank_lock(-x: Nat, -f: Nat, lock: At(M.run(Nil{}), f, x)) -> Empty:
  Y.not_some(x, lock)

def holder(history: List<&2, M.Step>, +f: Nat, +x: Nat, lock: At(M.run(history), f, x)) ->
    Busy(M.editor(M.run(history), x), f):
  match history:
    case Nil{}:
      Empty.absurd(Busy(M.editor(M.run(Nil{}), x), f), blank_lock(x, f, lock))
    case Con{M.Choose{+y, +button}, +before}:
      +w = {M.run(before) : M.World}
      holder_step(M.press(w, M.editor(w, y), button), w, y, x, f, Y.press_tame(w, y, button, M.editor(w, y)), lock,
        h => holder(before, f, x, h))
    case Con{M.Go{+y, +id}, +before}:
      +w = {M.run(before) : M.World}
      holder_step(M.go(w, y, id, M.editor(w, y)), w, y, x, f,
        Y.go_tame(w, y, id, M.editor(w, y), L.project(before, y), L.screen(before, y), L.press(before, y),
          L.since(before, y), L.last(before, y), z => L.slipped(before, y, z), Y.good(before, y)), lock, h => holder(before, f, x, h))
    case Con{M.Break{+y}, +before}:
      +w = {M.run(before) : M.World}
      holder_step(M.break(w, M.editor(w, y)), w, y, x, f,
        Y.break_tame(w, y, M.editor(w, y), L.project(before, y), L.screen(before, y), L.press(before, y),
          L.since(before, y), L.last(before, y), z => L.slipped(before, y, z), Y.good(before, y)), lock, h => holder(before, f, x, h))
    case Con{M.Crash{+y}, +before}:
      +w = {M.run(before) : M.World}
      holder_step(M.crash(w, M.editor(w, y)), w, y, x, f,
        Y.crash_tame(w, y, M.editor(w, y), L.project(before, y), L.screen(before, y), L.press(before, y),
          L.since(before, y), L.last(before, y), z => L.slipped(before, y, z), Y.good(before, y)), lock, h => holder(before, f, x, h))
    case Con{M.Rewrite{+g, +file}, +before}:
      holder(before, f, x, rewritten_lock(Nat.is_eq(g, f), g, f, file, M.run(before), x, {==}, lock))
    case Con{M.Repoint{_, _}, +before}:
      holder(before, f, x, lock)

# An editor that has a lock shows that it is saving.
def saving_true(-screen: M.Screen, same: {screen == M.Saving{} : M.Screen}) -> F.True_(P.saving(screen)):
  %Equal.sym(M.Screen, screen, M.Saving{}, same) : F.True_(P.saving(_))
  {==}

def busy_saves(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool, -f: Nat,
    busy: Busy(ed, f), ok: P.Fits(ed, project, screen, press, moments, w, e, last, slipped)) -> F.True_(P.saving(screen)):
  match ed:
    case M.Editor{_, M.Idle{}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Asking{_, _}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Looking{_}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Placing{_}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Entering{_}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Locking{_, _}}:
      Empty.absurd(F.True_(P.saving(screen)), Y.not_some(f, busy))
    case M.Editor{_, M.Checking{_, _}}:
      (_, rest) = ok
      (shows, _) = rest
      saving_true(screen, shows)
    case M.Editor{_, M.Staging{_, _}}:
      (_, rest) = ok
      (shows, _) = rest
      saving_true(screen, shows)
    case M.Editor{_, M.Rechecking{_, _}}:
      (_, rest) = ok
      (shows, _) = rest
      saving_true(screen, shows)
    case M.Editor{_, M.Renaming{_, _}}:
      (_, rest) = ok
      (shows, _) = rest
      saving_true(screen, shows)

# An editor that no button has begun a save in is idle, or shows a question.
def Rests(phase: M.Phase) -> Type:
  match phase:
    case M.Idle{}:
      Unit
    case M.Asking{_, _}:
      Unit
    case _:
      Empty

def No_press(-press: Maybe<&2, L.Press>) -> Data:
  {press == None{} : Maybe<&2, L.Press>}

def no_job(job: M.Job, -project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -e: Nat,
    ok: P.JobOk(job, project, press, moments, e), none: No_press(press)) -> Empty:
  match job:
    case M.Job{_, +path, +version, _}:
      (among, _) = ok
      %none : P.Among(L.Goal{path, version}, L.goals(_, moments, e))
      among

def no_home(project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat, -path: Nat,
    ok: P.HomeOk(project, press, e, path), none: No_press(press)) -> Empty:
  match project:
    case None{}:
      ok
    case Some{+held}:
      P.not_chosen(Empty, P.Choice{Some{held}, path},
        %none : {P.chosen(_, e) == Some{P.Choice{Some{held}, path}} : Maybe<&2, P.Choice>};
        ok)

def rests(phase: M.Phase, project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.PhaseOk(phase, project, screen, press, moments, w, e, last, slipped), none: No_press(press)) -> Rests(phase):
  match phase:
    case M.Idle{}:
      Unit{}
    case M.Asking{_, _}:
      Unit{}
    case M.Looking{+path}:
      (_, chose) = ok
      no_home(project, press, e, path, chose, none)
    case M.Placing{+job}:
      (_, (allowed, _)) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Entering{+job}:
      (_, allowed) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Locking{+job, _}:
      (_, allowed) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Checking{+job, _}:
      (_, (allowed, _)) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Staging{+job, _}:
      (_, (allowed, _)) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Rechecking{+job, _}:
      (_, (allowed, _)) = ok
      no_job(job, project, press, moments, e, allowed, none)
    case M.Renaming{+job, _}:
      (_, (allowed, _)) = ok
      no_job(job, project, press, moments, e, allowed, none)

# So one that has a lock is in a save that a button began.
def busy_rests(-f: Nat, phase: M.Phase, busy: H.Works(phase, Some{f}), rests: Rests(phase)) -> Empty:
  match phase:
    case M.Idle{}:
      Y.not_some(f, busy)
    case M.Asking{_, _}:
      Y.not_some(f, busy)
    case M.Looking{_}:
      rests
    case M.Placing{_}:
      rests
    case M.Entering{_}:
      rests
    case M.Locking{_, _}:
      rests
    case M.Checking{_, _}:
      rests
    case M.Staging{_, _}:
      rests
    case M.Rechecking{_, _}:
      rests
    case M.Renaming{_, _}:
      rests

def busy_pressed(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool, -f: Nat,
    busy: Busy(ed, f), ok: P.Fits(ed, project, screen, press, moments, w, e, last, slipped), none: No_press(press)) -> Empty:
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      busy_rests(f, phase, busy,
        rests(phase, open, screen, press, moments, w, e, last, slipped, rest, none))

# So when nobody is saving, every folder is unlocked.
def free_at(lock: Maybe<&2, Nat>, +history: List<&2, M.Step>, +f: Nat,
    is_lock: {M.lock_of(M.folder(M.run(history), f)) == lock : Maybe<&2, Nat>}, quiet: L.Quiet(history)) ->
    {M.lock_of(M.folder(M.run(history), f)) == None{} : Maybe<&2, Nat>}:
  match lock:
    case None{}:
      is_lock
    case Some{+x}:
      Empty.absurd({M.lock_of(M.folder(M.run(history), f)) == None{} : Maybe<&2, Nat>},
        busy_pressed(M.editor(M.run(history), x), L.project(history, x), L.screen(history, x), L.press(history, x),
          L.since(history, x), M.run(history), x, L.last(history, x), z => L.slipped(history, x, z), f,
          holder(history, f, x, is_lock), Y.good(history, x), quiet(x)))

def free(+history: List<&2, M.Step>, +f: Nat, quiet: L.Quiet(history)) ->
    {M.lock_of(M.folder(M.run(history), f)) == None{} : Maybe<&2, Nat>}:
  free_at(M.lock_of(M.folder(M.run(history), f)), history, f, {==}, quiet)

# A folder number that `unused` gives has no entry yet.
def Below(-a: Nat, -b: Nat) -> Data:
  F.True_(Nat.is_le(a, b))

def le_refl(a: Nat) -> Below(a, a):
  match a:
    case 0n:
      {==}
    case 1n+p:
      le_refl(p)

def le_trans(a: Nat, b: Nat, c: Nat, ab: Below(a, b), bc: Below(b, c)) -> Below(a, c):
  match a b c:
    case 0n _ 0n:
      {==}
    case 0n _ 1n+_:
      {==}
    case 1n+p 0n _:
      Empty.absurd(Below(1n+p, c), F.never(ab))
    case 1n+p 1n+q 0n:
      Empty.absurd(Below(1n+p, 0n), F.never(bc))
    case 1n+p 1n+q 1n+r:
      le_trans(p, q, r, ab, bc)

def max_left(+a: Nat, +b: Nat) -> Below(a, Nat.max(a, b)):
  match a b:
    case 0n 0n:
      {==}
    case 0n 1n+_:
      {==}
    case 1n+p 0n:
      le_refl(1n+p)
    case 1n+p 1n+q:
      max_left(p, q)

def max_right(+a: Nat, +b: Nat) -> Below(b, Nat.max(a, b)):
  match a b:
    case 0n +b:
      le_refl(b)
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      max_right(p, q)

def above_differs(k: Nat, key: Nat, below: Below(1n+k, key)) -> {Nat.is_eq(k, key) == False{} : Bool}:
  match k key:
    case 0n 0n:
      Empty.absurd({True{} == False{} : Bool}, F.never(below))
    case 0n 1n+_:
      {==}
    case 1n+_ 0n:
      {==}
    case 1n+p 1n+q:
      above_differs(p, q, below)

def no_entry(-A: Data, table: M.Table<A>, +key: Nat, -default: A, +below: Below(M.above(A, table), key)) ->
    {M.get(A, table, key, default) == default : A}:
  match table:
    case M.Blank{}:
      {==}
    case M.Entry{+k, +value, +rest}:
      %Equal.sym(Bool, Nat.is_eq(k, key), False{}, above_differs(k, key,
          le_trans(1n+k, Nat.max(1n+k, M.above(A, rest)), key, max_left(1n+k, M.above(A, rest)), below))) :
        {Bool.pick(A, _, value, M.get(A, rest, key, default)) == default : A}
      no_entry(A, rest, key, default,
        le_trans(M.above(A, rest), Nat.max(1n+k, M.above(A, rest)), key, max_right(1n+k, M.above(A, rest)), below))

def new_folder(+w: M.World) -> {M.folder(w, M.unused(w)) == M.Folder{None{}, None{}, Nil{}} : M.Folder}:
  no_entry(M.Folder, M.folders(w), M.unused(w), M.Folder{None{}, None{}, Nil{}},
    max_left(M.above(M.Folder, M.folders(w)), M.above_places(M.names(w))))
