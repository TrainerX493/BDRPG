import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P

# An editor opens or changes a project only with its user's button for that, asks only about the
# place that its save is for, and is gone only after a crash. No other step shows any of these.

def is_plain(screen: M.Screen) -> Bool:
  match screen:
    case M.Editing{_}:
      False{}
    case M.Opened{_, _}:
      False{}
    case M.Gone{}:
      False{}
    case M.Asks{_, _}:
      False{}
    case _:
      True{}

def Plain(-effect: M.Effect) -> Data:
  F.True_(is_plain(M.screen_of(effect)))

def Obeys(effect: M.Effect, step: M.Step, place: Maybe<&2, Nat>) -> Type:
  L.Obeys(M.screen_of(effect), step, place)

def plain_screen(screen: M.Screen, -step: M.Step, -place: Maybe<&2, Nat>, plain: F.True_(is_plain(screen))) ->
    L.Obeys(screen, step, place):
  match screen:
    case M.Same{}:
      Unit{}
    case M.Asks{+path, +found}:
      Empty.absurd(L.Obeys(M.Asks{path, found}, step, place), F.never(plain))
    case M.Saving{}:
      Unit{}
    case M.Saved{_, _}:
      Unit{}
    case M.Stopped{}:
      Unit{}
    case M.Editing{+work}:
      Empty.absurd(L.Obeys(M.Editing{work}, step, place), F.never(plain))
    case M.Opened{+path, +version}:
      Empty.absurd(L.Obeys(M.Opened{path, version}, step, place), F.never(plain))
    case M.Gone{}:
      Empty.absurd(L.Obeys(M.Gone{}, step, place), F.never(plain))

def plain_obeys(+effect: M.Effect, -step: M.Step, -place: Maybe<&2, Nat>, plain: Plain(effect)) -> Obeys(effect, step, place):
  plain_screen(M.screen_of(effect), step, place, plain)

def save_plain(again: Maybe<&2, Nat>, held: M.Held) -> Plain(M.save(again, held)):
  match held:
    case M.Held{_, _, _}:
      {==}

# A question is about the place that it was given.
def ask_there(found: Maybe<&2, M.Version>, -open: Maybe<&2, M.Held>, -path: Nat, -step: M.Step, -place: Maybe<&2, Nat>,
    there: {place == Some{path} : Maybe<&2, Nat>}) -> Obeys(M.ask(found, open, path), step, place):
  match found:
    case None{}:
      there
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      there
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      there
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def save_as_obeys(own: Bool, found: Maybe<&2, M.Version>, +held: M.Held, -path: Nat, -e: Nat) ->
    Obeys(M.save_as(own, found, held, path), M.Choose{e, M.SaveAs{path}}, Some{path}):
  match own found held:
    case True{} _ +held:
      plain_obeys(M.save(None{}, held), M.Choose{e, M.SaveAs{path}}, Some{path}, save_plain(None{}, held))
    case False{} None{} M.Held{_, _, _}:
      Unit{}
    case False{} Some{+version} +held:
      ask_there(Some{version}, Some{held}, path, M.Choose{e, M.SaveAs{path}}, Some{path}, {==})

# What phases.bend knows about the place of a Save As says what the law asks.
def path_of(choice: Maybe<&2, P.Choice>) -> Maybe<&2, Nat>:
  match choice:
    case None{}:
      None{}
    case Some{P.Choice{_, path}}:
      Some{path}

def asked_same(screen: M.Screen, -project: Maybe<&2, M.Held>) ->
    {path_of(P.asked(screen, project)) == L.place.first(L.agreed(screen, Nil{}, project)) : Maybe<&2, Nat>}:
  match screen:
    case M.Asks{_, _}:
      {==}
    case M.Same{}:
      {==}
    case M.Editing{_}:
      {==}
    case M.Opened{_, _}:
      {==}
    case M.Saving{}:
      {==}
    case M.Saved{_, _}:
      {==}
    case M.Stopped{}:
      {==}
    case M.Gone{}:
      {==}

def Placed(-press: Maybe<&2, L.Press>, -e: Nat, -choice: P.Choice) -> Data:
  {L.place(press, e) == path_of(Some{choice}) : Maybe<&2, Nat>}

def placed(press: Maybe<&2, L.Press>, +e: Nat, -choice: P.Choice, chose: {P.chosen(press, e) == Some{choice} : Maybe<&2, P.Choice>}) ->
    Placed(press, e, choice):
  match press:
    case None{}:
      P.not_chosen(Placed(None{}, e, choice), choice, chose)
    case Some{L.Pressed{M.Yes{}, +before}}:
      %asked_same(L.screen(before, e), L.project(before, e)) : {_ == path_of(Some{choice}) : Maybe<&2, Nat>}
      Equal.cong(Maybe<&2, P.Choice>, Maybe<&2, Nat>, c => path_of(c), P.asked(L.screen(before, e), L.project(before, e)), Some{choice}, chose)
    case Some{L.Pressed{M.SaveAs{+path}, +before}}:
      Equal.cong(Maybe<&2, P.Choice>, Maybe<&2, Nat>, c => path_of(c), Some{P.Choice{L.project(before, e), path}}, Some{choice}, chose)
    case Some{L.Pressed{M.Save{}, +before}}:
      P.not_chosen(Placed(Some{L.Pressed{M.Save{}, before}}, e, choice), choice, chose)
    case Some{L.Pressed{M.New{+to}, +before}}:
      P.not_chosen(Placed(Some{L.Pressed{M.New{to}, before}}, e, choice), choice, chose)
    case Some{L.Pressed{M.Edit{+work}, +before}}:
      P.not_chosen(Placed(Some{L.Pressed{M.Edit{work}, before}}, e, choice), choice, chose)
    case Some{L.Pressed{M.Open{+to}, +before}}:
      P.not_chosen(Placed(Some{L.Pressed{M.Open{to}, before}}, e, choice), choice, chose)
    case Some{L.Pressed{M.No{}, +before}}:
      P.not_chosen(Placed(Some{L.Pressed{M.No{}, before}}, e, choice), choice, chose)

# The two buttons that change the project on the screen.
def edit_obeys(open: Maybe<&2, M.Held>, -work: Nat, -e: Nat, -place: Maybe<&2, Nat>) ->
    Obeys(M.edit(open, work), M.Choose{e, M.Edit{work}}, place):
  match open:
    case None{}:
      Unit{}
    case Some{M.Held{_, _, _}}:
      {==}

def open_obeys(found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>, -e: Nat, -place: Maybe<&2, Nat>) ->
    Obeys(M.open(found, path, open), M.Choose{e, M.Open{path}}, place):
  match found:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def choose_obeys(+w: M.World, +e: Nat, button: M.Button, open: Maybe<&2, M.Held>, -before: List<&2, M.Step>) ->
    Obeys(M.choose(w, button, open), M.Choose{e, button}, L.place(Some{L.Pressed{button, before}}, e)):
  match button open:
    case M.Edit{+work} +open:
      edit_obeys(open, work, e, None{})
    case M.Open{+path} +open:
      open_obeys(M.look(w, path), path, open, e, None{})
    case M.New{_} _:
      Unit{}
    case M.Save{} None{}:
      Unit{}
    case M.Save{} Some{+held}:
      plain_obeys(M.save(None{}, held), M.Choose{e, M.Save{}}, L.place(Some{L.Pressed{M.Save{}, before}}, e), save_plain(None{}, held))
    case M.SaveAs{_} None{}:
      Unit{}
    case M.SaveAs{+path} Some{+held}:
      save_as_obeys(M.own(w, held, path), M.look(w, path), held, path, e)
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

def press_obeys(+w: M.World, +e: Nat, +button: M.Button, ed: M.Editor, -before: List<&2, M.Step>) ->
    Obeys(M.press(w, ed, button), M.Choose{e, button}, L.place(Some{L.Pressed{button, before}}, e)):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      choose_obeys(w, e, button, open, before)
    case M.Editor{+open, M.Asking{+path, +found}}:
      plain_obeys(M.answer(button, open, path, found), M.Choose{e, button}, L.place(Some{L.Pressed{button, before}}, e), answer_plain(button, open, path, found))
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

def look_again_obeys(own: Bool, found: Maybe<&2, M.Version>, +held: M.Held, -path: Nat, -step: M.Step,
    -place: Maybe<&2, Nat>, there: {place == Some{path} : Maybe<&2, Nat>}) -> Obeys(M.look_again.at(own, found, held, path), step, place):
  match own:
    case True{}:
      plain_obeys(M.save(None{}, held), step, place, save_plain(None{}, held))
    case False{}:
      ask_there(found, Some{held}, path, step, place, there)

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

def go_phase(+w: M.World, +e: Nat, +id: Nat, open: Maybe<&2, M.Held>, phase: M.Phase, -screen: M.Screen, +press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.PhaseOk(phase, open, screen, press, moments, w, e, last, slipped)) ->
    Obeys(M.go(w, e, id, M.Editor{open, phase}), M.Go{e, id}, L.place(press, e)):
  match open phase:
    case _ M.Idle{}:
      Unit{}
    case _ M.Asking{_, _}:
      Unit{}
    case None{} M.Looking{_}:
      Unit{}
    case Some{+held} M.Looking{+path}:
      (_, chose) = ok
      look_again_obeys(M.own(w, held, path), M.look(w, path), held, path, M.Go{e, id}, L.place(press, e),
        placed(press, e, P.Choice{Some{held}, path}, chose))
    case None{} M.Placing{_}:
      Unit{}
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      plain_obeys(M.place(M.own(w, held, path), M.Job{again, path, version, work}, held), M.Go{e, id}, L.place(press, e),
        place_plain(M.own(w, held, path), M.Job{again, path, version, work}, held))
    case +open M.Entering{+job}:
      plain_obeys(M.enter(w, M.at(w, M.path_of(job)), job, open), M.Go{e, id}, L.place(press, e),
        enter_plain(w, M.at(w, M.path_of(job)), job, open))
    case +open M.Locking{+job, +f}:
      plain_obeys(M.lock(M.lock_of(M.folder(w, f)), e, M.folder(w, f), job, f, open), M.Go{e, id}, L.place(press, e),
        lock_plain(M.lock_of(M.folder(w, f)), e, M.folder(w, f), job, f, open))
    case +open M.Checking{+job, +f}:
      plain_obeys(M.check(M.unchanged(w, job, f), M.Staging{job, f}, job, f, M.folder(w, f), open), M.Go{e, id}, L.place(press, e),
        check_plain(M.unchanged(w, job, f), M.Staging{job, f}, job, f, M.folder(w, f), open))
    case +open M.Staging{+job, +f}:
      plain_obeys(M.stage(job, M.folder(w, f), f, open), M.Go{e, id}, L.place(press, e),
        stage_plain(job, M.folder(w, f), f, open))
    case +open M.Rechecking{+job, +f}:
      plain_obeys(M.check(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, M.folder(w, f), open), M.Go{e, id}, L.place(press, e),
        check_plain(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, M.folder(w, f), open))
    case +open M.Renaming{+job, +f}:
      plain_obeys(M.rename(job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, open), M.Go{e, id}, L.place(press, e),
        rename_plain(job, M.file_of(M.folder(w, f)), M.folder(w, f), f, id, open))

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

def go_obeys(+w: M.World, +e: Nat, +id: Nat, ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, +press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.Fits(ed, project, screen, press, moments, w, e, last, slipped)) -> Obeys(M.go(w, e, id, ed), M.Go{e, id}, L.place(press, e)):
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      go_phase(w, e, id, open, phase, screen, press, moments, last, slipped, rest)

def break_obeys(+w: M.World, -e: Nat, +ed: M.Editor, -place: Maybe<&2, Nat>) -> Obeys(M.break(w, ed), M.Break{e}, place):
  plain_obeys(M.break(w, ed), M.Break{e}, place, break_plain(w, ed))

def crash_obeys(-w: M.World, -e: Nat, ed: M.Editor, -place: Maybe<&2, Nat>) -> Obeys(M.crash(w, ed), M.Crash{e}, place):
  match ed:
    case M.Editor{_, _}:
      Unit{}
