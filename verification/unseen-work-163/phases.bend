import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What is true of an editor in every phase, between its buttons, its screen and the disk.
# proof.bend shows that this holds after every history.

def Hist() -> Data:
  List<&2, M.Step>

# Claims that a proof may use more than once.
def Both(-A: Data, -B: Data) -> Data:
  Sigma<&2, &2, A, _ => B>

def left(-A: Data, -B: Data, both: Both(A, B)) -> A:
  (a, _) = both
  a

def right(-A: Data, -B: Data, both: Both(A, B)) -> B:
  (_, b) = both
  b

def One(-A: Data, -B: Data) -> Data:
  Either<&2, &2, A, B>

# The goal is one that the button allows.
def Among(-goal: L.Goal, goals: List<&2, L.Goal>) -> Data:
  match goals:
    case Nil{}:
      Empty
    case Con{first, rest}:
      One({first == goal : L.Goal}, Among(goal, rest))

# A Save of the open project is allowed too.
def OwnOk(project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat) -> Data:
  match project:
    case None{}:
      Unit
    case Some{M.Held{path, version, work}}:
      Both(Among(L.Goal{path, Some{version}}, L.goals(press, e)),
        {L.written(press, e) == Some{work} : Maybe<&2, M.Content>})

def AgainOk(again: Maybe<&2, Nat>, project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat) -> Data:
  match again:
    case None{}:
      Unit
    case Some{_}:
      OwnOk(project, press, e)

def JobOk(job: M.Job, -project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat) -> Data:
  match job:
    case M.Job{again, path, version, work}:
      Both(Among(L.Goal{path, version}, L.goals(press, e)),
        Both({L.written(press, e) == Some{work} : Maybe<&2, M.Content>},
          AgainOk(again, project, press, e)))

# The copy of an unreadable file has been made.
def Kept(version: Maybe<&2, M.Version>, copies: List<&2, M.Content>) -> Type:
  match version:
    case None{}:
      Unit
    case Some{version}:
      L.Copied(version, copies)

# `last` is the world at this editor's latest step, and `meddled` says whether an outside
# program rewrote the file in a folder since.
def Looked(job: M.Job, +f: Nat, -w: M.World, -last: M.World, -meddled: @x: Nat -> Bool) -> Type:
  match job:
    case M.Job{_, path, version, _}:
      Pair({M.at(last, path) == Some{f} : Maybe<&2, Nat>},
        Pair({M.inside(last, f) == version : Maybe<&2, M.Version>},
          Or({M.inside(w, f) == version : Maybe<&2, M.Version>}, {meddled(f) == True{} : Bool})))

def version_of(job: M.Job) -> Maybe<&2, M.Version>:
  match job:
    case M.Job{_, _, version, _}:
      version

def Holding(-w: M.World, -f: Nat, -e: Nat) -> Data:
  {M.lock_of(M.folder(w, f)) == Some{e} : Maybe<&2, Nat>}

def Shows(-screen: M.Screen, -now: M.Screen) -> Type:
  {screen == now : M.Screen}

# Neither saving nor asking.
def calm(screen: M.Screen) -> Bool:
  match screen:
    case M.Saving{}:
      False{}
    case M.Asks{_, _}:
      False{}
    case _:
      True{}

# What the history says about editor `e` before its next step, and that step. `meddled` says
# in which folders an outside program rewrote the file since `last`.
type Now is Type:
  Now{w: M.World, e: Nat, step: M.Step, before: List<&2, M.Step>, screen: M.Screen,
    press: Maybe<&2, L.Press>, last: M.World, meddled: @x: Nat -> Bool}

def world(now: Now) -> M.World:
  match now:
    case Now{w, _, _, _, _, _, _, _}:
      w

def me(now: Now) -> Nat:
  match now:
    case Now{_, e, _, _, _, _, _, _}:
      e

def shows(now: Now) -> M.Screen:
  match now:
    case Now{_, _, _, _, screen, _, _, _}:
      screen

def before(now: Now) -> M.World:
  match now:
    case Now{_, _, _, _, _, _, last, _}:
      last

def since(now: Now, x: Nat) -> Bool:
  match now:
    case Now{_, _, _, _, _, _, _, meddled}:
      meddled(x)

# The button that counts after the step, if that did something.
def pressed(acted: Bool, now: Now) -> Maybe<&2, L.Press>:
  match now:
    case Now{_, _, step, before, _, press, _, _}:
      L.press.newer(acted, step, before, press)

def PhaseOk(phase: M.Phase, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -w: M.World, -e: Nat, -last: M.World, -meddled: @x: Nat -> Bool) -> Type:
  match phase:
    case M.Idle{}:
      F.True_(calm(screen))
    case M.Asking{path, found}:
      Shows(screen, M.Asks{path, found})
    case M.Looking{path}:
      Pair(Shows(screen, M.Saving{}), OwnOk(project, press, e))
    case M.Placing{job}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, e), OwnOk(project, press, e)))
    case M.Entering{job}:
      Pair(Shows(screen, M.Saving{}), JobOk(job, project, press, e))
    case M.Locking{job, f}:
      Pair(Shows(screen, M.Saving{}), JobOk(job, project, press, e))
    case M.Checking{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, e), Holding(w, f, e)))
    case M.Staging{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, e), Holding(w, f, e)))
    case M.Rechecking{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, e), Pair(Holding(w, f, e),
        Kept(version_of(job), M.kept_of(M.folder(w, f))))))
    case M.Renaming{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, e), Pair(Holding(w, f, e),
        Pair(Kept(version_of(job), M.kept_of(M.folder(w, f))), Looked(job, f, w, last, meddled)))))

def Fits(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -w: M.World, -e: Nat, -last: M.World, -meddled: @x: Nat -> Bool) -> Type:
  match ed:
    case M.Editor{open, phase}:
      Pair({open == project : Maybe<&2, M.Held>},
        PhaseOk(phase, open, screen, press, w, e, last, meddled))

# The same after a step of the editor's own.
def After(-now: Now, -project: Maybe<&2, M.Held>, effect: M.Effect) -> Type:
  match effect:
    case M.Effect{ed, disk, new}:
      Fits(ed, L.project.newer(L.is_new(new), new, project), Bool.pick(M.Screen, L.is_new(new), new, shows(now)),
        pressed(L.is_new(new), now), M.changed(world(now), me(now), M.Effect{ed, disk, new}), me(now),
        Bool.pick(M.World, L.is_new(new), M.changed(world(now), me(now), M.Effect{ed, disk, new}), before(now)),
        x => Bool.pick(Bool, L.is_new(new), False{}, since(now, x)))
