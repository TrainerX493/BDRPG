import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./steps.bend as S
import ./history.bend as Y
import ./opens.bend as O
import ./healthy.bend as W

# Every save ends once its editor carries on alone, from whatever step it is at. At worst it
# goes to its rename, finds the place taken, looks again, and does it all once more as a Save.

def Ends(-history: List<&2, M.Step>, -e: Nat, -id: Nat) -> Type:
  Exists(Nat, n => {P.saving(L.screen(L.goes_on(n, e, id, history), e)) == False{} : Bool})

def Is(-history: List<&2, M.Step>, -e: Nat, -ed: M.Editor) -> Data:
  {M.editor(M.run(history), e) == ed : M.Editor}

def later(-history: List<&2, M.Step>, -e: Nat, -id: Nat, ends: Ends(M.Go{e, id} <> history, e, id)) -> Ends(history, e, id):
  (+n, done) = ends
  (1n+n, %W.goes_later(n, e, id, history) : {P.saving(L.screen(_, e)) == False{} : Bool}; done)

# The editor after its next step.
def me(effect: M.Effect, -w: M.World, +e: Nat) -> {M.editor(M.changed(w, e, effect), e) == O.editor_of(effect) : M.Editor}:
  match effect:
    case M.Effect{+ed, _, _}:
      %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) : {Bool.pick(M.Editor, _, ed, M.editor(w, e)) == ed : M.Editor}
      {==}

def next(+history: List<&2, M.Step>, +e: Nat, +id: Nat, -ed: M.Editor, is_ed: Is(history, e, ed)) ->
    Is(M.Go{e, id} <> history, e, O.editor_of(M.go(M.run(history), e, id, ed))):
  %is_ed : Is(M.Go{e, id} <> history, e, O.editor_of(M.go(M.run(history), e, id, _)))
  me(M.go(M.run(history), e, id, M.editor(M.run(history), e)), M.run(history), e)

# An editor that isn't saving says so.
def calm_ends(screen: M.Screen, calm: F.True_(P.calm(screen))) -> {P.saving(screen) == False{} : Bool}:
  match screen:
    case M.Saving{}:
      Empty.absurd({True{} == False{} : Bool}, F.never(calm))
    case M.Asks{_, _}:
      {==}
    case M.Same{}:
      {==}
    case M.Editing{_}:
      {==}
    case M.Opened{_, _}:
      {==}
    case M.Saved{_, _}:
      {==}
    case M.Stopped{}:
      {==}
    case M.Gone{}:
      {==}

def Known(-history: List<&2, M.Step>, -e: Nat, ed: M.Editor) -> Type:
  P.Fits(ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e,
    L.last(history, e), x => L.slipped(history, e, x))

def known(+history: List<&2, M.Step>, +e: Nat, -ed: M.Editor, is_ed: Is(history, e, ed)) -> Known(history, e, ed):
  %is_ed : Known(history, e, _)
  Y.good(history, e)

def idle_done(+history: List<&2, M.Step>, +e: Nat, -id: Nat, -open: Maybe<&2, M.Held>,
    fits: Known(history, e, M.Editor{open, M.Idle{}})) -> Ends(history, e, id):
  (_, calm) = fits
  (0n, calm_ends(L.screen(history, e), calm))

def idle_ends(+history: List<&2, M.Step>, +e: Nat, -id: Nat, -open: Maybe<&2, M.Held>,
    is_ed: Is(history, e, M.Editor{open, M.Idle{}})) -> Ends(history, e, id):
  idle_done(history, e, id, open, known(history, e, M.Editor{open, M.Idle{}}, is_ed))

def asking_done(-history: List<&2, M.Step>, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -path: Nat, -found: Maybe<&2, M.Version>,
    fits: Known(history, e, M.Editor{open, M.Asking{path, found}})) -> Ends(history, e, id):
  (_, shows) = fits
  (0n, %Equal.sym(M.Screen, L.screen(history, e), M.Asks{path, found}, shows) : {P.saving(_) == False{} : Bool}; {==})

def asking_ends(+history: List<&2, M.Step>, +e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -path: Nat, -found: Maybe<&2, M.Version>,
    is_ed: Is(history, e, M.Editor{open, M.Asking{path, found}})) -> Ends(history, e, id):
  asking_done(history, e, id, open, path, found, known(history, e, M.Editor{open, M.Asking{path, found}}, is_ed))

# What becomes of a Save As that looks again. Other saves stop instead.
def Again(again: Maybe<&2, Nat>, -e: Nat, -id: Nat) -> Type:
  match again:
    case None{}:
      Unit
    case Some{path}:
      @history: List<&2, M.Step> -> @open: Maybe<&2, M.Held> -> Is(history, e, M.Editor{open, M.Looking{path}}) -> Ends(history, e, id)

def refuse_ends(again: Maybe<&2, Nat>, +history: List<&2, M.Step>, +e: Nat, -id: Nat, open: Maybe<&2, M.Held>, -disk: M.Disk,
    rest: Again(again, e, id), is_ed: Is(history, e, O.editor_of(M.refuse(again, open, disk)))) -> Ends(history, e, id):
  match again:
    case None{}:
      idle_ends(history, e, id, open, is_ed)
    case Some{_}:
      rest(history)(open)(is_ed)

def rename_next(job: M.Job, there: Maybe<&2, M.Manifest>, +history: List<&2, M.Step>, +e: Nat, -id: Nat, open: Maybe<&2, M.Held>,
    -now: M.Folder, -f: Nat, rest: Again(S.again_of(job), e, id),
    is_ed: Is(history, e, O.editor_of(M.rename(job, there, now, f, id, open)))) -> Ends(history, e, id):
  match job there:
    case M.Job{+again, _, None{}, _} Some{_}:
      refuse_ends(again, history, e, id, open, M.Changed{f, M.unlocked(now)}, rest, is_ed)
    case M.Job{_, +path, None{}, +work} None{}:
      idle_ends(history, e, id, Some{M.Held{path, M.Version{f, M.Manifest{id, work}}, work}}, is_ed)
    case M.Job{_, +path, Some{_}, +work} _:
      idle_ends(history, e, id, Some{M.Held{path, M.Version{f, M.Manifest{id, work}}, work}}, is_ed)

def renaming_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Renaming{job, f}})) -> Ends(history, e, id):
  later(history, e, id, rename_next(job, M.file_of(M.folder(M.run(history), f)), M.Go{e, id} <> history, e, id, open,
    M.folder(M.run(history), f), f, rest, next(history, e, id, M.Editor{open, M.Renaming{job, f}}, is_ed)))

def recheck_next(ok: Bool, job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +f: Nat,
    -now: M.Folder, rest: Again(S.again_of(job), e, id),
    is_ed: Is(history, e, O.editor_of(M.check(ok, M.Renaming{job, f}, job, f, now, open)))) -> Ends(history, e, id):
  match ok job:
    case True{} +job:
      renaming_ends(history, e, id, open, job, f, rest, is_ed)
    case False{} M.Job{again, _, _, _}:
      refuse_ends(again, history, e, id, open, M.Changed{f, M.unlocked(now)}, rest, is_ed)

def rechecking_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Rechecking{job, f}})) -> Ends(history, e, id):
  later(history, e, id, recheck_next(M.unchanged(M.run(history), job, f), job, M.Go{e, id} <> history, e, id, open, f,
    M.folder(M.run(history), f), rest, next(history, e, id, M.Editor{open, M.Rechecking{job, f}}, is_ed)))

def stage_next(job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +f: Nat, -now: M.Folder,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, O.editor_of(M.stage(job, now, f, open)))) -> Ends(history, e, id):
  match job:
    case M.Job{+again, +path, +version, +work}:
      rechecking_ends(history, e, id, open, M.Job{again, path, version, work}, f, rest, is_ed)

def staging_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Staging{job, f}})) -> Ends(history, e, id):
  later(history, e, id, stage_next(job, M.Go{e, id} <> history, e, id, open, f, M.folder(M.run(history), f), rest,
    next(history, e, id, M.Editor{open, M.Staging{job, f}}, is_ed)))

def check_next(ok: Bool, job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +f: Nat,
    -now: M.Folder, rest: Again(S.again_of(job), e, id),
    is_ed: Is(history, e, O.editor_of(M.check(ok, M.Staging{job, f}, job, f, now, open)))) -> Ends(history, e, id):
  match ok job:
    case True{} +job:
      staging_ends(history, e, id, open, job, f, rest, is_ed)
    case False{} M.Job{again, _, _, _}:
      refuse_ends(again, history, e, id, open, M.Changed{f, M.unlocked(now)}, rest, is_ed)

def checking_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Checking{job, f}})) -> Ends(history, e, id):
  later(history, e, id, check_next(M.unchanged(M.run(history), job, f), job, M.Go{e, id} <> history, e, id, open, f,
    M.folder(M.run(history), f), rest, next(history, e, id, M.Editor{open, M.Checking{job, f}}, is_ed)))

def lock_next(holder: Maybe<&2, Nat>, +job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>,
    +f: Nat, -now: M.Folder, rest: Again(S.again_of(job), e, id),
    is_ed: Is(history, e, O.editor_of(M.lock(holder, e, now, job, f, open)))) -> Ends(history, e, id):
  match holder:
    case None{}:
      checking_ends(history, e, id, open, job, f, rest, is_ed)
    case Some{_}:
      idle_ends(history, e, id, open, is_ed)

def locking_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Locking{job, f}})) -> Ends(history, e, id):
  later(history, e, id, lock_next(M.lock_of(M.folder(M.run(history), f)), job, M.Go{e, id} <> history, e, id, open, f,
    M.folder(M.run(history), f), rest, next(history, e, id, M.Editor{open, M.Locking{job, f}}, is_ed)))

# The folder is there, or the save makes it and then opens it.
def opened_next(job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +f: Nat, -w: M.World,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, O.editor_of(M.enter(w, Some{f}, job, open)))) -> Ends(history, e, id):
  match job:
    case M.Job{+again, +path, +version, +work}:
      locking_ends(history, e, id, open, M.Job{again, path, version, work}, f, rest, is_ed)

def there_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job, +f: Nat,
    rest: Again(S.again_of(job), e, id), at: {M.at(M.run(history), M.path_of(job)) == Some{f} : Maybe<&2, Nat>},
    is_ed: Is(history, e, M.Editor{open, M.Entering{job}})) -> Ends(history, e, id):
  later(history, e, id, opened_next(job, M.Go{e, id} <> history, e, id, open, f, M.run(history), rest,
    %at : Is(M.Go{e, id} <> history, e, O.editor_of(M.enter(M.run(history), _, job, open)));
    next(history, e, id, M.Editor{open, M.Entering{job}}, is_ed)))

def made(+history: List<&2, M.Step>, +e: Nat, +id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, +path: Nat, -work: M.Content,
    at: {M.at(M.run(history), path) == None{} : Maybe<&2, Nat>},
    is_ed: Is(history, e, M.Editor{open, M.Entering{M.Job{again, path, None{}, work}}})) ->
    {M.at(M.run(M.Go{e, id} <> history), path) == Some{M.unused(M.run(history))} : Maybe<&2, Nat>}:
  -job = {M.Job{again, path, None{}, work} : M.Job}
  %Equal.sym(M.Editor, M.editor(M.run(history), e), M.Editor{open, M.Entering{job}}, is_ed) :
    {M.at(M.changed(M.run(history), e, M.go(M.run(history), e, id, _)), path) == Some{M.unused(M.run(history))} : Maybe<&2, Nat>}
  %Equal.sym(Maybe<&2, Nat>, M.at(M.run(history), path), None{}, at) :
    {M.at(M.changed(M.run(history), e, M.enter(M.run(history), _, job, open)), path) == Some{M.unused(M.run(history))} : Maybe<&2, Nat>}
  W.made(M.run(history), e, M.Editor{open, M.Entering{job}}, path, M.unused(M.run(history)))

def enter_ends(place: Maybe<&2, Nat>, job: M.Job, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>,
    rest: Again(S.again_of(job), e, id), +at: {M.at(M.run(history), M.path_of(job)) == place : Maybe<&2, Nat>},
    +is_ed: Is(history, e, M.Editor{open, M.Entering{job}})) -> Ends(history, e, id):
  match place job:
    case Some{+f} +job:
      there_ends(history, e, id, open, job, f, rest, at, is_ed)
    case None{} M.Job{+again, +path, None{}, +work}:
      +job = {M.Job{again, path, None{}, work} : M.Job}
      later(history, e, id, there_ends(M.Go{e, id} <> history, e, id, open, job, M.unused(M.run(history)), rest,
        made(history, e, id, open, again, path, work, at, is_ed),
        %at : Is(M.Go{e, id} <> history, e, O.editor_of(M.enter(M.run(history), _, job, open)));
        next(history, e, id, M.Editor{open, M.Entering{job}}, is_ed)))
    case None{} M.Job{+again, +path, Some{+version}, +work}:
      -job = {M.Job{again, path, Some{version}, work} : M.Job}
      later(history, e, id, refuse_ends(again, M.Go{e, id} <> history, e, id, open, M.Untouched{}, rest,
        %at : Is(M.Go{e, id} <> history, e, O.editor_of(M.enter(M.run(history), _, job, open)));
        next(history, e, id, M.Editor{open, M.Entering{job}}, is_ed)))

def entering_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +open: Maybe<&2, M.Held>, +job: M.Job,
    rest: Again(S.again_of(job), e, id), is_ed: Is(history, e, M.Editor{open, M.Entering{job}})) -> Ends(history, e, id):
  enter_ends(M.at(M.run(history), M.path_of(job)), job, history, e, id, open, rest, {==}, is_ed)

def save_next(again: Maybe<&2, Nat>, held: M.Held, +history: List<&2, M.Step>, +e: Nat, +id: Nat, rest: Again(again, e, id),
    is_ed: Is(history, e, O.editor_of(M.save(again, held)))) -> Ends(history, e, id):
  match held:
    case M.Held{+path, +version, +work}:
      entering_ends(history, e, id, Some{M.Held{path, version, work}}, M.Job{again, path, Some{version}, work}, rest, is_ed)

def ask_next(found: Maybe<&2, M.Version>, +history: List<&2, M.Step>, +e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -path: Nat,
    is_ed: Is(history, e, O.editor_of(M.ask(found, open, path)))) -> Ends(history, e, id):
  match found:
    case None{}:
      asking_ends(history, e, id, open, path, None{}, is_ed)
    case Some{M.Version{+f, M.Manifest{+n, M.Project{+work}}}}:
      asking_ends(history, e, id, open, path, Some{M.Version{f, M.Manifest{n, M.Project{work}}}}, is_ed)
    case Some{M.Version{+f, M.Manifest{+n, M.Damaged{+bytes}}}}:
      asking_ends(history, e, id, open, path, Some{M.Version{f, M.Manifest{n, M.Damaged{bytes}}}}, is_ed)
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      idle_ends(history, e, id, open, is_ed)

# After looking again, the save is a Save of the open project or a new question. It never looks
# a third time.
def look_next(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, +history: List<&2, M.Step>, +e: Nat, +id: Nat, -path: Nat,
    is_ed: Is(history, e, O.editor_of(M.look_again.at(own, found, held, path)))) -> Ends(history, e, id):
  match own:
    case True{}:
      save_next(None{}, held, history, e, id, Unit{}, is_ed)
    case False{}:
      ask_next(found, history, e, id, Some{held}, path, is_ed)

def looking_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, open: Maybe<&2, M.Held>, +path: Nat,
    is_ed: Is(history, e, M.Editor{open, M.Looking{path}})) -> Ends(history, e, id):
  match open:
    case None{}:
      later(history, e, id, idle_ends(M.Go{e, id} <> history, e, id, None{},
        next(history, e, id, M.Editor{None{}, M.Looking{path}}, is_ed)))
    case Some{+held}:
      later(history, e, id, look_next(M.own(M.run(history), held, path), M.look(M.run(history), path), held,
        M.Go{e, id} <> history, e, id, path, next(history, e, id, M.Editor{Some{held}, M.Looking{path}}, is_ed)))

def again(again_: Maybe<&2, Nat>, +e: Nat, +id: Nat) -> Again(again_, e, id):
  match again_:
    case None{}:
      Unit{}
    case Some{+path}:
      +history => open => is_ed => looking_ends(history, e, id, open, path, is_ed)

def place_next(own: Bool, job: M.Job, held: M.Held, +history: List<&2, M.Step>, +e: Nat, +id: Nat,
    is_ed: Is(history, e, O.editor_of(M.place(own, job, held)))) -> Ends(history, e, id):
  match own job:
    case True{} M.Job{+a, _, _, _}:
      save_next(a, held, history, e, id, again(a, e, id), is_ed)
    case False{} M.Job{+a, +path, +version, +work}:
      entering_ends(history, e, id, Some{held}, M.Job{a, path, version, work}, again(a, e, id), is_ed)

def placing_ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat, open: Maybe<&2, M.Held>, job: M.Job,
    is_ed: Is(history, e, M.Editor{open, M.Placing{job}})) -> Ends(history, e, id):
  match open job:
    case None{} +job:
      later(history, e, id, idle_ends(M.Go{e, id} <> history, e, id, None{},
        next(history, e, id, M.Editor{None{}, M.Placing{job}}, is_ed)))
    case Some{+held} M.Job{+a, +path, +version, +work}:
      +job = {M.Job{a, path, version, work} : M.Job}
      later(history, e, id, place_next(M.own(M.run(history), held, path), job, held, M.Go{e, id} <> history, e, id,
        next(history, e, id, M.Editor{Some{held}, M.Placing{job}}, is_ed)))

def ends_at(+history: List<&2, M.Step>, +e: Nat, +id: Nat, ed: M.Editor, is_ed: Is(history, e, ed)) -> Ends(history, e, id):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      idle_ends(history, e, id, open, is_ed)
    case M.Editor{+open, M.Asking{+path, +found}}:
      asking_ends(history, e, id, open, path, found, is_ed)
    case M.Editor{+open, M.Looking{+path}}:
      looking_ends(history, e, id, open, path, is_ed)
    case M.Editor{+open, M.Placing{+job}}:
      placing_ends(history, e, id, open, job, is_ed)
    case M.Editor{+open, M.Entering{+job}}:
      entering_ends(history, e, id, open, job, again(S.again_of(job), e, id), is_ed)
    case M.Editor{+open, M.Locking{+job, +f}}:
      locking_ends(history, e, id, open, job, f, again(S.again_of(job), e, id), is_ed)
    case M.Editor{+open, M.Checking{+job, +f}}:
      checking_ends(history, e, id, open, job, f, again(S.again_of(job), e, id), is_ed)
    case M.Editor{+open, M.Staging{+job, +f}}:
      staging_ends(history, e, id, open, job, f, again(S.again_of(job), e, id), is_ed)
    case M.Editor{+open, M.Rechecking{+job, +f}}:
      rechecking_ends(history, e, id, open, job, f, again(S.again_of(job), e, id), is_ed)
    case M.Editor{+open, M.Renaming{+job, +f}}:
      renaming_ends(history, e, id, open, job, f, again(S.again_of(job), e, id), is_ed)

def ends(+history: List<&2, M.Step>, +e: Nat, +id: Nat) -> Ends(history, e, id):
  ends_at(history, e, id, M.editor(M.run(history), e), {==})
