import Base
import ./subject.bend as M

# What the laws mean. Nothing here mentions a lock, a comparison or a stage of a save. It only
# uses which buttons were pressed, what each editor showed on its screen, and what the disk
# holds. A history is a list of steps, latest first, by any number of editors and outside
# programs in any order. `step <> before` is one more step after `before`.

# Whether editor `e` took this step.
def is_by(step: M.Step, +e: Nat) -> Bool:
  match step:
    case M.Choose{x, _}:
      Nat.is_eq(x, e)
    case M.Go{x, _}:
      Nat.is_eq(x, e)
    case M.Break{x}:
      Nat.is_eq(x, e)
    case M.Crash{x}:
      Nat.is_eq(x, e)
    case M.Rewrite{_, _}:
      False{}
    case M.Repoint{_, _}:
      False{}

# What a step put on its editor's screen, after everything before it.
def showed(+step: M.Step, +before: List<&2, M.Step>) -> M.Screen:
  M.shown(M.run(before), step)

def is_new(screen: M.Screen) -> Bool:
  match screen:
    case M.Same{}:
      False{}
    case _:
      True{}

# Whether editor `e` took this step and it did something. A button that an editor doesn't take
# in the middle of a save, for example, does nothing.
def acted(+step: M.Step, before: List<&2, M.Step>, +e: Nat) -> Bool:
  Bool.and(is_by(step, e), is_new(showed(step, before)))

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

# The button that began the save that editor `e` is in, and everything before it.
type Press is Data:
  Pressed{button: M.Button, before: List<&2, M.Step>}

def press.newer(acted: Bool, step: M.Step, before: List<&2, M.Step>, earlier: Maybe<&2, Press>) ->
    Maybe<&2, Press>:
  match acted step:
    case True{} M.Choose{_, button}:
      Some{Pressed{button, before}}
    case _ _:
      earlier

def press(history: List<&2, M.Step>, +e: Nat) -> Maybe<&2, Press>:
  match history:
    case Nil{}:
      None{}
    case Con{+step, +before}:
      press.newer(acted(step, before, e), step, before, press(before, e))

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

# What the user was asked about.
def agreed(screen: M.Screen) -> List<&2, Goal>:
  match screen:
    case M.Asks{path, found}:
      [Goal{path, found}]
    case _:
      Nil{}

# What the button allows. Save As, also after a Yes, may turn out to be a Save of the open
# project into its own folder.
def goals(press: Maybe<&2, Press>, +e: Nat) -> List<&2, Goal>:
  match press:
    case Some{Pressed{M.Save{}, before}}:
      own(project(before, e))
    case Some{Pressed{M.SaveAs{path}, before}}:
      Goal{path, None{}} <> own(project(before, e))
    case Some{Pressed{M.Yes{}, +before}}:
      List.append(&2, Goal, agreed(screen(before, e)), own(project(before, e)))
    case Some{Pressed{M.New{path}, _}}:
      [Goal{path, None{}}]
    case _:
      Nil{}

# The world right after the latest step of editor `e`, and whether an outside program has
# rewritten the file in `folder` since then.
def last(history: List<&2, M.Step>, +e: Nat) -> M.World:
  match history:
    case Nil{}:
      M.run(Nil{})
    case Con{+step, +before}:
      Bool.pick(M.World, acted(step, before, e), M.run(step <> before), last(before, e))

def rewrites(step: M.Step, folder: Nat) -> Bool:
  match step:
    case M.Rewrite{f, _}:
      Nat.is_eq(f, folder)
    case _:
      False{}

def meddled(history: List<&2, M.Step>, +e: Nat, +folder: Nat) -> Bool:
  match history:
    case Nil{}:
      False{}
    case Con{+step, +before}:
      Bool.pick(Bool, acted(step, before, e), False{},
        Bool.or(rewrites(step, folder), meddled(before, e, folder)))

# LAW 1.

# The folder has a copy of exactly this content.
def Holds(-content: M.Content, copies: List<&2, M.Content>) -> Type:
  match copies:
    case Nil{}:
      Empty
    case Con{first, rest}:
      Or({first == content : M.Content}, Holds(content, rest))

# A version that this build can't read isn't lost: the folder has a copy.
def Copied(version: M.Version, copies: List<&2, M.Content>) -> Type:
  match version:
    case M.Version{_, M.Manifest{_, M.Damaged{bytes}}}:
      Holds(M.Damaged{bytes}, copies)
    case _:
      Unit

# What the save replaced: nothing, or the version it may replace. The one exception is an
# outside program that rewrote the file after the last look, which still found that version.
def Replaced(old: Maybe<&2, M.Version>, version: Maybe<&2, M.Version>,
    -looked: Maybe<&2, M.Version>, -meddled: Bool, -copies: List<&2, M.Content>) -> Type:
  match old version:
    case None{} _:
      Unit
    case Some{_} None{}:
      Empty
    case Some{old} Some{+version}:
      Pair(Copied(version, copies),
        Or({old == version : M.Version},
          Pair({looked == Some{version} : Maybe<&2, M.Version>}, {meddled == True{} : Bool})))

# The save of editor `e` met this goal: at its last look, `path` led to `folder`, and it
# replaced nothing there but what the goal allows.
def Met(goal: Goal, -history: List<&2, M.Step>, -e: Nat, -path: Nat, -folder: Nat, -now: M.Folder) -> Type:
  match goal:
    case Goal{place, version}:
      Pair({place == path : Nat},
        Pair({M.at(last(history, e), path) == Some{folder} : Maybe<&2, Nat>},
          Replaced(M.inside(M.run(history), folder), version, M.inside(last(history, e), folder),
            meddled(history, e, folder), M.kept_of(now))))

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
      MetOne(goals(press(history, e), e), history, e, path, folder, now)))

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

# Outside programs may do what they like. Editors follow the rule.
def Respects(+history: List<&2, M.Step>, +step: M.Step, +folder: Nat) -> Type:
  match step:
    case M.Choose{e, _}:
      Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder))
    case M.Go{e, _}:
      Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder))
    case M.Break{e}:
      Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder))
    case M.Crash{e}:
      Rule(showed(step, history), history, e, folder, M.folder(M.run(step <> history), folder))
    case M.Rewrite{_, _}:
      Unit
    case M.Repoint{_, _}:
      Unit

# After any history, whatever step comes next, in every folder.
law no_unseen_work_is_replaced:
  for history: List<&2, M.Step>
  for step: M.Step
  for folder: Nat
  Respects(history, step, folder)

# LAW 2.

def saving(screen: M.Screen) -> Bool:
  match screen:
    case M.Saving{}:
      True{}
    case _:
      False{}

# No editor is in the middle of a save. One that crashed in the middle isn't.
def Quiet(-history: List<&2, M.Step>) -> Type:
  @x: Nat -> {saving(screen(history, x)) == False{} : Bool}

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
