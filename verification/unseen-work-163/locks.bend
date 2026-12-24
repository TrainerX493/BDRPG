import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P

# Who may touch what: an editor changes a folder only while it holds its lock, or to take a
# free lock, and it changes the project file only when it says Saved.

# The folder that an editor in this phase has locked.
def works(phase: M.Phase) -> Maybe<&2, Nat>:
  match phase:
    case M.Checking{_, f}:
      Some{f}
    case M.Staging{_, f}:
      Some{f}
    case M.Rechecking{_, f}:
      Some{f}
    case M.Renaming{_, f}:
      Some{f}
    case _:
      None{}

def phase_of(ed: M.Editor) -> M.Phase:
  match ed:
    case M.Editor{_, phase}:
      phase

def Works(-phase: M.Phase, -f: Maybe<&2, Nat>) -> Data:
  {works(phase) == f : Maybe<&2, Nat>}

def Locked(-folder: M.Folder, -by: Maybe<&2, Nat>) -> Data:
  {M.lock_of(folder) == by : Maybe<&2, Nat>}

def SameFile(-a: M.Folder, -b: M.Folder) -> Data:
  {M.file_of(a) == M.file_of(b) : Maybe<&2, M.Manifest>}

def Unsaved(screen: M.Screen, claim: Data) -> Data:
  match screen:
    case M.Saved{_, _}:
      Unit
    case _:
      claim

def is_saved(screen: M.Screen) -> Bool:
  match screen:
    case M.Saved{_, _}:
      True{}
    case _:
      False{}

def TameDisk(disk: M.Disk, -ed: M.Editor, -screen: M.Screen, -w: M.World, -e: Nat, -phase: M.Phase) -> Data:
  match disk:
    case M.Changed{+g, +now}:
      P.Both(P.One(P.Both(Works(phase, None{}), Locked(M.folder(w, g), None{})),
          P.Both(Works(phase, Some{g}), Locked(M.folder(w, g), Some{e}))),
        P.Both(P.One(Locked(now, None{}), P.Both(Locked(now, Some{e}), Works(phase_of(ed), Some{g}))),
          Unsaved(screen, SameFile(now, M.folder(w, g)))))
    case _:
      P.Both(Works(phase_of(ed), works(phase)), {is_saved(screen) == False{} : Bool})

def Tame(effect: M.Effect, -w: M.World, -e: Nat, -phase: M.Phase) -> Data:
  match effect:
    case M.Effect{ed, disk, screen}:
      TameDisk(disk, ed, screen, w, e, phase)

# Steps that change no folder, hold no lock afterwards and don't say Saved.
def light.disk(disk: M.Disk) -> Bool:
  match disk:
    case M.Changed{_, _}:
      False{}
    case _:
      True{}

def light(effect: M.Effect) -> Bool:
  match effect:
    case M.Effect{M.Editor{_, phase}, disk, screen}:
      Bool.and(light.disk(disk), Bool.and(Maybe.is_none(&2, Nat, works(phase)), Bool.not(is_saved(screen))))

def Light(-effect: M.Effect) -> Data:
  F.True_(light(effect))

def save_light(again: Maybe<&2, Nat>, held: M.Held) -> Light(M.save(again, held)):
  match held:
    case M.Held{_, _, _}:
      {==}

def ask_light(found: Maybe<&2, M.Version>, -open: Maybe<&2, M.Held>, -path: Nat) -> Light(M.ask(found, open, path)):
  match found:
    case None{}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      {==}

def open_light(found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>) -> Light(M.open(found, path, open)):
  match found:
    case None{}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      {==}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      {==}

def look_again_light(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat) ->
    Light(M.look_again.at(own, found, held, path)):
  match own:
    case True{}:
      save_light(None{}, held)
    case False{}:
      ask_light(found, Some{held}, path)

def place_light(own: Bool, job: M.Job, held: M.Held) -> Light(M.place(own, job, held)):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_light(again, held)
    case False{} M.Job{_, _, _, _}:
      {==}

def enter_light(-w: M.World, place: Maybe<&2, Nat>, job: M.Job, -open: Maybe<&2, M.Held>) ->
    Light(M.enter(w, place, job, open)):
  match place job:
    case Some{_} M.Job{_, _, _, _}:
      {==}
    case None{} M.Job{_, _, None{}, _}:
      {==}
    case None{} M.Job{None{}, _, Some{_}, _}:
      {==}
    case None{} M.Job{Some{_}, _, Some{_}, _}:
      {==}

def save_as_light(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -to: Nat) ->
    Light(M.save_as(own, found, held, to)):
  match own found held:
    case True{} _ held:
      save_light(None{}, held)
    case False{} None{} M.Held{_, _, _}:
      {==}
    case False{} Some{version} _:
      ask_light(Some{version}, Some{held}, to)

def choose_light(+w: M.World, button: M.Button, open: Maybe<&2, M.Held>) -> Light(M.choose(w, button, open)):
  match button open:
    case M.Edit{_} None{}:
      {==}
    case M.Edit{_} Some{M.Held{_, _, _}}:
      {==}
    case M.Open{+path} +open:
      open_light(M.look(w, path), path, open)
    case M.New{_} _:
      {==}
    case M.Save{} None{}:
      {==}
    case M.Save{} Some{held}:
      save_light(None{}, held)
    case M.SaveAs{_} None{}:
      {==}
    case M.SaveAs{+to} Some{+held}:
      save_as_light(M.own(w, held, to), M.look(w, to), held, to)
    case M.Yes{} _:
      {==}
    case M.No{} _:
      {==}

def answer_light(button: M.Button, open: Maybe<&2, M.Held>, -to: Nat, -found: Maybe<&2, M.Version>) ->
    Light(M.answer(button, open, to, found)):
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

def none_true(m: Maybe<&2, Nat>, h: F.True_(Maybe.is_none(&2, Nat, m))) -> {m == None{} : Maybe<&2, Nat>}:
  match m:
    case None{}:
      {==}
    case Some{x}:
      Empty.absurd({Some{x} == None{} : Maybe<&2, Nat>}, F.never(h))

def not_true(b: Bool, h: F.True_(Bool.not(b))) -> {b == False{} : Bool}:
  match b:
    case False{}:
      {==}
    case True{}:
      Empty.absurd({True{} == False{} : Bool}, F.never(h))

def light_facts(+next: M.Phase, +screen: M.Screen, -phase: M.Phase, free: Works(phase, None{}),
    +ok: F.True_(Bool.and(Maybe.is_none(&2, Nat, works(next)), Bool.not(is_saved(screen))))) ->
    P.Both(Works(next, works(phase)), {is_saved(screen) == False{} : Bool}):
  (Equal.trans(Maybe<&2, Nat>, works(next), None{}, works(phase),
      none_true(works(next), F.first(Maybe.is_none(&2, Nat, works(next)), Bool.not(is_saved(screen)), ok)),
      Equal.sym(Maybe<&2, Nat>, works(phase), None{}, free)),
    not_true(is_saved(screen), F.second(Maybe.is_none(&2, Nat, works(next)), Bool.not(is_saved(screen)), ok)))

# A light step of an editor without a lock is tame.
def light_tame(effect: M.Effect, -w: M.World, -e: Nat, -phase: M.Phase, free: Works(phase, None{}),
    ok: Light(effect)) -> Tame(effect, w, e, phase):
  match effect:
    case M.Effect{M.Editor{+open, +next}, M.Changed{+g, +now}, +screen}:
      Empty.absurd(TameDisk(M.Changed{g, now}, M.Editor{open, next}, screen, w, e, phase), F.never(ok))
    case M.Effect{M.Editor{_, next}, M.Untouched{}, screen}:
      light_facts(next, screen, phase, free, ok)
    case M.Effect{M.Editor{_, next}, M.Named{_, _}, screen}:
      light_facts(next, screen, phase, free, ok)

# The steps of a save that work in a folder.
def Mine(-w: M.World, -f: Nat, -e: Nat) -> Data:
  Locked(M.folder(w, f), Some{e})

def refuse_tame(again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, -f: Nat, -w: M.World, -e: Nat,
    -phase: M.Phase, mine: Mine(w, f, e), held: Works(phase, Some{f})) ->
    Tame(M.refuse(again, open, M.Changed{f, M.unlocked(M.folder(w, f))}), w, e, phase):
  match again:
    case None{}:
      (Inr{(held, mine)}, (Inl{{==}}, {==}))
    case Some{_}:
      (Inr{(held, mine)}, (Inl{{==}}, {==}))

def lock_tame(holder: Maybe<&2, Nat>, -w: M.World, -e: Nat, -job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>,
    seen: {M.lock_of(M.folder(w, f)) == holder : Maybe<&2, Nat>}) ->
    Tame(M.lock(holder, e, M.folder(w, f), job, f, open), w, e, M.Locking{job, f}):
  match holder:
    case None{}:
      (Inl{({==}, seen)}, (Inr{({==}, {==})}, {==}))
    case Some{_}:
      ({==}, {==})

def check_tame(ok: Bool, next: M.Phase, job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>, -w: M.World, -e: Nat,
    -phase: M.Phase, mine: Mine(w, f, e), +held: Works(phase, Some{f}), stays: Works(next, Some{f})) ->
    Tame(M.check(ok, next, job, f, M.folder(w, f), open), w, e, phase):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      (Equal.trans(Maybe<&2, Nat>, works(next), Some{f}, works(phase), stays,
        Equal.sym(Maybe<&2, Nat>, works(phase), Some{f}, held)), {==})
    case False{} M.Job{again, _, _, _}:
      refuse_tame(again, open, f, w, e, phase, mine, held)

def stage_tame(job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>, -w: M.World, -e: Nat, +mine: Mine(w, f, e)) ->
    Tame(M.stage(job, M.folder(w, f), f, open), w, e, M.Staging{job, f}):
  match job:
    case M.Job{_, _, _, _}:
      (Inr{({==}, mine)}, (Inr{(mine, {==})}, {==}))

def rename_tame(job: M.Job, there: Maybe<&2, M.Manifest>, -f: Nat, -id: Nat, -open: Maybe<&2, M.Held>,
    -w: M.World, -e: Nat, mine: Mine(w, f, e)) ->
    Tame(M.rename(job, there, M.folder(w, f), f, id, open), w, e, M.Renaming{job, f}):
  match job there:
    case M.Job{again, +path, None{}, +work} Some{_}:
      refuse_tame(again, open, f, w, e, M.Renaming{M.Job{again, path, None{}, work}, f}, mine, {==})
    case M.Job{_, _, None{}, _} None{}:
      (Inr{({==}, mine)}, (Inl{{==}}, Unit{}))
    case M.Job{_, _, Some{_}, _} _:
      (Inr{({==}, mine)}, (Inl{{==}}, Unit{}))

def go_tame(+w: M.World, +e: Nat, -id: Nat, open: Maybe<&2, M.Held>, phase: M.Phase, -screen: M.Screen,
    -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.PhaseOk(phase, open, screen, press, moments, w, e, last, slipped)) ->
    Tame(M.go(w, e, id, M.Editor{open, phase}), w, e, phase):
  match open phase:
    case _ M.Idle{}:
      ({==}, {==})
    case _ M.Asking{_, _}:
      ({==}, {==})
    case None{} M.Looking{_}:
      ({==}, {==})
    case Some{+held} M.Looking{+path}:
      light_tame(M.look_again.at(M.own(w, held, path), M.look(w, path), held, path), w, e, M.Looking{path}, {==},
        look_again_light(M.own(w, held, path), M.look(w, path), held, path))
    case None{} M.Placing{_}:
      ({==}, {==})
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      +job = {M.Job{again, path, version, work} : M.Job}
      light_tame(M.place(M.own(w, held, path), job, held), w, e, M.Placing{job}, {==},
        place_light(M.own(w, held, path), job, held))
    case +open M.Entering{+job}:
      light_tame(M.enter(w, M.at(w, M.path_of(job)), job, open), w, e, M.Entering{job}, {==},
        enter_light(w, M.at(w, M.path_of(job)), job, open))
    case +open M.Locking{+job, +f}:
      lock_tame(M.lock_of(M.folder(w, f)), w, e, job, f, open, {==})
    case +open M.Checking{+job, +f}:
      (_, rest) = ok
      (_, hold) = rest
      check_tame(M.unchanged(w, job, f), M.Staging{job, f}, job, f, open, w, e, M.Checking{job, f}, hold, {==}, {==})
    case +open M.Staging{+job, +f}:
      (_, rest) = ok
      (_, hold) = rest
      stage_tame(job, f, open, w, e, hold)
    case +open M.Rechecking{+job, +f}:
      (_, rest) = ok
      (_, rest2) = rest
      (hold, _) = rest2
      check_tame(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, open, w, e, M.Rechecking{job, f}, hold, {==}, {==})
    case +open M.Renaming{+job, +f}:
      (_, rest) = ok
      (_, rest2) = rest
      (hold, _) = rest2
      rename_tame(job, M.file_of(M.folder(w, f)), f, id, open, w, e, hold)

def press_tame(+w: M.World, -e: Nat, +button: M.Button, +open: Maybe<&2, M.Held>, phase: M.Phase) ->
    Tame(M.press(w, M.Editor{open, phase}, button), w, e, phase):
  match phase:
    case M.Idle{}:
      light_tame(M.choose(w, button, open), w, e, M.Idle{}, {==}, choose_light(w, button, open))
    case M.Asking{+to, +found}:
      light_tame(M.answer(button, open, to, found), w, e, M.Asking{to, found}, {==},
        answer_light(button, open, to, found))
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

def unsaved(screen: M.Screen, -file: Maybe<&2, M.Manifest>) -> Unsaved(screen, {file == file : Maybe<&2, M.Manifest>}):
  match screen:
    case M.Saved{_, _}:
      Unit{}
    case M.Same{}:
      {==}
    case M.Editing{_}:
      {==}
    case M.Opened{_, _}:
      {==}
    case M.Asks{_, _}:
      {==}
    case M.Saving{}:
      {==}
    case M.Stopped{}:
      {==}
    case M.Gone{}:
      {==}

# Letting go of a folder, when a step fails or the editor crashes. Neither says Saved.
def let_go_tame(-w: M.World, -e: Nat, -open: Maybe<&2, M.Held>, phase: M.Phase, -shown: M.Screen,
    -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool, -open2: Maybe<&2, M.Held>,
    screen: M.Screen, quiet: {is_saved(screen) == False{} : Bool},
    ok: P.PhaseOk(phase, open, shown, press, moments, w, e, last, slipped)) ->
    Tame(M.Effect{M.Editor{open2, M.Idle{}}, M.let_go(w, phase), screen}, w, e, phase):
  match phase:
    case M.Idle{}:
      ({==}, quiet)
    case M.Asking{_, _}:
      ({==}, quiet)
    case M.Looking{_}:
      ({==}, quiet)
    case M.Placing{_}:
      ({==}, quiet)
    case M.Entering{_}:
      ({==}, quiet)
    case M.Locking{_, _}:
      ({==}, quiet)
    case M.Checking{_, f}:
      (_, rest) = ok
      (_, hold) = rest
      (Inr{({==}, hold)}, (Inl{{==}}, unsaved(screen, M.file_of(M.folder(w, f)))))
    case M.Staging{_, f}:
      (_, rest) = ok
      (_, hold) = rest
      (Inr{({==}, hold)}, (Inl{{==}}, unsaved(screen, M.file_of(M.folder(w, f)))))
    case M.Rechecking{_, f}:
      (_, rest) = ok
      (_, rest2) = rest
      (hold, _) = rest2
      (Inr{({==}, hold)}, (Inl{{==}}, unsaved(screen, M.file_of(M.folder(w, f)))))
    case M.Renaming{_, f}:
      (_, rest) = ok
      (_, rest2) = rest
      (hold, _) = rest2
      (Inr{({==}, hold)}, (Inl{{==}}, unsaved(screen, M.file_of(M.folder(w, f)))))

def break_tame(-w: M.World, -e: Nat, -open: Maybe<&2, M.Held>, phase: M.Phase, -shown: M.Screen,
    -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -last: M.World, -slipped: @x: M.Version -> Bool,
    ok: P.PhaseOk(phase, open, shown, press, moments, w, e, last, slipped)) ->
    Tame(M.break(w, M.Editor{open, phase}), w, e, phase):
  match phase:
    case M.Idle{}:
      ({==}, {==})
    case M.Asking{_, _}:
      ({==}, {==})
    case M.Looking{+a}:
      let_go_tame(w, e, open, M.Looking{a}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Placing{+a}:
      let_go_tame(w, e, open, M.Placing{a}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Entering{+a}:
      let_go_tame(w, e, open, M.Entering{a}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Locking{+a, +b}:
      let_go_tame(w, e, open, M.Locking{a, b}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Checking{+a, +b}:
      let_go_tame(w, e, open, M.Checking{a, b}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Staging{+a, +b}:
      let_go_tame(w, e, open, M.Staging{a, b}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Rechecking{+a, +b}:
      let_go_tame(w, e, open, M.Rechecking{a, b}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
    case M.Renaming{+a, +b}:
      let_go_tame(w, e, open, M.Renaming{a, b}, shown, press, moments, last, slipped, open, M.Stopped{}, {==}, ok)
