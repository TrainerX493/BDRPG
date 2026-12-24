import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P

# Every step of an editor's own keeps P.Fits. `t` is what the history says at that moment.

# The button that counts after a step that did something, and what it allows.
def now(t: P.Now) -> Maybe<&2, L.Press>:
  P.pressed(True{}, t)

def Own(-t: P.Now, held: M.Held) -> Data:
  P.OwnOk(Some{held}, now(t), P.me(t))

def Job(-t: P.Now, -open: Maybe<&2, M.Held>, job: M.Job) -> Data:
  P.JobOk(job, open, now(t), P.me(t))

def Again(-t: P.Now, open: Maybe<&2, M.Held>, again: Maybe<&2, Nat>) -> Data:
  P.AgainOk(again, open, now(t), P.me(t))

def again_ok(-t: P.Now, -held: M.Held, again: Maybe<&2, Nat>, own: Own(t, held)) -> Again(t, Some{held}, again):
  match again:
    case None{}:
      Unit{}
    case Some{_}:
      own

# A save of the open project, where that is allowed.
def save_fits(-t: P.Now, again: Maybe<&2, Nat>, +held: M.Held, +own: Own(t, held)) ->
    P.After(t, Some{held}, M.save(again, held)):
  match held:
    case M.Held{+path, +version, +work}:
      (goal, wrote) = own
      ({==}, ({==}, (goal, (wrote, again_ok(t, M.Held{path, version, work}, again, own)))))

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
    ok: Own(t, held)) -> P.After(t, Some{held}, M.look_again.at(own, found, held, path)):
  match own:
    case True{}:
      save_fits(t, None{}, held, ok)
    case False{}:
      ask_fits(t, found, held, path)

def place_fits(-t: P.Now, own: Bool, job: M.Job, +held: M.Held, ok: Own(t, held),
    allowed: Job(t, Some{held}, job)) -> P.After(t, Some{held}, M.place(own, job, held)):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_fits(t, again, held, ok)
    case False{} M.Job{_, _, _, _}:
      ({==}, ({==}, allowed))

def again_of(job: M.Job) -> Maybe<&2, Nat>:
  match job:
    case M.Job{again, _, _, _}:
      again

def job_again(-t: P.Now, job: M.Job, -open: Maybe<&2, M.Held>, ok: Job(t, open, job)) ->
    Again(t, open, again_of(job)):
  match job:
    case M.Job{_, _, _, _}:
      (_, rest) = ok
      (_, again) = rest
      again

def enter_fits(-t: P.Now, place: Maybe<&2, Nat>, +job: M.Job, -open: Maybe<&2, M.Held>,
    ok: Job(t, open, job)) -> P.After(t, open, M.enter(P.world(t), place, job, open)):
  match place job:
    case Some{f} M.Job{_, _, _, _}:
      ({==}, ({==}, ok))
    case None{} M.Job{_, _, None{}, _}:
      ({==}, ({==}, ok))
    case None{} M.Job{+again, +path, Some{+version}, +work}:
      refuse_fits(t, again, open, M.Untouched{}, job_again(t, M.Job{again, path, Some{version}, work}, open, ok))

# A folder is as it was last written.
def here(-w: M.World, -e: Nat, -ed: M.Editor, -screen: M.Screen, +f: Nat, -now: M.Folder) ->
    {M.folder(M.changed(w, e, M.Effect{ed, M.Changed{f, now}, screen}), f) == now : M.Folder}:
  %Equal.sym(Bool, Nat.is_eq(f, f), True{}, F.eq_refl(f)) :
    {Bool.pick(M.Folder, _, now, M.folder(w, f)) == now : M.Folder}
  {==}

def lock_fits(-t: P.Now, holder: Maybe<&2, Nat>, -now: M.Folder, -job: M.Job, +f: Nat,
    -open: Maybe<&2, M.Held>, ok: Job(t, open, job)) ->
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
    allowed: Job(t, open, job), hold: P.Holding(P.world(t), f, P.me(t))) ->
    P.After(t, open, M.check(ok, M.Staging{job, f}, job, f, now, open)):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      ({==}, ({==}, (allowed, hold)))
    case False{} M.Job{+again, +path, +version, +work}:
      refuse_fits(t, again, open, M.Changed{f, M.unlocked(now)},
        job_again(t, M.Job{again, path, version, work}, open, allowed))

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
    allowed: Job(t, open, job), hold: {M.lock_of(now) == Some{P.me(t)} : Maybe<&2, Nat>}) ->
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

def recheck_fits(+w: M.World, -e: Nat, -step: M.Step, -before: List<&2, M.Step>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool, ok: Bool, job: M.Job, +f: Nat,
    -open: Maybe<&2, M.Held>, +same: {M.unchanged(w, job, f) == ok : Bool},
    allowed: Job(P.Now{w, e, step, before, screen, press, last, meddled}, open, job),
    hold: P.Holding(w, f, e), kept: P.Kept(P.version_of(job), M.kept_of(M.folder(w, f)))) ->
    P.After(P.Now{w, e, step, before, screen, press, last, meddled}, open,
      M.check(ok, M.Renaming{job, f}, job, f, M.folder(w, f), open)):
  match ok job:
    case True{} M.Job{+again, +path, +version, +work}:
      ({==}, ({==}, (allowed, (hold, (kept, (led(w, path, version, f, same),
        (found(w, path, version, f, same), Inl{found(w, path, version, f, same)})))))))
    case False{} M.Job{+again, +path, +version, +work}:
      refuse_fits(P.Now{w, e, step, before, screen, press, last, meddled}, again, open,
        M.Changed{f, M.unlocked(M.folder(w, f))},
        job_again(P.Now{w, e, step, before, screen, press, last, meddled},
          M.Job{again, path, version, work}, open, allowed))

def rename_fits(-t: P.Now, job: M.Job, there: Maybe<&2, M.Manifest>, -now: M.Folder, -f: Nat, -id: Nat,
    -open: Maybe<&2, M.Held>, allowed: Job(t, open, job)) ->
    P.After(t, open, M.rename(job, there, now, f, id, open)):
  match job there:
    case M.Job{+again, +path, None{}, +work} Some{_}:
      refuse_fits(t, again, open, M.Changed{f, M.unlocked(now)},
        job_again(t, M.Job{again, path, None{}, work}, open, allowed))
    case M.Job{_, _, None{}, _} None{}:
      ({==}, {==})
    case M.Job{_, _, Some{_}, _} _:
      ({==}, {==})

def going(w: M.World, +e: Nat, id: Nat, before: List<&2, M.Step>, screen: M.Screen, press: Maybe<&2, L.Press>,
    last: M.World, meddled: @x: Nat -> Bool) -> P.Now:
  P.Now{w, e, M.Go{e, id}, before, screen, press, last, meddled}

# The whole of `go`, once the project on the screen is the one the editor has.
def go_phase(+w: M.World, +e: Nat, -id: Nat, -before: List<&2, M.Step>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool, open: Maybe<&2, M.Held>,
    phase: M.Phase, ok: P.PhaseOk(phase, open, screen, press, w, e, last, meddled)) ->
    P.After(going(w, e, id, before, screen, press, last, meddled), open,
      M.go(w, e, id, M.Editor{open, phase})):
  match open phase:
    case _ M.Idle{}:
      ({==}, ok)
    case _ M.Asking{_, _}:
      ({==}, ok)
    case None{} M.Looking{_}:
      ({==}, {==})
    case Some{+held} M.Looking{+path}:
      (_, own) = ok
      look_again_fits(going(w, e, id, before, screen, press, last, meddled), M.own(w, held, path), M.look(w, path), held, path, own)
    case None{} M.Placing{_}:
      ({==}, {==})
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      (_, rest) = ok
      (allowed, own) = rest
      place_fits(going(w, e, id, before, screen, press, last, meddled), M.own(w, held, path), M.Job{again, path, version, work}, held, own, allowed)
    case +open M.Entering{+job}:
      (_, allowed) = ok
      enter_fits(going(w, e, id, before, screen, press, last, meddled), M.at(w, M.path_of(job)), job, open, allowed)
    case +open M.Locking{+job, +f}:
      (_, allowed) = ok
      lock_fits(going(w, e, id, before, screen, press, last, meddled), M.lock_of(M.folder(w, f)), M.folder(w, f), job, f, open, allowed)
    case +open M.Checking{+job, +f}:
      (_, rest) = ok
      (allowed, hold) = rest
      check_fits(going(w, e, id, before, screen, press, last, meddled), M.unchanged(w, job, f), job, f, M.folder(w, f), open, allowed, hold)
    case +open M.Staging{+job, +f}:
      (_, rest) = ok
      (allowed, hold) = rest
      stage_fits(going(w, e, id, before, screen, press, last, meddled), job, M.folder(w, f), f, open, allowed, hold)
    case +open M.Rechecking{+job, +f}:
      (_, rest) = ok
      (allowed, rest2) = rest
      (hold, kept) = rest2
      recheck_fits(w, e, M.Go{e, id}, before, screen, press, last, meddled, M.unchanged(w, job, f), job, f,
        open, {==}, allowed, hold, kept)
    case +open M.Renaming{+job, +f}:
      (_, rest) = ok
      (allowed, _) = rest
      rename_fits(going(w, e, id, before, screen, press, last, meddled), job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, open, allowed)

# Buttons. These look at what the user knows, so the project and the screen are the history's.
def pressing(w: M.World, +e: Nat, button: M.Button, before: List<&2, M.Step>, screen: M.Screen,
    press: Maybe<&2, L.Press>, last: M.World, meddled: @x: Nat -> Bool) -> P.Now:
  P.Now{w, e, M.Choose{e, button}, before, screen, press, last, meddled}

def Knows(-open: Maybe<&2, M.Held>, -before: List<&2, M.Step>, -e: Nat) -> Data:
  {open == L.project(before, e) : Maybe<&2, M.Held>}

def nothing_fits(-t: P.Now, -open: Maybe<&2, M.Held>, phase: M.Phase,
    ok: P.PhaseOk(phase, open, P.shows(t), P.pressed(False{}, t), P.world(t), P.me(t), P.before(t), x => P.since(t, x))) ->
    P.After(t, open, M.nothing(M.Editor{open, phase})):
  match phase:
    case M.Idle{}:
      ({==}, ok)
    case M.Asking{_, _}:
      ({==}, ok)
    case M.Looking{_}:
      ({==}, ok)
    case M.Placing{_}:
      ({==}, ok)
    case M.Entering{_}:
      ({==}, ok)
    case M.Locking{_, _}:
      ({==}, ok)
    case M.Checking{_, _}:
      ({==}, ok)
    case M.Staging{_, _}:
      ({==}, ok)
    case M.Rechecking{_, _}:
      ({==}, ok)
    case M.Renaming{M.Job{_, _, _, _}, _}:
      ({==}, ok)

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

# A Save of the open project is among the goals of a Save, a Save As and a Yes.
def save_own(held: M.Held, -before: List<&2, M.Step>, -e: Nat, same: Knows(Some{held}, before, e)) ->
    P.OwnOk(Some{held}, Some{L.Pressed{M.Save{}, before}}, e):
  match held:
    case M.Held{+path, +version, +work}:
      %same : P.Both(P.Among(L.Goal{path, Some{version}}, L.own(_)),
        {L.work_of(_) == Some{work} : Maybe<&2, M.Content>})
      (Inl{{==}}, {==})

def save_as_own(held: M.Held, -to: Nat, -before: List<&2, M.Step>, -e: Nat, same: Knows(Some{held}, before, e)) ->
    P.OwnOk(Some{held}, Some{L.Pressed{M.SaveAs{to}, before}}, e):
  match held:
    case M.Held{+path, +version, +work}:
      %same : P.Both(P.Among(L.Goal{path, Some{version}}, L.Goal{to, None{}} <> L.own(_)),
        {L.work_of(_) == Some{work} : Maybe<&2, M.Content>})
      (Inr{Inl{{==}}}, {==})

# After a question about what was found at `to`.
def yes_own(held: M.Held, -to: Nat, -found: Maybe<&2, M.Version>, -before: List<&2, M.Step>, -e: Nat,
    same: Knows(Some{held}, before, e), asked: {M.Asks{to, found} == L.screen(before, e) : M.Screen}) ->
    P.OwnOk(Some{held}, Some{L.Pressed{M.Yes{}, before}}, e):
  match held:
    case M.Held{+path, +version, +work}:
      %same : P.Both(P.Among(L.Goal{path, Some{version}},
          List.append(&2, L.Goal, L.agreed(L.screen(before, e)), L.own(_))),
        {L.work_of(_) == Some{work} : Maybe<&2, M.Content>})
      %asked : P.Both(P.Among(L.Goal{path, Some{version}},
          List.append(&2, L.Goal, L.agreed(_), L.own(Some{M.Held{path, version, work}}))),
        {L.work_of(Some{M.Held{path, version, work}}) == Some{work} : Maybe<&2, M.Content>})
      (Inr{Inl{{==}}}, {==})

def yes_goal(held: M.Held, -to: Nat, -found: Maybe<&2, M.Version>, -before: List<&2, M.Step>, -e: Nat,
    asked: {M.Asks{to, found} == L.screen(before, e) : M.Screen}) ->
    P.Among(L.Goal{to, found}, L.goals(Some{L.Pressed{M.Yes{}, before}}, e)):
  %asked : P.Among(L.Goal{to, found}, List.append(&2, L.Goal, L.agreed(_), L.own(L.project(before, e))))
  Inl{{==}}

def edit_fits(-t: P.Now, open: Maybe<&2, M.Held>, -work: Nat, ok: F.True_(P.calm(P.shows(t)))) ->
    P.After(t, open, M.edit(open, work)):
  match open:
    case None{}:
      ({==}, ok)
    case Some{M.Held{_, _, _}}:
      ({==}, {==})

# Placing a Save As that may replace `found` at `to`.
def placing_fits(-t: P.Now, held: M.Held, -to: Nat, -found: Maybe<&2, M.Version>,
    goal: P.Among(L.Goal{to, found}, L.goals(now(t), P.me(t))), +own: Own(t, held)) ->
    P.After(t, Some{held}, M.agree(held, to, found)):
  match held:
    case M.Held{_, _, _}:
      (_, wrote) = own
      ({==}, ({==}, ((goal, (wrote, own)), own)))

def save_as_fits(-w: M.World, -e: Nat, -to: Nat, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -last: M.World, -meddled: @x: Nat -> Bool, own: Bool, found: Maybe<&2, M.Version>, +held: M.Held,
    same: Knows(Some{held}, before, e)) ->
    P.After(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, last, meddled), Some{held},
      M.save_as(own, found, held, to)):
  match own found held:
    case True{} _ held:
      save_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, last, meddled), None{}, held,
        save_as_own(held, to, before, e, same))
    case False{} None{} M.Held{+path, +version, +work}:
      placing_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, last, meddled),
        M.Held{path, version, work}, to, None{}, Inl{{==}},
        save_as_own(M.Held{path, version, work}, to, before, e, same))
    case False{} Some{version} _:
      ask_fits(pressing(w, e, M.SaveAs{to}, before, L.screen(before, e), press, last, meddled), Some{version},
        held, to)

def choose_fits(+w: M.World, -e: Nat, +button: M.Button, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -last: M.World, -meddled: @x: Nat -> Bool, open: Maybe<&2, M.Held>, same: Knows(open, before, e),
    ok: F.True_(P.calm(L.screen(before, e)))) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open,
      M.choose(w, button, open)):
  match button open:
    case M.Edit{+work} +open:
      edit_fits(pressing(w, e, M.Edit{work}, before, L.screen(before, e), press, last, meddled), open, work, ok)
    case M.Open{+path} +open:
      open_fits(pressing(w, e, M.Open{path}, before, L.screen(before, e), press, last, meddled), M.look(w, path),
        path, open)
    case M.New{+path} _:
      ({==}, ({==}, (Inl{{==}}, ({==}, Unit{}))))
    case M.Save{} None{}:
      ({==}, ok)
    case M.Save{} Some{+held}:
      save_fits(pressing(w, e, M.Save{}, before, L.screen(before, e), press, last, meddled), None{}, held,
        save_own(held, before, e, same))
    case M.SaveAs{_} None{}:
      ({==}, ok)
    case M.SaveAs{+to} Some{+held}:
      save_as_fits(w, e, to, before, press, last, meddled, M.own(w, held, to), M.look(w, to), held, same)
    case M.Yes{} _:
      ({==}, ok)
    case M.No{} _:
      ({==}, ok)

def answer_fits(-w: M.World, -e: Nat, button: M.Button, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -last: M.World, -meddled: @x: Nat -> Bool, open: Maybe<&2, M.Held>, -to: Nat, -found: Maybe<&2, M.Version>,
    same: Knows(open, before, e), +ok: {L.screen(before, e) == M.Asks{to, found} : M.Screen}) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open,
      M.answer(button, open, to, found)):
  match button open:
    case M.Yes{} None{}:
      ({==}, ok)
    case M.Yes{} Some{+held}:
      -asked = {Equal.sym(M.Screen, L.screen(before, e), M.Asks{to, found}, ok) :
        {M.Asks{to, found} == L.screen(before, e) : M.Screen}}
      placing_fits(pressing(w, e, M.Yes{}, before, L.screen(before, e), press, last, meddled), held, to, found,
        yes_goal(held, to, found, before, e, Equal.sym(M.Screen, L.screen(before, e), M.Asks{to, found}, ok)),
        yes_own(held, to, found, before, e, same, Equal.sym(M.Screen, L.screen(before, e), M.Asks{to, found}, ok)))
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

def press_phase(+w: M.World, -e: Nat, +button: M.Button, -before: List<&2, M.Step>, -press: Maybe<&2, L.Press>,
    -last: M.World, -meddled: @x: Nat -> Bool, open: Maybe<&2, M.Held>, phase: M.Phase,
    same: Knows(open, before, e),
    ok: P.PhaseOk(phase, open, L.screen(before, e), press, w, e, last, meddled)) ->
    P.After(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open,
      M.press(w, M.Editor{open, phase}, button)):
  match phase:
    case M.Idle{}:
      choose_fits(w, e, button, before, press, last, meddled, open, same, ok)
    case M.Asking{+to, +found}:
      answer_fits(w, e, button, before, press, last, meddled, open, to, found, same, ok)
    case M.Looking{+a}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Looking{a}, ok)
    case M.Placing{+a}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Placing{a}, ok)
    case M.Entering{+a}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Entering{a}, ok)
    case M.Locking{+a, +b}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Locking{a, b}, ok)
    case M.Checking{+a, +b}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Checking{a, b}, ok)
    case M.Staging{+a, +b}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Staging{a, b}, ok)
    case M.Rechecking{+a, +b}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Rechecking{a, b}, ok)
    case M.Renaming{+a, +b}:
      nothing_fits(pressing(w, e, button, before, L.screen(before, e), press, last, meddled), open, M.Renaming{a, b}, ok)

# A step that fails, and a crash.
def break_phase(-w: M.World, -e: Nat, -before: List<&2, M.Step>, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -last: M.World, -meddled: @x: Nat -> Bool, -open: Maybe<&2, M.Held>,
    phase: M.Phase, ok: P.PhaseOk(phase, open, screen, press, w, e, last, meddled)) ->
    P.After(P.Now{w, e, M.Break{e}, before, screen, press, last, meddled}, open,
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
