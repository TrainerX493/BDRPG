import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./locks.bend as H
import ./history.bend as Y
import ./opens.bend as O
import ./left.bend as K
import ./obeys.bend as B

# LAW 1, from what holds after every history.

def Files(-a: Maybe<&2, M.Manifest>, -b: Maybe<&2, M.Manifest>) -> Data:
  {a == b : Maybe<&2, M.Manifest>}

# A step that doesn't say Saved leaves every project file alone.

def not_saved(screen: M.Screen, -history: List<&2, M.Step>, -e: Nat, -f: Nat, -now: M.Folder,
    unsaved: {H.is_saved(screen) == False{} : Bool},
    same: Files(M.file_of(now), M.file_of(M.folder(M.run(history), f)))) -> L.Rule(screen, history, e, f, now):
  match screen:
    case M.Saved{+path, M.Version{+g, +file}}:
      Empty.absurd(L.Rule(M.Saved{path, M.Version{g, file}}, history, e, f, now), F.clash(True{}, unsaved, {==}))
    case M.Same{}:
      same
    case M.Editing{_}:
      same
    case M.Opened{_, _}:
      same
    case M.Asks{_, _}:
      same
    case M.Saving{}:
      same
    case M.Stopped{}:
      same
    case M.Gone{}:
      same

def same_there(same: Bool, +g: Nat, +f: Nat, -now: M.Folder, -w: M.World,
    is_same: {Nat.is_eq(g, f) == same : Bool}, file: H.SameFile(now, M.folder(w, g))) ->
    Files(M.file_of(Bool.pick(M.Folder, same, now, M.folder(w, f))), M.file_of(M.folder(w, f))):
  match same:
    case False{}:
      {==}
    case True{}:
      %F.eq_true(g, f, is_same) : Files(M.file_of(now), M.file_of(M.folder(w, _)))
      file

def claim(screen: M.Screen, -claimed: Data, unsaved: {H.is_saved(screen) == False{} : Bool},
    h: H.Unsaved(screen, claimed)) -> claimed:
  match screen:
    case M.Saved{_, _}:
      Empty.absurd(claimed, F.clash(True{}, unsaved, {==}))
    case M.Same{}:
      h
    case M.Editing{_}:
      h
    case M.Opened{_, _}:
      h
    case M.Asks{_, _}:
      h
    case M.Saving{}:
      h
    case M.Stopped{}:
      h
    case M.Gone{}:
      h

def left_alone(effect: M.Effect, -w: M.World, -e: Nat, -phase: M.Phase, +f: Nat, tame: H.Tame(effect, w, e, phase),
    unsaved: {H.is_saved(M.screen_of(effect)) == False{} : Bool}) ->
    Files(M.file_of(M.folder(M.changed(w, e, effect), f)), M.file_of(M.folder(w, f))):
  match effect:
    case M.Effect{_, M.Untouched{}, _}:
      {==}
    case M.Effect{_, M.Named{_, _}, _}:
      {==}
    case M.Effect{_, M.Changed{+g, +now}, screen}:
      (_, rest) = tame
      (_, file) = rest
      same_there(Nat.is_eq(g, f), g, f, now, w, {==},
        claim(screen, H.SameFile(now, M.folder(w, g)), unsaved, file))

def quiet_step(+effect: M.Effect, -history: List<&2, M.Step>, -e: Nat, -phase: M.Phase, +f: Nat,
    tame: H.Tame(effect, M.run(history), e, phase), +unsaved: {H.is_saved(M.screen_of(effect)) == False{} : Bool}) ->
    L.Rule(M.screen_of(effect), history, e, f, M.folder(M.changed(M.run(history), e, effect), f)):
  not_saved(M.screen_of(effect), history, e, f, M.folder(M.changed(M.run(history), e, effect), f), unsaved,
    left_alone(effect, M.run(history), e, phase, f, tame, unsaved))

# Which steps don't say Saved.

def Mum(-effect: M.Effect) -> Data:
  {H.is_saved(M.screen_of(effect)) == False{} : Bool}

def light_mum(effect: M.Effect, light: H.Light(effect)) -> Mum(effect):
  match effect:
    case M.Effect{M.Editor{_, +phase}, +disk, +screen}:
      H.not_true(H.is_saved(screen), F.second(Maybe.is_none(&2, Nat, H.works(phase)), Bool.not(H.is_saved(screen)),
        F.second(H.light.disk(disk), Bool.and(Maybe.is_none(&2, Nat, H.works(phase)), Bool.not(H.is_saved(screen))),
          light)))

def refuse_mum(again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, -disk: M.Disk) -> Mum(M.refuse(again, open, disk)):
  match again:
    case None{}:
      {==}
    case Some{_}:
      {==}

def lock_mum(holder: Maybe<&2, Nat>, -e: Nat, -now: M.Folder, -job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>) ->
    Mum(M.lock(holder, e, now, job, f, open)):
  match holder:
    case None{}:
      {==}
    case Some{_}:
      {==}

def check_mum(ok: Bool, -next: M.Phase, job: M.Job, -f: Nat, -now: M.Folder, -open: Maybe<&2, M.Held>) ->
    Mum(M.check(ok, next, job, f, now, open)):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      {==}
    case False{} M.Job{again, _, _, _}:
      refuse_mum(again, open, M.Changed{f, M.unlocked(now)})

def stage_mum(job: M.Job, -now: M.Folder, -f: Nat, -open: Maybe<&2, M.Held>) -> Mum(M.stage(job, now, f, open)):
  match job:
    case M.Job{_, _, _, _}:
      {==}

def break_mum(-w: M.World, ed: M.Editor) -> Mum(M.break(w, ed)):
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

def crash_mum(-w: M.World, ed: M.Editor) -> Mum(M.crash(w, ed)):
  match ed:
    case M.Editor{_, _}:
      {==}

def press_mum(+w: M.World, +button: M.Button, ed: M.Editor) -> Mum(M.press(w, ed, button)):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      light_mum(M.choose(w, button, open), H.choose_light(w, button, open))
    case M.Editor{+open, M.Asking{+to, +found}}:
      light_mum(M.answer(button, open, to, found), H.answer_light(button, open, to, found))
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

# The step that says Saved.

def met(goals: List<&2, L.Goal>, -goal: L.Goal, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -f: Nat,
    -now: M.Folder, among: P.Among(goal, goals), met_: L.Met(goal, history, e, path, f, now)) ->
    L.MetOne(goals, history, e, path, f, now):
  match goals among:
    case Nil{} none:
      none
    case Con{first, _} Inl{same}:
      Inl{%Equal.sym(L.Goal, first, goal, same) : L.Met(_, history, e, path, f, now); met_}
    case Con{_, rest} Inr{among}:
      Inr{met(rest, goal, history, e, path, f, now, among, met_)}

# What the save replaced, given what its last look found and what is there now.
def some_version(m: Maybe<&2, M.Version>, d: M.Version) -> M.Version:
  match m:
    case None{}:
      d
    case Some{v}:
      v

def replaced_known(old: Maybe<&2, M.Version>, version: M.Version, -history: List<&2, M.Step>, -e: Nat, -f: Nat,
    found: {M.inside(L.last(history, e), f) == Some{version} : Maybe<&2, M.Version>},
    now: Or({old == Some{version} : Maybe<&2, M.Version>}, P.Slipped(old, x => L.slipped(history, e, x)))) ->
    L.Replaced(old, Some{version}, history, e, f):
  match old now:
    case None{} _:
      Unit{}
    case Some{o} Inl{same}:
      Inl{Equal.cong(Maybe<&2, M.Version>, M.Version, m => some_version(m, o), Some{o}, Some{version}, same)}
    case Some{_} Inr{put}:
      Inr{(found, put)}

def replaced_nothing(-g: Nat, -old: Maybe<&2, M.Manifest>, -version: Maybe<&2, M.Version>, -history: List<&2, M.Step>,
    -e: Nat, -f: Nat, free: {old == None{} : Maybe<&2, M.Manifest>}) -> L.Replaced(M.version_in(g, old), version, history, e, f):
  %Equal.sym(Maybe<&2, M.Manifest>, old, None{}, free) : L.Replaced(M.version_in(g, _), version, history, e, f)
  Unit{}

# All of it, in the folder itself and in every other one.
def saved_there(same: Bool, +g: Nat, +f: Nat, +history: List<&2, M.Step>, +e: Nat, -path: Nat, -id: Nat,
    -work: M.Content, -version: Maybe<&2, M.Version>, is_same: {Nat.is_eq(g, f) == same : Bool},
    wrote: {L.written(L.press(history, e), e) == Some{work} : Maybe<&2, M.Content>},
    among: P.Among(L.Goal{path, version}, L.goals(L.press(history, e), L.since(history, e), e)),
    led: {M.at(L.last(history, e), path) == Some{g} : Maybe<&2, Nat>},
    copied: L.Copied(version, M.kept_of(M.folder(M.run(history), g))),
    replaced: L.Replaced(M.inside(M.run(history), g), version, history, e, g)) ->
    L.Choice(same, L.SavedRight(history, e, path, f, M.Manifest{id, work},
        Bool.pick(M.Folder, same, M.Folder{Some{M.Manifest{id, work}}, None{}, M.kept_of(M.folder(M.run(history), g))},
          M.folder(M.run(history), f))),
      L.Untouched(history, f,
        Bool.pick(M.Folder, same, M.Folder{Some{M.Manifest{id, work}}, None{}, M.kept_of(M.folder(M.run(history), g))},
          M.folder(M.run(history), f)))):
  match same:
    case False{}:
      {==}
    case True{}:
      -now = {M.Folder{Some{M.Manifest{id, work}}, None{}, M.kept_of(M.folder(M.run(history), g))} : M.Folder}
      %F.eq_true(g, f, is_same) : L.SavedRight(history, e, path, _, M.Manifest{id, work}, now)
      ({==}, (Equal.sym(Maybe<&2, M.Content>, L.written(L.press(history, e), e), Some{work}, wrote),
        met(L.goals(L.press(history, e), L.since(history, e), e), L.Goal{path, version}, history, e, path, g, now, among,
          ({==}, (led, (copied, replaced))))))

def rename_rule(job: M.Job, there: Maybe<&2, M.Manifest>, +g: Nat, -id: Nat, +open: Maybe<&2, M.Held>,
    +history: List<&2, M.Step>, +e: Nat, +f: Nat,
    seen: {M.file_of(M.folder(M.run(history), g)) == there : Maybe<&2, M.Manifest>},
    hold: P.Holding(M.run(history), g, e), allowed: P.JobOk(job, open, L.press(history, e), L.since(history, e), e),
    may: O.OpenJob(job),
    kept: P.Kept(P.version_of(job), M.kept_of(M.folder(M.run(history), g))),
    looked: P.Looked(job, g, M.run(history), L.last(history, e), y => L.slipped(history, e, y))) ->
    L.Rule(M.screen_of(M.rename(job, there, M.folder(M.run(history), g), g, id, open)), history, e, f,
      M.folder(M.changed(M.run(history), e, M.rename(job, there, M.folder(M.run(history), g), g, id, open)), f)):
  match job there:
    case M.Job{+again, +path, None{}, +work} Some{+file}:
      quiet_step(M.refuse(again, open, M.Changed{g, M.unlocked(M.folder(M.run(history), g))}), history, e,
        M.Renaming{M.Job{again, path, None{}, work}, g}, f,
        H.refuse_tame(again, open, g, M.run(history), e, M.Renaming{M.Job{again, path, None{}, work}, g}, hold, {==}),
        refuse_mum(again, open, M.Changed{g, M.unlocked(M.folder(M.run(history), g))}))
    case M.Job{_, +path, None{}, +work} None{}:
      (among, rest) = allowed
      (wrote, _) = rest
      (led, _) = looked
      saved_there(Nat.is_eq(g, f), g, f, history, e, path, id, work, None{}, {==}, wrote, among, led, Unit{},
        replaced_nothing(g, M.file_of(M.folder(M.run(history), g)), None{}, history, e, g, seen))
    case M.Job{_, +path, Some{+version}, +work} _:
      (among, rest) = allowed
      (wrote, _) = rest
      (may_go, _) = may
      (led, rest2) = looked
      (found, now) = rest2
      saved_there(Nat.is_eq(g, f), g, f, history, e, path, id, work, Some{version}, {==}, wrote, among, led,
        O.copied(Some{version}, M.kept_of(M.folder(M.run(history), g)), may_go, kept),
        replaced_known(M.inside(M.run(history), g), version, history, e, g, found, now))

def go_rule(+history: List<&2, M.Step>, +e: Nat, +id: Nat, open: Maybe<&2, M.Held>, phase: M.Phase, +f: Nat,
    ok: P.PhaseOk(phase, open, L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e, L.last(history, e),
      y => L.slipped(history, e, y)),
    may: O.OpenPhase(phase), tame: H.Tame(M.go(M.run(history), e, id, M.Editor{open, phase}), M.run(history), e, phase)) ->
    L.Rule(M.screen_of(M.go(M.run(history), e, id, M.Editor{open, phase})), history, e, f,
      M.folder(M.changed(M.run(history), e, M.go(M.run(history), e, id, M.Editor{open, phase})), f)):
  match open phase:
    case +open M.Idle{}:
      {==}
    case +open M.Asking{_, _}:
      {==}
    case None{} M.Looking{_}:
      {==}
    case Some{+held} M.Looking{+path}:
      +w = {M.run(history) : M.World}
      +effect = {M.look_again.at(M.own(w, held, path), M.look(w, path), held, path) : M.Effect}
      quiet_step(effect, history, e, M.Looking{path}, f, tame,
        light_mum(effect, H.look_again_light(M.own(w, held, path), M.look(w, path), held, path)))
    case None{} M.Placing{_}:
      {==}
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      +w = {M.run(history) : M.World}
      +job = {M.Job{again, path, version, work} : M.Job}
      quiet_step(M.place(M.own(w, held, path), job, held), history, e, M.Placing{job}, f, tame,
        light_mum(M.place(M.own(w, held, path), job, held), H.place_light(M.own(w, held, path), job, held)))
    case +open M.Entering{+job}:
      +w = {M.run(history) : M.World}
      quiet_step(M.enter(w, M.at(w, M.path_of(job)), job, open), history, e, M.Entering{job}, f, tame,
        light_mum(M.enter(w, M.at(w, M.path_of(job)), job, open), H.enter_light(w, M.at(w, M.path_of(job)), job, open)))
    case +open M.Locking{+job, +g}:
      +now = {M.folder(M.run(history), g) : M.Folder}
      quiet_step(M.lock(M.lock_of(now), e, now, job, g, open), history, e, M.Locking{job, g}, f, tame,
        lock_mum(M.lock_of(now), e, now, job, g, open))
    case +open M.Checking{+job, +g}:
      +w = {M.run(history) : M.World}
      quiet_step(M.check(M.unchanged(w, job, g), M.Staging{job, g}, job, g, M.folder(w, g), open), history, e,
        M.Checking{job, g}, f, tame,
        check_mum(M.unchanged(w, job, g), M.Staging{job, g}, job, g, M.folder(w, g), open))
    case +open M.Staging{+job, +g}:
      quiet_step(M.stage(job, M.folder(M.run(history), g), g, open), history, e, M.Staging{job, g}, f, tame,
        stage_mum(job, M.folder(M.run(history), g), g, open))
    case +open M.Rechecking{+job, +g}:
      +w = {M.run(history) : M.World}
      quiet_step(M.check(M.unchanged(w, job, g), M.Renaming{job, g}, job, g, M.folder(w, g), open), history, e,
        M.Rechecking{job, g}, f, tame,
        check_mum(M.unchanged(w, job, g), M.Renaming{job, g}, job, g, M.folder(w, g), open))
    case +open M.Renaming{+job, +g}:
      (_, rest) = ok
      (allowed, rest2) = rest
      (hold, rest3) = rest2
      (kept, looked) = rest3
      rename_rule(job, M.file_of(M.folder(M.run(history), g)), g, id, open, history, e, f, {==}, hold, allowed, may,
        kept, looked)

def go_rule_at(+history: List<&2, M.Step>, +e: Nat, +id: Nat, ed: M.Editor, +f: Nat, project: Maybe<&2, M.Held>,
    ok: P.Fits(ed, project, L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e, L.last(history, e),
      y => L.slipped(history, e, y)),
    opens: O.OpenEd(ed), tame: H.Tame(M.go(M.run(history), e, id, ed), M.run(history), e, H.phase_of(ed))) ->
    L.Rule(M.screen_of(M.go(M.run(history), e, id, ed)), history, e, f,
      M.folder(M.changed(M.run(history), e, M.go(M.run(history), e, id, ed)), f)):
  match ed:
    case M.Editor{+open, +phase}:
      (_, rest) = ok
      (_, may) = opens
      go_rule(history, e, id, open, phase, f, rest, may, tame)

# With the paths and the copies that it leaves alone, and the buttons that it obeys.
def Rest(+effect: M.Effect, +w: M.World, -e: Nat, place: Maybe<&2, Nat>, step: M.Step, +f: Nat, +path: Nat) -> Type:
  Pair(L.Stays(M.at(w, path), M.at(M.changed(w, e, effect), path), w),
    Pair(L.Keeps(M.kept_of(M.folder(w, f)), M.kept_of(M.folder(M.changed(w, e, effect), f))), B.Obeys(effect, step, place)))

def both(-effect: M.Effect, -w: M.World, -e: Nat, -place: Maybe<&2, Nat>, -step: M.Step, -f: Nat, -path: Nat,
    left: K.Left(w, M.changed(w, e, effect), f, path), obeys: B.Obeys(effect, step, place)) -> Rest(effect, w, e, place, step, f, path):
  (stays, keeps) = left
  (stays, (keeps, obeys))

def rest(+effect: M.Effect, +w: M.World, -e: Nat, -place: Maybe<&2, Nat>, -step: M.Step, +f: Nat, +path: Nat, leaves: K.Leaves_all(effect, w),
    obeys: B.Obeys(effect, step, place)) -> Rest(effect, w, e, place, step, f, path):
  both(effect, w, e, place, step, f, path, K.left(effect, w, e, f, path, leaves), obeys)

def respects(+history: List<&2, M.Step>, +step: M.Step, +f: Nat, +path: Nat) -> L.Respects(history, step, f, path):
  match step:
    case M.Rewrite{_, _}:
      Unit{}
    case M.Repoint{_, _}:
      Unit{}
    case M.Choose{+e, +button}:
      +w = {M.run(history) : M.World}
      +ed = {M.editor(w, e) : M.Editor}
      (quiet_step(M.press(w, ed, button), history, e, H.phase_of(ed), f, Y.press_tame(w, e, button, ed),
          press_mum(w, button, ed)),
        rest(M.press(w, ed, button), w, e, L.place(Some{L.Pressed{button, history}}, e), M.Choose{e, button}, f, path, K.press_leaves(w, button, ed), B.press_obeys(w, e, button, ed, history)))
    case M.Go{+e, +id}:
      +w = {M.run(history) : M.World}
      +ed = {M.editor(w, e) : M.Editor}
      (go_rule_at(history, e, id, ed, f, L.project(history, e), Y.good(history, e), O.opens(history, e),
          Y.go_tame(w, e, id, ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
            L.last(history, e), y => L.slipped(history, e, y), Y.good(history, e))),
        rest(M.go(w, e, id, ed), w, e, L.place(L.press(history, e), e), M.Go{e, id}, f, path, K.go_ed_leaves(w, e, id, ed),
          B.go_obeys(w, e, id, ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
            L.last(history, e), y => L.slipped(history, e, y), Y.good(history, e))))
    case M.Break{+e}:
      +w = {M.run(history) : M.World}
      +ed = {M.editor(w, e) : M.Editor}
      (quiet_step(M.break(w, ed), history, e, H.phase_of(ed), f,
          Y.break_tame(w, e, ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
            L.last(history, e), y => L.slipped(history, e, y), Y.good(history, e)), break_mum(w, ed)),
        rest(M.break(w, ed), w, e, L.place(L.press(history, e), e), M.Break{e}, f, path, K.break_leaves(w, ed), B.break_obeys(w, e, ed, L.place(L.press(history, e), e))))
    case M.Crash{+e}:
      +w = {M.run(history) : M.World}
      +ed = {M.editor(w, e) : M.Editor}
      (quiet_step(M.crash(w, ed), history, e, H.phase_of(ed), f,
          Y.crash_tame(w, e, ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
            L.last(history, e), y => L.slipped(history, e, y), Y.good(history, e)), crash_mum(w, ed)),
        rest(M.crash(w, ed), w, e, L.place(L.press(history, e), e), M.Crash{e}, f, path, K.crash_leaves(w, ed), B.crash_obeys(w, e, ed, L.place(L.press(history, e), e))))
