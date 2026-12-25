import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P

# Every step of an editor's own keeps P.Fits. `t` is what the history says at that moment.

# The button that counts after a step of a save.
def now(t: P.Now) -> Maybe<&2, L.Press>:
  P.pressed(M.Saving{}, t)

# What that button allows, after a step with this effect.
def Own(-t: P.Now, held: M.Held, -effect: M.Effect) -> Data:
  P.OwnOk(held, now(t), M.changed(P.world(t), P.me(t), effect) <> P.earlier(M.Saving{}, t), P.me(t))

def Job(-t: P.Now, -open: Maybe<&2, M.Held>, job: M.Job, -effect: M.Effect) -> Data:
  P.JobOk(job, open, now(t), M.changed(P.world(t), P.me(t), effect) <> P.earlier(M.Saving{}, t), P.me(t))

def Again(-t: P.Now, open: Maybe<&2, M.Held>, again: Maybe<&2, Nat>) -> Data:
  P.AgainOk(again, open, now(t), P.me(t))

# A save of the open project, where that is allowed.
def save_fits(-t: P.Now, again: Maybe<&2, Nat>, +held: M.Held, own: Own(t, held, M.save(again, held)),
    more: Again(t, Some{held}, again)) -> P.After(t, Some{held}, M.save(again, held)):
  match held:
    case M.Held{_, _, _}:
      (goal, wrote) = own
      ({==}, ({==}, (goal, (wrote, more))))

# A save that stops.
def stop_fits(-t: P.Now, -open: Maybe<&2, M.Held>, -disk: M.Disk) -> P.After(t, open, M.stop(open, disk)):
  ({==}, {==})

def ask_fits(-t: P.Now, found: Maybe<&2, M.Version>, -held: M.Held, -path: Nat) ->
    P.After(t, Some{held}, M.ask(found, Some{held}, path)):
  match found:
    case None{}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      ({==}, {==})

def refuse_fits(-t: P.Now, again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, -disk: M.Disk,
    ok: Again(t, open, again)) -> P.After(t, open, M.refuse(again, open, disk)):
  match again:
    case None{}:
      ({==}, {==})
    case Some{_}:
      ({==}, ({==}, ok))

def look_again_fits(-t: P.Now, own: Bool, found: Maybe<&2, M.Version>, +held: M.Held, -path: Nat,
    given: {own == True{} : Bool} -> Own(t, held, M.save(None{}, held))) ->
    P.After(t, Some{held}, M.look_again.at(own, found, held, path)):
  match own:
    case True{}:
      save_fits(t, None{}, held, given({==}), Unit{})
    case False{}:
      ask_fits(t, found, held, path)

def again_of(job: M.Job) -> Maybe<&2, Nat>:
  match job:
    case M.Job{again, _, _, _}:
      again

def job_again(-t: P.Now, job: M.Job, -open: Maybe<&2, M.Held>, -effect: M.Effect, ok: Job(t, open, job, effect)) ->
    Again(t, open, again_of(job)):
  match job:
    case M.Job{_, _, _, _}:
      (_, rest) = ok
      (_, again) = rest
      again

def place_fits(-t: P.Now, own: Bool, job: M.Job, +held: M.Held, allowed: Job(t, Some{held}, job, M.place(own, job, held)),
    given: {own == True{} : Bool} -> Own(t, held, M.place(True{}, job, held))) ->
    P.After(t, Some{held}, M.place(own, job, held)):
  match own job:
    case True{} M.Job{+again, +path, +version, +work}:
      save_fits(t, again, held, given({==}),
        job_again(t, M.Job{again, path, version, work}, Some{held}, M.save(again, held), allowed))
    case False{} M.Job{_, _, _, _}:
      ({==}, ({==}, allowed))

def enter_fits(-t: P.Now, place: Maybe<&2, Nat>, +job: M.Job, -open: Maybe<&2, M.Held>,
    ok: Job(t, open, job, M.enter(P.world(t), place, job, open))) -> P.After(t, open, M.enter(P.world(t), place, job, open)):
  match place job:
    case Some{f} M.Job{_, _, _, _}:
      ({==}, ({==}, ok))
    case None{} M.Job{_, _, None{}, _}:
      ({==}, ({==}, ok))
    case None{} M.Job{+again, +path, Some{+version}, +work}:
      refuse_fits(t, again, open, M.Untouched{},
        job_again(t, M.Job{again, path, Some{version}, work}, open, M.refuse(again, open, M.Untouched{}), ok))

# A folder is as it was last written.
def here(-w: M.World, -e: Nat, -ed: M.Editor, -screen: M.Screen, +f: Nat, -now: M.Folder) ->
    {M.folder(M.changed(w, e, M.Effect{ed, M.Changed{f, now}, screen}), f) == now : M.Folder}:
  %Equal.sym(Bool, Nat.is_eq(f, f), True{}, F.eq_refl(f)) :
    {Bool.pick(M.Folder, _, now, M.folder(w, f)) == now : M.Folder}
  {==}

def lock_fits(-t: P.Now, holder: Maybe<&2, Nat>, -now: M.Folder, -job: M.Job, +f: Nat,
    -open: Maybe<&2, M.Held>, ok: Job(t, open, job, M.lock(holder, P.me(t), now, job, f, open))) ->
    P.After(t, open, M.lock(holder, P.me(t), now, job, f, open)):
  match holder:
    case None{}:
      -next = {M.Folder{M.file_of(now), Some{P.me(t)}, M.kept_of(now)} : M.Folder}
      -ed = {M.Editor{open, M.Checking{job, f}} : M.Editor}
      ({==}, ({==}, (ok,
        Equal.cong(M.Folder, Maybe<&2, Nat>, x => M.lock_of(x),
          M.folder(M.changed(P.world(t), P.me(t), M.Effect{ed, M.Changed{f, next}, M.Saving{}}), f), next,
          here(P.world(t), P.me(t), ed, M.Saving{}, f, next)))))
    case Some{_}:
      ({==}, {==})

def check_fits(-t: P.Now, ok: Bool, job: M.Job, -f: Nat, -now: M.Folder, -open: Maybe<&2, M.Held>,
    allowed: Job(t, open, job, M.check(ok, M.Staging{job, f}, job, f, now, open)), hold: P.Holding(P.world(t), f, P.me(t))) ->
    P.After(t, open, M.check(ok, M.Staging{job, f}, job, f, now, open)):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      ({==}, ({==}, (allowed, hold)))
    case False{} M.Job{+again, +path, +version, +work}:
      refuse_fits(t, again, open, M.Changed{f, M.unlocked(now)},
        job_again(t, M.Job{again, path, version, work}, open, M.refuse(again, open, M.Changed{f, M.unlocked(now)}), allowed))

# The copy is the one that this save needs.
def copy_kept(version: Maybe<&2, M.Version>, -kept: List<&2, M.Content>) ->
    P.Kept(version, M.copied(version, kept)):
  match version:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Inl{{==}}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def stage_fits(-t: P.Now, job: M.Job, -now: M.Folder, +f: Nat, -open: Maybe<&2, M.Held>,
    allowed: Job(t, open, job, M.stage(job, now, f, open)), hold: {M.lock_of(now) == Some{P.me(t)} : Maybe<&2, Nat>}) ->
    P.After(t, open, M.stage(job, now, f, open)):
  match job:
    case M.Job{+again, +path, +version, +work}:
      -next = {M.Folder{M.file_of(now), M.lock_of(now), M.copied(version, M.kept_of(now))} : M.Folder}
      -ed = {M.Editor{open, M.Rechecking{M.Job{again, path, version, work}, f}} : M.Editor}
      -there = {M.folder(M.changed(P.world(t), P.me(t), M.Effect{ed, M.Changed{f, next}, M.Saving{}}), f) : M.Folder}
      ({==}, ({==}, (allowed, (
        Equal.trans(Maybe<&2, Nat>, M.lock_of(there), M.lock_of(next), Some{P.me(t)},
          Equal.cong(M.Folder, Maybe<&2, Nat>, x => M.lock_of(x), there, next,
            here(P.world(t), P.me(t), ed, M.Saving{}, f, next)), hold),
        %Equal.sym(M.Folder, there, next, here(P.world(t), P.me(t), ed, M.Saving{}, f, next)) :
          P.Kept(version, M.kept_of(_));
        copy_kept(version, M.kept_of(now))))))

# What a look that found nothing changed knows.
def led(+w: M.World, +path: Nat, version: Maybe<&2, M.Version>, +f: Nat,
    ok: F.True_(Bool.and(M.leads_to(M.at(w, path), f), M.same_found(M.inside(w, f), version)))) ->
    {M.at(w, path) == Some{f} : Maybe<&2, Nat>}:
  F.leads_true(M.at(w, path), f,
    F.first(M.leads_to(M.at(w, path), f), M.same_found(M.inside(w, f), version), ok))

def found(+w: M.World, +path: Nat, version: Maybe<&2, M.Version>, +f: Nat,
    ok: F.True_(Bool.and(M.leads_to(M.at(w, path), f), M.same_found(M.inside(w, f), version)))) ->
    {M.inside(w, f) == version : Maybe<&2, M.Version>}:
  F.found_true(M.inside(w, f), version,
    F.second(M.leads_to(M.at(w, path), f), M.same_found(M.inside(w, f), version), ok))

def going(w: M.World, +e: Nat, id: Nat, before: List<&2, M.Step>, screen: M.Screen, press: Maybe<&2, L.Press>,
    moments: List<&2, M.World>, last: M.World, slipped: @x: M.Version -> Bool) -> P.Now:
  P.Now{w, e, M.Go{e, id}, before, screen, press, moments, last, slipped}

def recheck_fits(+w: M.World, +e: Nat, -id: Nat, -before: List<&2, M.Step>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, ok: Bool,
    job: M.Job, +f: Nat, -open: Maybe<&2, M.Held>, +same: {M.unchanged(w, job, f) == ok : Bool},
    allowed: Job(going(w, e, id, before, screen, press, moments, last, slipped), open, job,
      M.check(ok, M.Renaming{job, f}, job, f, M.folder(w, f), open)),
    hold: P.Holding(w, f, e), kept: P.Kept(P.version_of(job), M.kept_of(M.folder(w, f)))) ->
    P.After(going(w, e, id, before, screen, press, moments, last, slipped), open,
      M.check(ok, M.Renaming{job, f}, job, f, M.folder(w, f), open)):
  match ok job:
    case True{} M.Job{+again, +path, +version, +work}:
      ({==}, ({==}, (allowed, (hold, (kept, (led(w, path, version, f, same),
        (found(w, path, version, f, same), Inl{found(w, path, version, f, same)})))))))
    case False{} M.Job{+again, +path, +version, +work}:
      -effect = {M.refuse(again, open, M.Changed{f, M.unlocked(M.folder(w, f))}) : M.Effect}
      refuse_fits(going(w, e, id, before, screen, press, moments, last, slipped), again, open,
        M.Changed{f, M.unlocked(M.folder(w, f))},
        job_again(going(w, e, id, before, screen, press, moments, last, slipped),
          M.Job{again, path, version, work}, open, effect, allowed))

def rename_fits(-t: P.Now, job: M.Job, there: Maybe<&2, M.Manifest>, -now: M.Folder, -f: Nat, -id: Nat,
    -open: Maybe<&2, M.Held>, allowed: Job(t, open, job, M.rename(job, there, now, f, id, open))) ->
    P.After(t, open, M.rename(job, there, now, f, id, open)):
  match job there:
    case M.Job{+again, +path, None{}, +work} Some{_}:
      refuse_fits(t, again, open, M.Changed{f, M.unlocked(now)},
        job_again(t, M.Job{again, path, None{}, work}, open, M.refuse(again, open, M.Changed{f, M.unlocked(now)}), allowed))
    case M.Job{_, _, None{}, _} None{}:
      ({==}, {==})
    case M.Job{_, _, Some{_}, _} _:
      ({==}, {==})

# The whole of `go`, once the project on the screen is the one the editor has.
def go_phase(+w: M.World, +e: Nat, +id: Nat, -before: List<&2, M.Step>, -screen: M.Screen,
    +press: Maybe<&2, L.Press>, +moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    open: Maybe<&2, M.Held>, phase: M.Phase, ok: P.PhaseOk(phase, open, screen, press, moments, w, e, last, slipped)) ->
    P.After(going(w, e, id, before, screen, press, moments, last, slipped), open,
      M.go(w, e, id, M.Editor{open, phase})):
  match open phase:
    case _ M.Idle{}:
      ({==}, ok)
    case _ M.Asking{_, _}:
      ({==}, ok)
    case None{} M.Looking{_}:
      ({==}, {==})
    case Some{M.Held{+home, +version, +work}} M.Looking{+path}:
      (_, chose) = ok
      +held = {M.Held{home, version, work} : M.Held}
      look_again_fits(going(w, e, id, before, screen, press, moments, last, slipped), M.own(w, held, path), M.look(w, path),
        held, path, led => P.home_own(press, e, held, M.changed(w, e, M.save(None{}, held)), moments, path, chose, led))
    case None{} M.Placing{_}:
      ({==}, {==})
    case Some{M.Held{+home, +version, +work}} M.Placing{M.Job{+again, +path, +expect, +new}}:
      (_, rest) = ok
      (allowed, chose) = rest
      +held = {M.Held{home, version, work} : M.Held}
      +job = {M.Job{again, path, expect, new} : M.Job}
      place_fits(going(w, e, id, before, screen, press, moments, last, slipped), M.own(w, held, path), job, held,
        P.job_later(job, Some{held}, press, M.changed(w, e, M.place(M.own(w, held, path), job, held)), moments, e, allowed),
        led => P.home_own(press, e, held, M.changed(w, e, M.save(again, held)), moments, path, chose, led))
    case +open M.Entering{+job}:
      (_, allowed) = ok
      enter_fits(going(w, e, id, before, screen, press, moments, last, slipped), M.at(w, M.path_of(job)), job, open,
        P.job_later(job, open, press, M.changed(w, e, M.enter(w, M.at(w, M.path_of(job)), job, open)), moments, e, allowed))
    case +open M.Locking{+job, +f}:
      (_, allowed) = ok
      +now = {M.folder(w, f) : M.Folder}
      lock_fits(going(w, e, id, before, screen, press, moments, last, slipped), M.lock_of(now), now, job, f, open,
        P.job_later(job, open, press, M.changed(w, e, M.lock(M.lock_of(now), e, now, job, f, open)), moments, e, allowed))
    case +open M.Checking{+job, +f}:
      (_, rest) = ok
      (allowed, hold) = rest
      check_fits(going(w, e, id, before, screen, press, moments, last, slipped), M.unchanged(w, job, f), job, f,
        M.folder(w, f), open,
        P.job_later(job, open, press, M.changed(w, e, M.check(M.unchanged(w, job, f), M.Staging{job, f}, job, f,
          M.folder(w, f), open)), moments, e, allowed), hold)
    case +open M.Staging{+job, +f}:
      (_, rest) = ok
      (allowed, hold) = rest
      stage_fits(going(w, e, id, before, screen, press, moments, last, slipped), job, M.folder(w, f), f, open,
        P.job_later(job, open, press, M.changed(w, e, M.stage(job, M.folder(w, f), f, open)), moments, e, allowed), hold)
    case +open M.Rechecking{+job, +f}:
      (_, rest) = ok
      (allowed, rest2) = rest
      (hold, kept) = rest2
      recheck_fits(w, e, id, before, screen, press, moments, last, slipped, M.unchanged(w, job, f), job, f, open, {==},
        P.job_later(job, open, press, M.changed(w, e, M.check(M.unchanged(w, job, f), M.Renaming{job, f}, job, f,
          M.folder(w, f), open)), moments, e, allowed), hold, kept)
    case +open M.Renaming{+job, +f}:
      (_, rest) = ok
      (allowed, _) = rest
      +now = {M.folder(w, f) : M.Folder}
      rename_fits(going(w, e, id, before, screen, press, moments, last, slipped), job, M.file_of(now), now, f, id, open,
        P.job_later(job, open, press, M.changed(w, e, M.rename(job, M.file_of(now), now, f, id, open)), moments, e, allowed))

# Buttons. These look at what the user knows, so the project and the screen are the history's.
def pressing(w: M.World, +e: Nat, button: M.Button, before: List<&2, M.Step>, screen: M.Screen,
    press: Maybe<&2, L.Press>, moments: List<&2, M.World>, last: M.World, slipped: @x: M.Version -> Bool) -> P.Now:
  P.Now{w, e, M.Choose{e, button}, before, screen, press, moments, last, slipped}

def Knows(-open: Maybe<&2, M.Held>, -before: List<&2, M.Step>, -e: Nat) -> Data:
  {open == L.project(before, e) : Maybe<&2, M.Held>}

# A button that the editor doesn't take.
def nothing_fits(+w: M.World, +e: Nat, -button: M.Button, -before: List<&2, M.Step>, -screen: M.Screen,
    +press: Maybe<&2, L.Press>, +moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    +open: Maybe<&2, M.Held>, phase: M.Phase, ok: P.PhaseOk(phase, open, screen, press, moments, w, e, last, slipped)) ->
    P.After(pressing(w, e, button, before, screen, press, moments, last, slipped), open, M.nothing(M.Editor{open, phase})):
  match phase:
    case M.Idle{}:
      ({==}, ok)
    case M.Asking{_, _}:
      ({==}, ok)
    case M.Looking{_}:
      ({==}, ok)
    case M.Placing{+job}:
      (shows, rest) = ok
      (allowed, chose) = rest
      ({==}, (shows, (P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Placing{job}})), moments, e, allowed), chose)))
    case M.Entering{+job}:
      (shows, allowed) = ok
      ({==}, (shows, P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Entering{job}})), moments, e, allowed)))
    case M.Locking{+job, +f}:
      (shows, allowed) = ok
      ({==}, (shows, P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Locking{job, f}})), moments, e, allowed)))
    case M.Checking{+job, +f}:
      (shows, more) = ok
      (allowed, rest) = more
      ({==}, (shows, (P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Checking{job, f}})), moments, e, allowed), rest)))
    case M.Staging{+job, +f}:
      (shows, more) = ok
      (allowed, rest) = more
      ({==}, (shows, (P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Staging{job, f}})), moments, e, allowed), rest)))
    case M.Rechecking{+job, +f}:
      (shows, more) = ok
      (allowed, rest) = more
      ({==}, (shows, (P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Rechecking{job, f}})), moments, e, allowed), rest)))
    case M.Renaming{M.Job{+again, +path, +version, +work}, +f}:
      (shows, more) = ok
      (allowed, rest) = more
      +job = {M.Job{again, path, version, work} : M.Job}
      ({==}, (shows, (P.job_later(job, open, press, M.changed(w, e, M.nothing(M.Editor{open, M.Renaming{job, f}})), moments, e, allowed), rest)))

def open_fits(-t: P.Now, found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>) ->
    P.After(t, open, M.open(found, path, open)):
  match found:
    case None{}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      ({==}, {==})
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      ({==}, {==})

# A Save of the open project is what a Save allows. A Save As, and a Yes to a question about
# `to`, are for that place.
def save_own(held: M.Held, -before: List<&2, M.Step>, -moments: List<&2, M.World>, -e: Nat,
    same: Knows(Some{held}, before, e)) -> P.OwnOk(held, Some{L.Pressed{M.Save{}, before}}, moments, e):
  match held:
    case M.Held{+path, +version, +work}:
      %same : P.Both(P.Among(L.Goal{path, Some{version}}, L.own(_)),
        {L.work_of(_) == Some{work} : Maybe<&2, M.Content>})
      (Inl{{==}}, {==})

def save_as_chose(-held: M.Held, -to: Nat, -before: List<&2, M.Step>, -e: Nat, same: Knows(Some{held}, before, e)) ->
    P.HomeOk(Some{held}, Some{L.Pressed{M.SaveAs{to}, before}}, e, to):
  %same : {Some{P.Choice{_, to}} == Some{P.Choice{Some{held}, to}} : Maybe<&2, P.Choice>}
  {==}

def yes_chose(-held: M.Held, -to: Nat, -found: Maybe<&2, M.Version>, -before: List<&2, M.Step>, -e: Nat,
    same: Knows(Some{held}, before, e), asked: {M.Asks{to, found} == L.screen(before, e) : M.Screen}) ->
    P.HomeOk(Some{held}, Some{L.Pressed{M.Yes{}, before}}, e, to):
  %same : {P.asked(L.screen(before, e), _) == Some{P.Choice{Some{held}, to}} : Maybe<&2, P.Choice>}
  %asked : {P.asked(_, Some{held}) == Some{P.Choice{Some{held}, to}} : Maybe<&2, P.Choice>}
  {==}

def Works(held: M.Held, -before: List<&2, M.Step>, -e: Nat) -> Data:
  match held:
    case M.Held{_, _, work}:
      {L.work_of(L.project(before, e)) == Some{work} : Maybe<&2, M.Content>}

def its_work(held: M.Held, -before: List<&2, M.Step>, -e: Nat, same: Knows(Some{held}, before, e)) -> Works(held, before, e):
  match held:
    case M.Held{+path, +version, +work}:
      %same : {L.work_of(_) == Some{work} : Maybe<&2, M.Content>}
      {==}

def yes_goal(-to: Nat, -found: Maybe<&2, M.Version>, -before: List<&2, M.Step>, -moments: List<&2, M.World>, -e: Nat,
    asked: {M.Asks{to, found} == L.screen(before, e) : M.Screen}) ->
    P.Among(L.Goal{to, found}, L.goals(Some{L.Pressed{M.Yes{}, before}}, moments, e)):
  %asked : P.Among(L.Goal{to, found}, L.agreed(_, moments, L.project(before, e)))
  Inl{{==}}

def edit_fits(-t: P.Now, open: Maybe<&2, M.Held>, -work: Nat, ok: F.True_(P.calm(P.shows(t)))) ->
    P.After(t, open, M.edit(open, work)):
  match open:
    case None{}:
      ({==}, ok)
    case Some{M.Held{_, _, _}}:
      ({==}, {==})

# Placing a Save As that may replace `found` at `to`.
def Wrote(held: M.Held, -press: Maybe<&2, L.Press>, -e: Nat) -> Data:
  match held:
    case M.Held{_, _, work}:
      {L.written(press, e) == Some{work} : Maybe<&2, M.Content>}

def placing_fits(-t: P.Now, held: M.Held, -to: Nat, -found: Maybe<&2, M.Version>,
    goal: P.Among(L.Goal{to, found}, L.goals(now(t), M.changed(P.world(t), P.me(t), M.agree(held, to, found)) <>
      P.earlier(M.Saving{}, t), P.me(t))), wrote: Wrote(held, now(t), P.me(t)), +chose: P.HomeOk(Some{held}, now(t), P.me(t), to)) ->
    P.After(t, Some{held}, M.agree(held, to, found)):
  match held:
    case M.Held{_, _, _}:
      ({==}, ({==}, ((goal, (wrote, chose)), chose)))

def as_work(held: M.Held, -to: Nat, -before: List<&2, M.Step>, -e: Nat, works: Works(held, before, e)) ->
    Wrote(held, Some{L.Pressed{M.SaveAs{to}, before}}, e):
  match held:
    case M.Held{_, _, _}:
      works

def yes_work(held: M.Held, -before: List<&2, M.Step>, -e: Nat, works: Works(held, before, e)) ->
    Wrote(held, Some{L.Pressed{M.Yes{}, before}}, e):
  match held:
    case M.Held{_, _, _}:
      works

def save_as_fits(-w: M.World, -e: Nat, -to: Nat, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, own: Bool, found: Maybe<&2, M.Version>,
    +held: M.Held, +same: Knows(Some{held}, before, e),
    given: {own == True{} : Bool} ->
      Own(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, moments, last, slipped), held, M.save(None{}, held))) ->
    P.After(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, moments, last, slipped), Some{held},
      M.save_as(own, found, held, to)):
  match own found held:
    case True{} _ held:
      save_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, moments, last, slipped), None{}, held,
        given({==}), Unit{})
    case False{} None{} M.Held{+path, +version, +work}:
      -held = {M.Held{path, version, work} : M.Held}
      placing_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, moments, last, slipped),
        M.Held{path, version, work}, to, None{}, Inl{{==}},
        as_work(M.Held{path, version, work}, to, before, e, its_work(M.Held{path, version, work}, before, e, same)),
        save_as_chose(held, to, before, e, same))
    case False{} Some{version} held:
      ask_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, moments, last, slipped), Some{version},
        held, to)

def choose_fits(+w: M.World, +e: Nat, +button: M.Button, +before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, open: Maybe<&2, M.Held>,
    +same: Knows(open, before, e), ok: F.True_(P.calm(L.screen(before, e)))) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, moments, last, slipped), open,
      M.choose(w, button, open)):
  match button open:
    case M.Edit{+work} +open:
      edit_fits(pressing(w, e, M.Edit{work}, before, L.screen(before, e), press, moments, last, slipped), open, work, ok)
    case M.Open{+path} +open:
      open_fits(pressing(w, e, M.Open{path}, before, L.screen(before, e), press, moments, last, slipped), M.look(w, path),
        path, open)
    case M.New{+path} _:
      ({==}, ({==}, (Inl{{==}}, ({==}, Unit{}))))
    case M.Save{} None{}:
      ({==}, ok)
    case M.Save{} Some{+held}:
      save_fits(pressing(w, e, M.Save{}, before, L.screen(before, e), press, moments, last, slipped), None{}, held,
        save_own(held, before, M.changed(w, e, M.save(None{}, held)) <> Nil{}, e, same), Unit{})
    case M.SaveAs{_} None{}:
      ({==}, ok)
    case M.SaveAs{+to} Some{M.Held{+path, +version, +work}}:
      +held = {M.Held{path, version, work} : M.Held}
      save_as_fits(w, e, to, before, press, moments, last, slipped, M.own(w, held, to), M.look(w, to), held, same,
        led => P.home_own(Some{L.Pressed{M.SaveAs{to}, before}}, e, held, M.changed(w, e, M.save(None{}, held)), Nil{}, to,
          save_as_chose(held, to, before, e, same), led))
    case M.Yes{} _:
      ({==}, ok)
    case M.No{} _:
      ({==}, ok)

def answer_fits(-w: M.World, -e: Nat, button: M.Button, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, open: Maybe<&2, M.Held>, -to: Nat,
    -found: Maybe<&2, M.Version>, +same: Knows(open, before, e), +ok: {L.screen(before, e) == M.Asks{to, found} : M.Screen}) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, moments, last, slipped), open,
      M.answer(button, open, to, found)):
  match button open:
    case M.Yes{} None{}:
      ({==}, ok)
    case M.Yes{} Some{+held}:
      +asked = {Equal.sym(M.Screen, L.screen(before, e), M.Asks{to, found}, ok) :
        {M.Asks{to, found} == L.screen(before, e) : M.Screen}}
      placing_fits(pressing(w, e, M.Yes{}, before, L.screen(before, e), press, moments, last, slipped), held, to, found,
        yes_goal(to, found, before, M.changed(w, e, M.agree(held, to, found)) <> Nil{}, e, asked),
        yes_work(held, before, e, its_work(held, before, e, same)), yes_chose(held, to, found, before, e, same, asked))
    case M.No{} _:
      ({==}, {==})
    case M.Edit{_} _:
      ({==}, ok)
    case M.Open{_} _:
      ({==}, ok)
    case M.New{_} _:
      ({==}, ok)
    case M.Save{} _:
      ({==}, ok)
    case M.SaveAs{_} _:
      ({==}, ok)

def press_phase(+w: M.World, +e: Nat, +button: M.Button, +before: List<&2, M.Step>, +press: Maybe<&2, L.Press>,
    +moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, +open: Maybe<&2, M.Held>, phase: M.Phase,
    same: Knows(open, before, e),
    ok: P.PhaseOk(phase, open, L.screen(before, e), press, moments, w, e, last, slipped)) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, moments, last, slipped), open,
      M.press(w, M.Editor{open, phase}, button)):
  match phase:
    case M.Idle{}:
      choose_fits(w, e, button, before, press, moments, last, slipped, open, same, ok)
    case M.Asking{+to, +found}:
      answer_fits(w, e, button, before, press, moments, last, slipped, open, to, found, same, ok)
    case M.Looking{+a}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Looking{a}, ok)
    case M.Placing{+a}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Placing{a}, ok)
    case M.Entering{+a}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Entering{a}, ok)
    case M.Locking{+a, +b}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Locking{a, b}, ok)
    case M.Checking{+a, +b}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Checking{a, b}, ok)
    case M.Staging{+a, +b}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Staging{a, b}, ok)
    case M.Rechecking{+a, +b}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Rechecking{a, b}, ok)
    case M.Renaming{+a, +b}:
      nothing_fits(w, e, button, before, L.screen(before, e), press, moments, last, slipped, open, M.Renaming{a, b}, ok)

# A step that fails, and a crash.
def break_phase(-w: M.World, -e: Nat, -before: List<&2, M.Step>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    -open: Maybe<&2, M.Held>, phase: M.Phase, ok: P.PhaseOk(phase, open, screen, press, moments, w, e, last, slipped)) ->
    P.After(P.Now{w, e, M.Break{e}, before, screen, press, moments, last, slipped}, open,
      M.break(w, M.Editor{open, phase})):
  match phase:
    case M.Idle{}:
      ({==}, ok)
    case M.Asking{_, _}:
      ({==}, ok)
    case M.Looking{_}:
      ({==}, {==})
    case M.Placing{_}:
      ({==}, {==})
    case M.Entering{_}:
      ({==}, {==})
    case M.Locking{_, _}:
      ({==}, {==})
    case M.Checking{_, _}:
      ({==}, {==})
    case M.Staging{_, _}:
      ({==}, {==})
    case M.Rechecking{_, _}:
      ({==}, {==})
    case M.Renaming{_, _}:
      ({==}, {==})

def crash_fits(-t: P.Now, ed: M.Editor, -open: Maybe<&2, M.Held>) -> P.After(t, open, M.crash(P.world(t), ed)):
  match ed:
    case M.Editor{_, _}:
      ({==}, {==})
