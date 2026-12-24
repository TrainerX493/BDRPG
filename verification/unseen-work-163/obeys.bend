import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# An editor opens or changes a project only with its user's button for that, and it is gone only
# after a crash. No other step shows any of these.

def is_plain(screen: M.Screen) -> Bool:
  match screen:
    case M.Editing{_}:
      False{}
    case M.Opened{_, _}:
      False{}
    case M.Gone{}:
      False{}
    case _:
      True{}

def Plain(-effect: M.Effect) -> Data:
  F.True_(is_plain(M.screen_of(effect)))

def Obeys(effect: M.Effect, step: M.Step) -> Type:
  L.Obeys(M.screen_of(effect), step)

def plain_screen(screen: M.Screen, -step: M.Step, plain: F.True_(is_plain(screen))) -> L.Obeys(screen, step):
  match screen:
    case M.Same{}:
      Unit{}
    case M.Asks{_, _}:
      Unit{}
    case M.Saving{}:
      Unit{}
    case M.Saved{_, _}:
      Unit{}
    case M.Stopped{}:
      Unit{}
    case M.Editing{+work}:
      Empty.absurd(L.Obeys(M.Editing{work}, step), F.never(plain))
    case M.Opened{+path, +version}:
      Empty.absurd(L.Obeys(M.Opened{path, version}, step), F.never(plain))
    case M.Gone{}:
      Empty.absurd(L.Obeys(M.Gone{}, step), F.never(plain))

def plain_obeys(+effect: M.Effect, -step: M.Step, plain: Plain(effect)) -> Obeys(effect, step):
  plain_screen(M.screen_of(effect), step, plain)

def save_plain(again: Maybe<&2, Nat>, held: M.Held) -> Plain(M.save(again, held)):
  match held:
    case M.Held{_, _, _}:
      {==}

def ask_plain(found: Maybe<&2, M.Version>, -open: Maybe<&2, M.Held>, -path: Nat) -> Plain(M.ask(found, open, path)):
  match found:
    case None{}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      {==}

def save_as_plain(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat) -> Plain(M.save_as(own, found, held, path)):
  match own found held:
    case True{} _ held:
      save_plain(None{}, held)
    case False{} None{} M.Held{_, _, _}:
      {==}
    case False{} Some{version} held:
      ask_plain(Some{version}, Some{held}, path)

# The two buttons that change the project on the screen.
def edit_obeys(open: Maybe<&2, M.Held>, -work: Nat, -e: Nat) -> Obeys(M.edit(open, work), M.Choose{e, M.Edit{work}}):
  match open:
    case None{}:
      Unit{}
    case Some{M.Held{_, _, _}}:
      {==}

def open_obeys(found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>, -e: Nat) ->
    Obeys(M.open(found, path, open), M.Choose{e, M.Open{path}}):
  match found:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def choose_obeys(+w: M.World, -e: Nat, button: M.Button, open: Maybe<&2, M.Held>) ->
    Obeys(M.choose(w, button, open), M.Choose{e, button}):
  match button open:
    case M.Edit{+work} +open:
      edit_obeys(open, work, e)
    case M.Open{+path} +open:
      open_obeys(M.look(w, path), path, open, e)
    case M.New{_} _:
      Unit{}
    case M.Save{} None{}:
      Unit{}
    case M.Save{} Some{+held}:
      plain_obeys(M.save(None{}, held), M.Choose{e, M.Save{}}, save_plain(None{}, held))
    case M.SaveAs{_} None{}:
      Unit{}
    case M.SaveAs{+path} Some{+held}:
      plain_obeys(M.save_as(M.own(w, held, path), M.look(w, path), held, path), M.Choose{e, M.SaveAs{path}},
        save_as_plain(M.own(w, held, path), M.look(w, path), held, path))
    case M.Yes{} _:
      Unit{}
    case M.No{} _:
      Unit{}

def answer_plain(button: M.Button, open: Maybe<&2, M.Held>, -path: Nat, -found: Maybe<&2, M.Version>) ->
    Plain(M.answer(button, open, path, found)):
  match button open:
    case M.Yes{} None{}:
      {==}
    case M.Yes{} Some{M.Held{_, _, _}}:
      {==}
    case M.No{} _:
      {==}
    case M.Edit{_} _:
      {==}
    case M.Open{_} _:
      {==}
    case M.New{_} _:
      {==}
    case M.Save{} _:
      {==}
    case M.SaveAs{_} _:
      {==}

def press_obeys(+w: M.World, -e: Nat, +button: M.Button, ed: M.Editor) -> Obeys(M.press(w, ed, button), M.Choose{e, button}):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      choose_obeys(w, e, button, open)
    case M.Editor{+open, M.Asking{+path, +found}}:
      plain_obeys(M.answer(button, open, path, found), M.Choose{e, button}, answer_plain(button, open, path, found))
    case M.Editor{_, M.Looking{_}}:
      Unit{}
    case M.Editor{_, M.Placing{_}}:
      Unit{}
    case M.Editor{_, M.Entering{_}}:
      Unit{}
    case M.Editor{_, M.Locking{_, _}}:
      Unit{}
    case M.Editor{_, M.Checking{_, _}}:
      Unit{}
    case M.Editor{_, M.Staging{_, _}}:
      Unit{}
    case M.Editor{_, M.Rechecking{_, _}}:
      Unit{}
    case M.Editor{_, M.Renaming{_, _}}:
      Unit{}

def refuse_plain(again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, -disk: M.Disk) -> Plain(M.refuse(again, open, disk)):
  match again:
    case None{}:
      {==}
    case Some{_}:
      {==}

def look_again_plain(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat) ->
    Plain(M.look_again.at(own, found, held, path)):
  match own:
    case True{}:
      save_plain(None{}, held)
    case False{}:
      ask_plain(found, Some{held}, path)

def place_plain(own: Bool, job: M.Job, held: M.Held) -> Plain(M.place(own, job, held)):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_plain(again, held)
    case False{} M.Job{_, _, _, _}:
      {==}

def enter_plain(-w: M.World, place: Maybe<&2, Nat>, job: M.Job, -open: Maybe<&2, M.Held>) -> Plain(M.enter(w, place, job, open)):
  match place job:
    case Some{_} M.Job{_, _, _, _}:
      {==}
    case None{} M.Job{_, _, None{}, _}:
      {==}
    case None{} M.Job{again, _, Some{_}, _}:
      refuse_plain(again, open, M.Untouched{})

def lock_plain(holder: Maybe<&2, Nat>, -e: Nat, -now: M.Folder, -job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>) ->
    Plain(M.lock(holder, e, now, job, f, open)):
  match holder:
    case None{}:
      {==}
    case Some{_}:
      {==}

def check_plain(ok: Bool, -next: M.Phase, job: M.Job, -f: Nat, -now: M.Folder, -open: Maybe<&2, M.Held>) ->
    Plain(M.check(ok, next, job, f, now, open)):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      {==}
    case False{} M.Job{again, _, _, _}:
      refuse_plain(again, open, M.Changed{f, M.unlocked(now)})

def stage_plain(job: M.Job, -now: M.Folder, -f: Nat, -open: Maybe<&2, M.Held>) -> Plain(M.stage(job, now, f, open)):
  match job:
    case M.Job{_, _, _, _}:
      {==}

def rename_plain(job: M.Job, there: Maybe<&2, M.Manifest>, -now: M.Folder, -f: Nat, -id: Nat, -open: Maybe<&2, M.Held>) ->
    Plain(M.rename(job, there, now, f, id, open)):
  match job there:
    case M.Job{again, _, None{}, _} Some{_}:
      refuse_plain(again, open, M.Changed{f, M.unlocked(now)})
    case M.Job{_, _, None{}, _} None{}:
      {==}
    case M.Job{_, _, Some{_}, _} _:
      {==}

def go_plain(+w: M.World, -e: Nat, -id: Nat, ed: M.Editor) -> Plain(M.go(w, e, id, ed)):
  match ed:
    case M.Editor{_, M.Idle{}}:
      {==}
    case M.Editor{_, M.Asking{_, _}}:
      {==}
    case M.Editor{None{}, M.Looking{_}}:
      {==}
    case M.Editor{Some{+held}, M.Looking{+path}}:
      look_again_plain(M.own(w, held, path), M.look(w, path), held, path)
    case M.Editor{None{}, M.Placing{_}}:
      {==}
    case M.Editor{Some{+held}, M.Placing{M.Job{+again, +path, +version, +work}}}:
      place_plain(M.own(w, held, path), M.Job{again, path, version, work}, held)
    case M.Editor{+open, M.Entering{+job}}:
      enter_plain(w, M.at(w, M.path_of(job)), job, open)
    case M.Editor{+open, M.Locking{+job, +f}}:
      lock_plain(M.lock_of(M.folder(w, f)), e, M.folder(w, f), job, f, open)
    case M.Editor{+open, M.Checking{+job, +f}}:
      check_plain(M.unchanged(w, job, f), M.Staging{job, f}, job, f, M.folder(w, f), open)
    case M.Editor{+open, M.Staging{+job, +f}}:
      stage_plain(job, M.folder(w, f), f, open)
    case M.Editor{+open, M.Rechecking{+job, +f}}:
      check_plain(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, M.folder(w, f), open)
    case M.Editor{+open, M.Renaming{+job, +f}}:
      rename_plain(job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, open)

def break_plain(-w: M.World, ed: M.Editor) -> Plain(M.break(w, ed)):
  match ed:
    case M.Editor{_, M.Idle{}}:
      {==}
    case M.Editor{_, M.Asking{_, _}}:
      {==}
    case M.Editor{_, M.Looking{_}}:
      {==}
    case M.Editor{_, M.Placing{_}}:
      {==}
    case M.Editor{_, M.Entering{_}}:
      {==}
    case M.Editor{_, M.Locking{_, _}}:
      {==}
    case M.Editor{_, M.Checking{_, _}}:
      {==}
    case M.Editor{_, M.Staging{_, _}}:
      {==}
    case M.Editor{_, M.Rechecking{_, _}}:
      {==}
    case M.Editor{_, M.Renaming{_, _}}:
      {==}

def go_obeys(+w: M.World, +e: Nat, +id: Nat, +ed: M.Editor) -> Obeys(M.go(w, e, id, ed), M.Go{e, id}):
  plain_obeys(M.go(w, e, id, ed), M.Go{e, id}, go_plain(w, e, id, ed))

def break_obeys(+w: M.World, -e: Nat, +ed: M.Editor) -> Obeys(M.break(w, ed), M.Break{e}):
  plain_obeys(M.break(w, ed), M.Break{e}, break_plain(w, ed))

def crash_obeys(-w: M.World, -e: Nat, ed: M.Editor) -> Obeys(M.crash(w, ed), M.Crash{e}):
  match ed:
    case M.Editor{_, _}:
      Unit{}
