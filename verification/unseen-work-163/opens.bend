import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P

# What an editor has open is a project that this build opens, and no save may replace a file that
# none may, such as a project from an earlier version.

def Opens(content: M.Content) -> Data:
  match content:
    case M.Project{_}:
      Unit
    case _:
      Empty

def NotBarred(content: M.Content) -> Data:
  match content:
    case M.Barred{_}:
      Empty
    case _:
      Unit

def of_version(version: M.Version) -> M.Content:
  match version:
    case M.Version{_, M.Manifest{_, content}}:
      content

def MayGo(version: Maybe<&2, M.Version>) -> Data:
  match version:
    case None{}:
      Unit
    case Some{version}:
      NotBarred(of_version(version))

def OpenHeld(open: Maybe<&2, M.Held>) -> Data:
  match open:
    case None{}:
      Unit
    case Some{M.Held{_, version, work}}:
      P.Both(Opens(of_version(version)), Opens(work))

def OpenJob(job: M.Job) -> Data:
  match job:
    case M.Job{_, _, version, work}:
      P.Both(MayGo(version), Opens(work))

def OpenPhase(phase: M.Phase) -> Data:
  match phase:
    case M.Idle{}:
      Unit
    case M.Asking{_, found}:
      MayGo(found)
    case M.Looking{_}:
      Unit
    case M.Placing{job}:
      OpenJob(job)
    case M.Entering{job}:
      OpenJob(job)
    case M.Locking{job, _}:
      OpenJob(job)
    case M.Checking{job, _}:
      OpenJob(job)
    case M.Staging{job, _}:
      OpenJob(job)
    case M.Rechecking{job, _}:
      OpenJob(job)
    case M.Renaming{job, _}:
      OpenJob(job)

def OpenEd(ed: M.Editor) -> Data:
  match ed:
    case M.Editor{open, phase}:
      P.Both(OpenHeld(open), OpenPhase(phase))

def editor_of(effect: M.Effect) -> M.Editor:
  match effect:
    case M.Effect{ed, _, _}:
      ed

def After(effect: M.Effect) -> Data:
  OpenEd(editor_of(effect))

def opens_goes(content: M.Content, ok: Opens(content)) -> NotBarred(content):
  match content:
    case M.Project{_}:
      Unit{}
    case M.Damaged{_}:
      Unit{}
    case M.Barred{_}:
      ok

def save_opens(again: Maybe<&2, Nat>, held: M.Held, ok: OpenHeld(Some{held})) -> After(M.save(again, held)):
  match held:
    case M.Held{_, +version, _}:
      (+opens, +work) = ok
      ((opens, work), (opens_goes(of_version(version), opens), work))

def ask_opens(found: Maybe<&2, M.Version>, -open: Maybe<&2, M.Held>, -path: Nat, ok: OpenHeld(open)) ->
    After(M.ask(found, open, path)):
  match found:
    case None{}:
      (ok, Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      (ok, Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      (ok, Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      (ok, Unit{})

def open_opens(found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>, ok: OpenHeld(open)) ->
    After(M.open(found, path, open)):
  match found:
    case None{}:
      (ok, Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      ((Unit{}, Unit{}), Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      (ok, Unit{})
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      (ok, Unit{})

def save_as_opens(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat, +ok: OpenHeld(Some{held})) ->
    After(M.save_as(own, found, held, path)):
  match own found held:
    case True{} _ held:
      save_opens(None{}, held, ok)
    case False{} None{} M.Held{_, +version, +work}:
      (ok, (Unit{}, P.right(Opens(of_version(version)), Opens(work), ok)))
    case False{} Some{version} held:
      ask_opens(Some{version}, Some{held}, path, ok)

def edit_opens(open: Maybe<&2, M.Held>, -work: Nat, ok: OpenHeld(open)) -> After(M.edit(open, work)):
  match open:
    case None{}:
      (Unit{}, Unit{})
    case Some{M.Held{_, +version, +old}}:
      ((P.left(Opens(of_version(version)), Opens(old), ok), Unit{}), Unit{})

def choose_opens(+w: M.World, button: M.Button, open: Maybe<&2, M.Held>, ok: OpenHeld(open)) ->
    After(M.choose(w, button, open)):
  match button open:
    case M.Edit{+work} open:
      edit_opens(open, work, ok)
    case M.Open{+path} +open:
      open_opens(M.look(w, path), path, open, ok)
    case M.New{_} _:
      (ok, (Unit{}, Unit{}))
    case M.Save{} None{}:
      (ok, Unit{})
    case M.Save{} Some{held}:
      save_opens(None{}, held, ok)
    case M.SaveAs{_} None{}:
      (ok, Unit{})
    case M.SaveAs{+path} Some{+held}:
      save_as_opens(M.own(w, held, path), M.look(w, path), held, path, ok)
    case M.Yes{} _:
      (ok, Unit{})
    case M.No{} _:
      (ok, Unit{})

def answer_opens(button: M.Button, open: Maybe<&2, M.Held>, -path: Nat, -found: Maybe<&2, M.Version>, +ok: OpenHeld(open),
    may: MayGo(found)) -> After(M.answer(button, open, path, found)):
  match button open:
    case M.Yes{} None{}:
      (ok, may)
    case M.Yes{} Some{M.Held{_, +version, +work}}:
      (ok, (may, P.right(Opens(of_version(version)), Opens(work), ok)))
    case M.No{} _:
      (ok, Unit{})
    case M.Edit{_} _:
      (ok, may)
    case M.Open{_} _:
      (ok, may)
    case M.New{_} _:
      (ok, may)
    case M.Save{} _:
      (ok, may)
    case M.SaveAs{_} _:
      (ok, may)

def press_opens(+w: M.World, ed: M.Editor, +button: M.Button, ok: OpenEd(ed)) -> After(M.press(w, ed, button)):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      (held, _) = ok
      choose_opens(w, button, open, held)
    case M.Editor{+open, M.Asking{+path, +found}}:
      (held, may) = ok
      answer_opens(button, open, path, found, held, may)
    case M.Editor{_, M.Looking{_}}:
      ok
    case M.Editor{_, M.Placing{_}}:
      ok
    case M.Editor{_, M.Entering{_}}:
      ok
    case M.Editor{_, M.Locking{_, _}}:
      ok
    case M.Editor{_, M.Checking{_, _}}:
      ok
    case M.Editor{_, M.Staging{_, _}}:
      ok
    case M.Editor{_, M.Rechecking{_, _}}:
      ok
    case M.Editor{_, M.Renaming{_, _}}:
      ok

def refuse_opens(again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, -disk: M.Disk, ok: OpenHeld(open)) ->
    After(M.refuse(again, open, disk)):
  match again:
    case None{}:
      (ok, Unit{})
    case Some{_}:
      (ok, Unit{})

def look_again_opens(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat, ok: OpenHeld(Some{held})) ->
    After(M.look_again.at(own, found, held, path)):
  match own:
    case True{}:
      save_opens(None{}, held, ok)
    case False{}:
      ask_opens(found, Some{held}, path, ok)

def place_opens(own: Bool, job: M.Job, held: M.Held, ok: OpenHeld(Some{held}), may: OpenJob(job)) ->
    After(M.place(own, job, held)):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_opens(again, held, ok)
    case False{} M.Job{_, _, _, _}:
      (ok, may)

def enter_opens(-w: M.World, place: Maybe<&2, Nat>, job: M.Job, -open: Maybe<&2, M.Held>, ok: OpenHeld(open), may: OpenJob(job)) ->
    After(M.enter(w, place, job, open)):
  match place job:
    case Some{_} M.Job{_, _, _, _}:
      (ok, may)
    case None{} M.Job{_, _, None{}, _}:
      (ok, may)
    case None{} M.Job{again, _, Some{_}, _}:
      refuse_opens(again, open, M.Untouched{}, ok)

def lock_opens(holder: Maybe<&2, Nat>, -e: Nat, -now: M.Folder, -job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>,
    ok: OpenHeld(open), may: OpenJob(job)) -> After(M.lock(holder, e, now, job, f, open)):
  match holder:
    case None{}:
      (ok, may)
    case Some{_}:
      (ok, Unit{})

def check_opens(good: Bool, -next: M.Phase, job: M.Job, -f: Nat, -now: M.Folder, -open: Maybe<&2, M.Held>,
    ok: OpenHeld(open), may: OpenPhase(next)) -> After(M.check(good, next, job, f, now, open)):
  match good job:
    case True{} M.Job{_, _, _, _}:
      (ok, may)
    case False{} M.Job{again, _, _, _}:
      refuse_opens(again, open, M.Changed{f, M.unlocked(now)}, ok)

def stage_opens(job: M.Job, -now: M.Folder, -f: Nat, -open: Maybe<&2, M.Held>, ok: OpenHeld(open), may: OpenJob(job)) ->
    After(M.stage(job, now, f, open)):
  match job:
    case M.Job{_, _, _, _}:
      (ok, may)

def rename_opens(job: M.Job, there: Maybe<&2, M.Manifest>, -now: M.Folder, -f: Nat, -id: Nat, -open: Maybe<&2, M.Held>,
    ok: OpenHeld(open), may: OpenJob(job)) -> After(M.rename(job, there, now, f, id, open)):
  match job there:
    case M.Job{again, _, None{}, _} Some{_}:
      refuse_opens(again, open, M.Changed{f, M.unlocked(now)}, ok)
    case M.Job{_, _, None{}, _} None{}:
      (_, +work) = may
      ((work, work), Unit{})
    case M.Job{_, _, Some{_}, _} _:
      (_, +work) = may
      ((work, work), Unit{})

def go_opens(+w: M.World, -e: Nat, -id: Nat, open: Maybe<&2, M.Held>, phase: M.Phase, +ok: OpenHeld(open),
    +may: OpenPhase(phase)) -> After(M.go(w, e, id, M.Editor{open, phase})):
  match open phase:
    case _ M.Idle{}:
      (ok, Unit{})
    case _ M.Asking{_, _}:
      (ok, may)
    case None{} M.Looking{_}:
      (Unit{}, Unit{})
    case Some{+held} M.Looking{+path}:
      look_again_opens(M.own(w, held, path), M.look(w, path), held, path, ok)
    case None{} M.Placing{_}:
      (Unit{}, Unit{})
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      place_opens(M.own(w, held, path), M.Job{again, path, version, work}, held, ok, may)
    case +open M.Entering{+job}:
      enter_opens(w, M.at(w, M.path_of(job)), job, open, ok, may)
    case +open M.Locking{+job, +f}:
      lock_opens(M.lock_of(M.folder(w, f)), e, M.folder(w, f), job, f, open, ok, may)
    case +open M.Checking{+job, +f}:
      check_opens(M.unchanged(w, job, f), M.Staging{job, f}, job, f, M.folder(w, f), open, ok, may)
    case +open M.Staging{+job, +f}:
      stage_opens(job, M.folder(w, f), f, open, ok, may)
    case +open M.Rechecking{+job, +f}:
      check_opens(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, M.folder(w, f), open, ok, may)
    case +open M.Renaming{+job, +f}:
      rename_opens(job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, open, ok, may)

def go_ed_opens(+w: M.World, -e: Nat, -id: Nat, ed: M.Editor, ok: OpenEd(ed)) -> After(M.go(w, e, id, ed)):
  match ed:
    case M.Editor{+open, +phase}:
      (held, may) = ok
      go_opens(w, e, id, open, phase, held, may)

def break_opens(-w: M.World, ed: M.Editor, ok: OpenEd(ed)) -> After(M.break(w, ed)):
  match ed:
    case M.Editor{_, M.Idle{}}:
      ok
    case M.Editor{_, M.Asking{_, _}}:
      ok
    case M.Editor{_, M.Looking{_}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Placing{_}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Entering{_}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Locking{_, _}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Checking{_, _}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Staging{_, _}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Rechecking{_, _}}:
      (held, _) = ok
      (held, Unit{})
    case M.Editor{_, M.Renaming{_, _}}:
      (held, _) = ok
      (held, Unit{})

def crash_opens(-w: M.World, ed: M.Editor) -> After(M.crash(w, ed)):
  match ed:
    case M.Editor{_, _}:
      (Unit{}, Unit{})

# After every history, for every editor.
def picked(mine: Bool, -new: M.Editor, -old: M.Editor, new_: OpenEd(new), old_: OpenEd(old)) ->
    OpenEd(Bool.pick(M.Editor, mine, new, old)):
  match mine:
    case True{}:
      new_
    case False{}:
      old_

def step_opens(effect: M.Effect, -w: M.World, +x: Nat, +e: Nat, new: After(effect), old: OpenEd(M.editor(w, e))) ->
    OpenEd(M.editor(M.changed(w, x, effect), e)):
  match effect:
    case M.Effect{+ed, _, _}:
      picked(Nat.is_eq(x, e), ed, M.editor(w, e), new, old)

def opens(history: List<&2, M.Step>, +e: Nat) -> OpenEd(M.editor(M.run(history), e)):
  match history:
    case Nil{}:
      (Unit{}, Unit{})
    case Con{M.Choose{+x, +button}, +before}:
      +w = {M.run(before) : M.World}
      step_opens(M.press(w, M.editor(w, x), button), w, x, e, press_opens(w, M.editor(w, x), button, opens(before, x)),
        opens(before, e))
    case Con{M.Go{+x, +id}, +before}:
      +w = {M.run(before) : M.World}
      step_opens(M.go(w, x, id, M.editor(w, x)), w, x, e, go_ed_opens(w, x, id, M.editor(w, x), opens(before, x)),
        opens(before, e))
    case Con{M.Break{+x}, +before}:
      +w = {M.run(before) : M.World}
      step_opens(M.break(w, M.editor(w, x)), w, x, e, break_opens(w, M.editor(w, x), opens(before, x)), opens(before, e))
    case Con{M.Crash{+x}, +before}:
      +w = {M.run(before) : M.World}
      step_opens(M.crash(w, M.editor(w, x)), w, x, e, crash_opens(w, M.editor(w, x)), opens(before, e))
    case Con{M.Rewrite{_, _}, +before}:
      opens(before, e)
    case Con{M.Repoint{_, _}, +before}:
      opens(before, e)

# So the copy that a save keeps of an unreadable file is all that a law can ask for.
def copied(version: Maybe<&2, M.Version>, -copies: List<&2, M.Content>, may: MayGo(version), kept: P.Kept(version, copies)) ->
    L.Copied(version, copies):
  match version:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      kept
    case Some{M.Version{_, M.Manifest{_, M.Barred{+bytes}}}}:
      Empty.absurd(L.Holds(M.Barred{bytes}, copies), may)
