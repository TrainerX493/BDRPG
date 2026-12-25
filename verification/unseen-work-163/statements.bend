import Base
import ./subject.bend as M

# What the laws mean. Nothing here mentions a lock or a stage of a save. It only uses which
# buttons were pressed, what each editor showed on its screen, and what the disk holds. A history
# is a list of steps, latest first, by any number of editors and outside programs in any order.
# `step <> before` is one more step after `before`.

# The editor that takes a step. An outside program's step has none.
def who(step: M.Step) -> Maybe<&2, Nat>:
  match step:
    case M.Choose{e, _}:
      Some{e}
    case M.Go{e, _}:
      Some{e}
    case M.Break{e}:
      Some{e}
    case M.Crash{e}:
      Some{e}
    case M.Rewrite{_, _}:
      None{}
    case M.Repoint{_, _}:
      None{}

def is_them(who: Maybe<&2, Nat>, e: Nat) -> Bool:
  match who:
    case None{}:
      False{}
    case Some{x}:
      Nat.is_eq(x, e)

# What a step put on its editor's screen, after everything before it.
def showed(+step: M.Step, +before: List<&2, M.Step>) -> M.Screen:
  M.shown(M.run(before), step)

def is_new(screen: M.Screen) -> Bool:
  match screen:
    case M.Same{}:
      False{}
    case _:
      True{}

# Whether editor `e` took this step and it did something. A button that it doesn't take, such as
# any button in the middle of a save, does nothing.
def acted(+step: M.Step, before: List<&2, M.Step>, +e: Nat) -> Bool:
  Bool.and(is_them(who(step), e), is_new(showed(step, before)))

# What editor `e` shows now.
def screen(history: List<&2, M.Step>, +e: Nat) -> M.Screen:
  match history:
    case Nil{}:
      M.Gone{}
    case Con{+step, +before}:
      Bool.pick(M.Screen, acted(step, before, e), showed(step, before), screen(before, e))

# The project that editor `e` has open, as its user knows it: where it was last opened or
# saved, the exact version that was, and the work on the screen now.
def held(path: Nat, +version: M.Version) -> Maybe<&2, M.Held>:
  match version:
    case M.Version{_, M.Manifest{_, content}}:
      Some{M.Held{path, version, content}}

def edited(project: Maybe<&2, M.Held>, work: Nat) -> Maybe<&2, M.Held>:
  match project:
    case None{}:
      None{}
    case Some{M.Held{path, version, _}}:
      Some{M.Held{path, version, M.Project{work}}}

def project.newer(acted: Bool, new: M.Screen, earlier: Maybe<&2, M.Held>) -> Maybe<&2, M.Held>:
  match acted new:
    case True{} M.Opened{path, version}:
      held(path, version)
    case True{} M.Saved{path, version}:
      held(path, version)
    case True{} M.Editing{work}:
      edited(earlier, work)
    case True{} M.Gone{}:
      None{}
    case _ _:
      earlier

def project(history: List<&2, M.Step>, +e: Nat) -> Maybe<&2, M.Held>:
  match history:
    case Nil{}:
      None{}
    case Con{+step, +before}:
      project.newer(acted(step, before, e), showed(step, before), project(before, e))

# The save that editor `e` is in: the button that began it, and everything before that. It goes
# on while the editor says Saving. Any other screen ends it, a question too.
type Press is Data:
  Pressed{button: M.Button, before: List<&2, M.Step>}

# Only Save, Save As, New and Yes begin one.
def begun(button: M.Button, before: List<&2, M.Step>) -> Maybe<&2, Press>:
  match button:
    case M.Edit{_}:
      None{}
    case M.Open{_}:
      None{}
    case M.No{}:
      None{}
    case button:
      Some{Pressed{button, before}}

def press.newer(acted: Bool, new: M.Screen, step: M.Step, before: List<&2, M.Step>, earlier: Maybe<&2, Press>) ->
    Maybe<&2, Press>:
  match acted new step:
    case False{} _ _:
      earlier
    case True{} M.Saving{} M.Choose{_, button}:
      begun(button, before)
    case True{} M.Saving{} _:
      earlier
    case True{} _ _:
      None{}

def press(history: List<&2, M.Step>, +e: Nat) -> Maybe<&2, Press>:
  match history:
    case Nil{}:
      None{}
    case Con{+step, +before}:
      press.newer(acted(step, before, e), showed(step, before), step, before, press(before, e))

# What a save writes: the work that was on the screen, or an empty project after New.
def work_of(project: Maybe<&2, M.Held>) -> Maybe<&2, M.Content>:
  match project:
    case None{}:
      None{}
    case Some{M.Held{_, _, work}}:
      Some{work}

def written(press: Maybe<&2, Press>, +e: Nat) -> Maybe<&2, M.Content>:
  match press:
    case None{}:
      None{}
    case Some{Pressed{M.New{_}, _}}:
      Some{M.blank()}
    case Some{Pressed{_, before}}:
      work_of(project(before, e))

# Whether the step is a button that did something.
def presses(acted: Bool, step: M.Step) -> Bool:
  match acted step:
    case True{} M.Choose{_, _}:
      True{}
    case _ _:
      False{}

# The world at every moment since editor `e` pressed its button, latest first.
def since(history: List<&2, M.Step>, +e: Nat) -> List<&2, M.World>:
  match history:
    case Nil{}:
      Nil{}
    case Con{+step, +before}:
      M.run(step <> before) <>
        Bool.pick(List<&2, M.World>, presses(acted(step, before, e), step), Nil{}, since(before, e))

# Whether `path` led to the open project's own folder at one of these moments.
def led_home(moments: List<&2, M.World>, +project: M.Held, +path: Nat) -> Bool:
  match moments:
    case Nil{}:
      False{}
    case Con{w, rest}:
      Bool.or(M.own(w, project, path), led_home(rest, project, path))

# A place, and the one version that a save may replace there. None allows it to replace nothing.
type Goal is Data:
  Goal{path: Nat, version: Maybe<&2, M.Version>}

# The open project where it was last opened or saved, and exactly that version of it.
def own(project: Maybe<&2, M.Held>) -> List<&2, Goal>:
  match project:
    case None{}:
      Nil{}
    case Some{M.Held{path, version, _}}:
      [Goal{path, Some{version}}]

# Save As, also after a Yes, turns out to be a Save of the open project where the chosen path led
# to its own folder.
def home(moments: List<&2, M.World>, project: Maybe<&2, M.Held>, path: Nat) -> List<&2, Goal>:
  match project:
    case None{}:
      Nil{}
    case Some{+project}:
      Bool.pick(List<&2, Goal>, led_home(moments, project, path), own(Some{project}), Nil{})

# What the user was asked about.
def agreed(screen: M.Screen, moments: List<&2, M.World>, project: Maybe<&2, M.Held>) -> List<&2, Goal>:
  match screen:
    case M.Asks{+path, found}:
      Goal{path, found} <> home(moments, project, path)
    case _:
      Nil{}

# What the button allows. The first goal is in the place that the button is for. `moments` are
# those since it was pressed.
def goals(press: Maybe<&2, Press>, moments: List<&2, M.World>, +e: Nat) -> List<&2, Goal>:
  match press:
    case Some{Pressed{M.Save{}, before}}:
      own(project(before, e))
    case Some{Pressed{M.SaveAs{+path}, before}}:
      Goal{path, None{}} <> home(moments, project(before, e), path)
    case Some{Pressed{M.Yes{}, +before}}:
      agreed(screen(before, e), moments, project(before, e))
    case Some{Pressed{M.New{path}, _}}:
      [Goal{path, None{}}]
    case _:
      Nil{}

# Every step of an editor counts, also one that shows nothing new. Only a button that it doesn't
# take is none.
def counts(step: M.Step, screen: M.Screen) -> Bool:
  match step:
    case M.Choose{_, _}:
      is_new(screen)
    case _:
      True{}

def stepped(+step: M.Step, before: List<&2, M.Step>, +e: Nat) -> Bool:
  Bool.and(is_them(who(step), e), counts(step, showed(step, before)))

# The world right after the latest step of editor `e`.
def last(history: List<&2, M.Step>, +e: Nat) -> M.World:
  match history:
    case Nil{}:
      M.run(Nil{})
    case Con{+step, +before}:
      Bool.pick(M.World, stepped(step, before, e), M.run(step <> before), last(before, e))

# Whether the step is an outside program that puts exactly this version in its folder.
def puts(step: M.Step, version: M.Version) -> Bool:
  match step:
    case M.Rewrite{f, Some{file}}:
      M.same_version(M.Version{f, file}, version)
    case _:
      False{}

# Whether one did so after the latest step of editor `e`.
def slipped(history: List<&2, M.Step>, +e: Nat, +version: M.Version) -> Bool:
  match history:
    case Nil{}:
      False{}
    case Con{+step, +before}:
      Bool.pick(Bool, stepped(step, before, e), False{},
        Bool.or(puts(step, version), slipped(before, e, version)))

# LAW 1.

# The folder has a copy of exactly this content.
def Holds(-content: M.Content, copies: List<&2, M.Content>) -> Type:
  match copies:
    case Nil{}:
      Empty
    case Con{first, rest}:
      Or({first == content : M.Content}, Holds(content, rest))

# A version that this build can't open isn't lost: the folder has a copy.
def Copied(version: Maybe<&2, M.Version>, copies: List<&2, M.Content>) -> Type:
  match version:
    case Some{M.Version{_, M.Manifest{_, M.Damaged{bytes}}}}:
      Holds(M.Damaged{bytes}, copies)
    case Some{M.Version{_, M.Manifest{_, M.Barred{bytes}}}}:
      Holds(M.Barred{bytes}, copies)
    case _:
      Unit

# What the save of editor `e` replaced: nothing, or the version it may replace. The one exception
# is a version that an outside program put there after the last look, which still found the right
# one.
def Replaced(old: Maybe<&2, M.Version>, version: Maybe<&2, M.Version>, -history: List<&2, M.Step>,
    -e: Nat, -folder: Nat) -> Type:
  match old version:
    case None{} _:
      Unit
    case Some{_} None{}:
      Empty
    case Some{+old} Some{+version}:
      Or({old == version : M.Version},
        Pair({M.inside(last(history, e), folder) == Some{version} : Maybe<&2, M.Version>},
          {slipped(history, e, old) == True{} : Bool}))

# The save of editor `e` met this goal: at its last look, `path` led to `folder`, and it
# replaced nothing there but what the goal allows.
def Met(goal: Goal, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -folder: Nat, -now: M.Folder) -> Type:
  match goal:
    case Goal{place, +version}:
      Pair({place == path : Nat},
        Pair({M.at(last(history, e), path) == Some{folder} : Maybe<&2, Nat>},
          Pair(Copied(version, M.kept_of(now)),
            Replaced(M.inside(M.run(history), folder), version, history, e, folder))))

def MetOne(goals: List<&2, Goal>, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -folder: Nat,
    -now: M.Folder) -> Type:
  match goals:
    case Nil{}:
      Empty
    case Con{goal, rest}:
      Or(Met(goal, history, e, path, folder, now), MetOne(rest, history, e, path, folder, now))

# The project file in `folder` is the one that was there before this step.
def Untouched(-history: List<&2, M.Step>, -folder: Nat, -now: M.Folder) -> Type:
  {M.file_of(now) == M.file_of(M.folder(M.run(history), folder)) : Maybe<&2, M.Manifest>}

# The file is there as the screen says, holds the work this save was to write, and replaced
# only what a goal of this save allows.
def SavedRight(-history: List<&2, M.Step>, -e: Nat, -path: Nat, -folder: Nat, -file: M.Manifest,
    -now: M.Folder) -> Type:
  Pair({M.file_of(now) == Some{file} : Maybe<&2, M.Manifest>},
    Pair({Some{M.content_of(file)} == written(press(history, e), e) : Maybe<&2, M.Content>},
      MetOne(goals(press(history, e), since(history, e), e), history, e, path, folder, now)))

def Choice(b: Bool, yes: Type, no: Type) -> Type:
  match b:
    case True{}:
      yes
    case False{}:
      no

# A step of editor `e` leaves every project file alone, unless it says Saved. Then it writes
# that one file, by the rules above, and leaves the others alone.
def Rule(shown: M.Screen, -history: List<&2, M.Step>, -e: Nat, +folder: Nat, -now: M.Folder) -> Type:
  match shown:
    case M.Saved{path, M.Version{f, file}}:
      Choice(Nat.is_eq(f, folder), SavedRight(history, e, path, folder, file, now),
        Untouched(history, folder, now))
    case _:
      Untouched(history, folder, now)

# A path that led to a folder still leads there. One that led nowhere may get a new folder, one
# that nothing has ever used.
def Stays(before: Maybe<&2, Nat>, now: Maybe<&2, Nat>, -w: M.World) -> Type:
  match before now:
    case Some{f} now:
      {now == Some{f} : Maybe<&2, Nat>}
    case None{} Some{f}:
      {f == M.unused(w) : Nat}
    case None{} None{}:
      Unit

# The folder has the copies that it had, and maybe more.
def Keeps(-before: List<&2, M.Content>, -now: List<&2, M.Content>) -> Type:
  Exists(List<&2, M.Content>, more =>
    {now == List.append(&2, M.Content, more, before) : List<&2, M.Content>})

# The save that a step of editor `e` belongs to. A button begins its own.
def its_save(step: M.Step, +before: List<&2, M.Step>, +e: Nat) -> Maybe<&2, Press>:
  match step:
    case M.Choose{_, button}:
      begun(button, before)
    case _:
      press(before, e)

# The place that a save is for.
def place.first(goals: List<&2, Goal>) -> Maybe<&2, Nat>:
  match goals:
    case Nil{}:
      None{}
    case Con{Goal{path, _}, _}:
      Some{path}

def place(press: Maybe<&2, Press>, +e: Nat) -> Maybe<&2, Nat>:
  place.first(goals(press, Nil{}, e))

# An editor asks only about the place that its save is for. It opens or changes a project only
# when its user does, and is gone only after a crash.
def Obeys(shown: M.Screen, step: M.Step, place: Maybe<&2, Nat>) -> Type:
  match shown step:
    case M.Asks{path, _} _:
      {place == Some{path} : Maybe<&2, Nat>}
    case M.Opened{path, _} M.Choose{_, M.Open{wanted}}:
      {path == wanted : Nat}
    case M.Opened{_, _} _:
      Empty
    case M.Editing{work} M.Choose{_, M.Edit{new}}:
      {work == new : Nat}
    case M.Editing{_} _:
      Empty
    case M.Gone{} M.Crash{_}:
      Unit
    case M.Gone{} _:
      Empty
    case _ _:
      Unit

# Outside programs may do what they like. Editors follow the rule, take away no folder and no
# copy, and obey their users.
def Respects.by(who: Maybe<&2, Nat>, +history: List<&2, M.Step>, +step: M.Step, +folder: Nat,
    +path: Nat) -> Type:
  match who:
    case None{}:
      Unit
    case Some{+e}:
      Pair(Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder)),
        Pair(Stays(M.at(M.run(history), path), M.at(M.run(step <> history), path), M.run(history)),
          Pair(Keeps(M.kept_of(M.folder(M.run(history), folder)), M.kept_of(M.folder(M.run(step <> history), folder))),
            Obeys(showed(step, history), step, place(its_save(step, history, e), e)))))

def Respects(+history: List<&2, M.Step>, +step: M.Step, +folder: Nat, +path: Nat) -> Type:
  Respects.by(who(step), history, step, folder, path)

# After any history, whatever step comes next, for every folder and every path.
law no_unseen_work_is_replaced:
  for history: List<&2, M.Step>
  for step: M.Step
  for folder: Nat
  for path: Nat
  Respects(history, step, folder, path)

# LAW 2.

# No editor is in the middle of a save. One that crashed in the middle isn't.
def Quiet(-history: List<&2, M.Step>) -> Type:
  @x: Nat -> {press(history, x) == None{} : Maybe<&2, Press>}

# The one goal that a button has now, if it has one. Save As into the open project's own folder
# is a Save. A question on the screen takes only a Yes.
def aim.at(own: Bool, project: M.Held, path: Nat, found: Maybe<&2, M.Version>) -> Maybe<&2, Goal>:
  match own project:
    case True{} M.Held{home, version, _}:
      Some{Goal{home, Some{version}}}
    case False{} _:
      Some{Goal{path, found}}

def aim.choice(+w: M.World, button: M.Button, project: Maybe<&2, M.Held>) -> Maybe<&2, Goal>:
  match button project:
    case M.Save{} Some{M.Held{path, version, _}}:
      Some{Goal{path, Some{version}}}
    case M.SaveAs{+path} Some{+project}:
      aim.at(M.own(w, project, path), project, path, None{})
    case M.New{path} _:
      Some{Goal{path, None{}}}
    case _ _:
      None{}

def aim.answer(+w: M.World, button: M.Button, project: Maybe<&2, M.Held>, +path: Nat,
    found: Maybe<&2, M.Version>) -> Maybe<&2, Goal>:
  match button project:
    case M.Yes{} Some{+project}:
      aim.at(M.own(w, project, path), project, path, found)
    case _ _:
      None{}

def aim(+w: M.World, screen: M.Screen, button: M.Button, project: Maybe<&2, M.Held>) -> Maybe<&2, Goal>:
  match screen:
    case M.Asks{+path, found}:
      aim.answer(w, button, project, path, found)
    case _:
      aim.choice(w, button, project)

# The save of editor `e` takes this many steps in a row.
def goes_on(steps: Nat, +e: Nat, +id: Nat, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case 0n:
      history
    case 1n+more:
      M.Go{e, id} <> goes_on(more, e, id, history)

# The editor says Saved, and what `path` leads to now is that version, with this work.
def Went(-history: List<&2, M.Step>, -e: Nat, -path: Nat, -work: Maybe<&2, M.Content>) -> Type:
  Exists(M.Version, version => Pair({screen(history, e) == M.Saved{path, version} : M.Screen},
    Pair({M.look(M.run(history), path) == Some{version} : Maybe<&2, M.Version>},
      {work_of(held(path, version)) == work : Maybe<&2, M.Content>})))

# After any history in which no save is under way: if the place still holds exactly what the
# button is to replace, the save goes through once its editor carries on with it.
law a_healthy_save_goes_through:
  for history: List<&2, M.Step>
  for e: Nat
  for button: M.Button
  for id: Nat
  for path: Nat
  for version: Maybe<&2, M.Version>
  for quiet: Quiet(history)
  for wanted: {aim(M.run(history), screen(history, e), button, project(history, e)) == Some{Goal{path, version}} : Maybe<&2, Goal>}
  for there: {M.look(M.run(history), path) == version : Maybe<&2, M.Version>}
  exs steps: Nat
  Went(goes_on(steps, e, id, M.Choose{e, button} <> history), e, path,
    written(Some{Pressed{button, history}}, e))
