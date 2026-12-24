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

# The place that a Save As or a Yes is for, and the open project then.
type Choice is Data:
  Choice{project: Maybe<&2, M.Held>, path: Nat}

def asked(screen: M.Screen, project: Maybe<&2, M.Held>) -> Maybe<&2, Choice>:
  match screen:
    case M.Asks{path, _}:
      Some{Choice{project, path}}
    case _:
      None{}

def chosen(press: Maybe<&2, L.Press>, +e: Nat) -> Maybe<&2, Choice>:
  match press:
    case Some{L.Pressed{M.SaveAs{path}, before}}:
      Some{Choice{L.project(before, e), path}}
    case Some{L.Pressed{M.Yes{}, +before}}:
      asked(L.screen(before, e), L.project(before, e))
    case _:
      None{}

# `path` is that place, so a Save of the open project is allowed too once it leads to its folder.
# An editor without a project never gets there.
def HomeOk(project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat, -path: Nat) -> Data:
  match project:
    case None{}:
      Empty
    case Some{held}:
      {chosen(press, e) == Some{Choice{Some{held}, path}} : Maybe<&2, Choice>}

def AgainOk(again: Maybe<&2, Nat>, project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -e: Nat) -> Data:
  match again:
    case None{}:
      Unit
    case Some{path}:
      HomeOk(project, press, e, path)

# `moments` are those since the button was pressed.
def JobOk(job: M.Job, -project: Maybe<&2, M.Held>, -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>,
    -e: Nat) -> Data:
  match job:
    case M.Job{again, path, version, work}:
      Both(Among(L.Goal{path, version}, L.goals(press, moments, e)),
        Both({L.written(press, e) == Some{work} : Maybe<&2, M.Content>},
          AgainOk(again, project, press, e)))

# The copy of an unreadable file has been made.
def Kept(version: Maybe<&2, M.Version>, copies: List<&2, M.Content>) -> Type:
  match version:
    case None{}:
      Unit
    case Some{M.Version{_, M.Manifest{_, M.Damaged{bytes}}}}:
      L.Holds(M.Damaged{bytes}, copies)
    case _:
      Unit

# An outside program put the version that is there now, if any.
def Slipped(there: Maybe<&2, M.Version>, -slipped: @x: M.Version -> Bool) -> Data:
  match there:
    case None{}:
      Unit
    case Some{version}:
      {slipped(version) == True{} : Bool}

# `last` is the world at this editor's latest step, and `slipped` says which versions an outside
# program put in their folders since.
def Looked(job: M.Job, +f: Nat, -w: M.World, -last: M.World, -slipped: @x: M.Version -> Bool) -> Type:
  match job:
    case M.Job{_, path, version, _}:
      Pair({M.at(last, path) == Some{f} : Maybe<&2, Nat>},
        Pair({M.inside(last, f) == version : Maybe<&2, M.Version>},
          Or({M.inside(w, f) == version : Maybe<&2, M.Version>}, Slipped(M.inside(w, f), slipped))))

def version_of(job: M.Job) -> Maybe<&2, M.Version>:
  match job:
    case M.Job{_, _, version, _}:
      version

def Holding(-w: M.World, -f: Nat, -e: Nat) -> Data:
  {M.lock_of(M.folder(w, f)) == Some{e} : Maybe<&2, Nat>}

def Shows(-screen: M.Screen, -now: M.Screen) -> Type:
  {screen == now : M.Screen}

def saving(screen: M.Screen) -> Bool:
  match screen:
    case M.Saving{}:
      True{}
    case _:
      False{}

# Neither saving nor asking.
def calm(screen: M.Screen) -> Bool:
  match screen:
    case M.Saving{}:
      False{}
    case M.Asks{_, _}:
      False{}
    case _:
      True{}

# What the supporting results also speak of: a file that no save may replace, and a step that may
# change what its user works on.
def is_barred(version: M.Version) -> Bool:
  match version:
    case M.Version{_, M.Manifest{_, M.Barred{_}}}:
      True{}
    case _:
      False{}

def may_change(step: M.Step) -> Bool:
  match step:
    case M.Choose{_, M.Edit{_}}:
      True{}
    case M.Choose{_, M.Open{_}}:
      True{}
    case M.Crash{_}:
      True{}
    case _:
      False{}

def UnlessSaved(screen: M.Screen, -before: Maybe<&2, M.Held>, -now: Maybe<&2, M.Held>) -> Type:
  match screen:
    case M.Saved{_, _}:
      Unit
    case _:
      {now == before : Maybe<&2, M.Held>}

# What the history says about editor `e` before its next step, and that step. `moments` are those
# since its button, and `slipped` says what outside programs put anywhere since `last`.
type Now is Type:
  Now{w: M.World, e: Nat, step: M.Step, before: List<&2, M.Step>, screen: M.Screen,
    press: Maybe<&2, L.Press>, moments: List<&2, M.World>, last: M.World, slipped: @x: M.Version -> Bool}

def world(now: Now) -> M.World:
  match now:
    case Now{w, _, _, _, _, _, _, _, _}:
      w

def me(now: Now) -> Nat:
  match now:
    case Now{_, e, _, _, _, _, _, _, _}:
      e

def shows(now: Now) -> M.Screen:
  match now:
    case Now{_, _, _, _, screen, _, _, _, _}:
      screen

# What the history says after the step, which showed `new` and led to `w`.
def pressed(+new: M.Screen, now: Now) -> Maybe<&2, L.Press>:
  match now:
    case Now{_, _, step, before, _, press, _, _, _}:
      L.press.newer(L.is_new(new), new, step, before, press)

# The moments before the step that still count after it.
def earlier(new: M.Screen, now: Now) -> List<&2, M.World>:
  match now:
    case Now{_, _, step, _, _, _, moments, _, _}:
      Bool.pick(List<&2, M.World>, L.presses(L.is_new(new), step), Nil{}, moments)

def last(new: M.Screen, now: Now, w: M.World) -> M.World:
  match now:
    case Now{_, _, step, _, _, _, _, last, _}:
      Bool.pick(M.World, L.counts(step, new), w, last)

def slipped(new: M.Screen, now: Now, x: M.Version) -> Bool:
  match now:
    case Now{_, _, step, _, _, _, _, _, slipped}:
      Bool.pick(Bool, L.counts(step, new), False{}, slipped(x))

def PhaseOk(phase: M.Phase, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool) -> Type:
  match phase:
    case M.Idle{}:
      F.True_(calm(screen))
    case M.Asking{path, found}:
      Shows(screen, M.Asks{path, found})
    case M.Looking{path}:
      Pair(Shows(screen, M.Saving{}), HomeOk(project, press, e, path))
    case M.Placing{job}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, moments, e),
        HomeOk(project, press, e, M.path_of(job))))
    case M.Entering{job}:
      Pair(Shows(screen, M.Saving{}), JobOk(job, project, press, moments, e))
    case M.Locking{job, f}:
      Pair(Shows(screen, M.Saving{}), JobOk(job, project, press, moments, e))
    case M.Checking{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, moments, e), Holding(w, f, e)))
    case M.Staging{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, moments, e), Holding(w, f, e)))
    case M.Rechecking{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, moments, e), Pair(Holding(w, f, e),
        Kept(version_of(job), M.kept_of(M.folder(w, f))))))
    case M.Renaming{job, f}:
      Pair(Shows(screen, M.Saving{}), Pair(JobOk(job, project, press, moments, e), Pair(Holding(w, f, e),
        Pair(Kept(version_of(job), M.kept_of(M.folder(w, f))), Looked(job, f, w, last, slipped)))))

def Fits(ed: M.Editor, -project: Maybe<&2, M.Held>, -screen: M.Screen, -press: Maybe<&2, L.Press>,
    -moments: List<&2, M.World>, -w: M.World, -e: Nat, -last: M.World, -slipped: @x: M.Version -> Bool) -> Type:
  match ed:
    case M.Editor{open, phase}:
      Pair({open == project : Maybe<&2, M.Held>},
        PhaseOk(phase, open, screen, press, moments, w, e, last, slipped))

# The same after a step of the editor's own.
def After(-now: Now, -project: Maybe<&2, M.Held>, effect: M.Effect) -> Type:
  match effect:
    case M.Effect{ed, disk, new}:
      Fits(ed, L.project.newer(L.is_new(new), new, project), Bool.pick(M.Screen, L.is_new(new), new, shows(now)),
        pressed(new, now), M.changed(world(now), me(now), M.Effect{ed, disk, new}) <> earlier(new, now),
        M.changed(world(now), me(now), M.Effect{ed, disk, new}), me(now),
        last(new, now, M.changed(world(now), me(now), M.Effect{ed, disk, new})), x => slipped(new, now, x))

# One more moment allows no less.
def pick_later(led: Bool, before: Bool, -goals: List<&2, L.Goal>, -goal: L.Goal,
    among: Among(goal, Bool.pick(List<&2, L.Goal>, before, goals, Nil{}))) ->
    Among(goal, Bool.pick(List<&2, L.Goal>, Bool.or(led, before), goals, Nil{})):
  match led before:
    case True{} True{}:
      among
    case True{} False{}:
      Empty.absurd(Among(goal, goals), among)
    case False{} _:
      among

def home_later(project: Maybe<&2, M.Held>, +now: M.World, +moments: List<&2, M.World>, +path: Nat, -goal: L.Goal,
    among: Among(goal, L.home(moments, project, path))) -> Among(goal, L.home(now <> moments, project, path)):
  match project:
    case None{}:
      among
    case Some{+held}:
      pick_later(M.own(now, held, path), L.led_home(moments, held, path), L.own(Some{held}), goal, among)

def agreed_later(screen: M.Screen, +now: M.World, +moments: List<&2, M.World>, +project: Maybe<&2, M.Held>, -goal: L.Goal,
    among: Among(goal, L.agreed(screen, moments, project))) -> Among(goal, L.agreed(screen, now <> moments, project)):
  match screen among:
    case M.Asks{+path, _} Inl{same}:
      Inl{same}
    case M.Asks{+path, _} Inr{rest}:
      Inr{home_later(project, now, moments, path, goal, rest)}
    case M.Same{} none:
      none
    case M.Editing{_} none:
      none
    case M.Opened{_, _} none:
      none
    case M.Saving{} none:
      none
    case M.Saved{_, _} none:
      none
    case M.Stopped{} none:
      none
    case M.Gone{} none:
      none

def goals_later(press: Maybe<&2, L.Press>, +now: M.World, +moments: List<&2, M.World>, +e: Nat, -goal: L.Goal,
    among: Among(goal, L.goals(press, moments, e))) -> Among(goal, L.goals(press, now <> moments, e)):
  match press among:
    case None{} none:
      none
    case Some{L.Pressed{M.Save{}, _}} among:
      among
    case Some{L.Pressed{M.New{_}, _}} among:
      among
    case Some{L.Pressed{M.SaveAs{+path}, +before}} Inl{same}:
      Inl{same}
    case Some{L.Pressed{M.SaveAs{+path}, +before}} Inr{rest}:
      Inr{home_later(L.project(before, e), now, moments, path, goal, rest)}
    case Some{L.Pressed{M.Yes{}, +before}} among:
      agreed_later(L.screen(before, e), now, moments, L.project(before, e), goal, among)
    case Some{L.Pressed{M.Edit{_}, _}} none:
      none
    case Some{L.Pressed{M.Open{_}, _}} none:
      none
    case Some{L.Pressed{M.No{}, _}} none:
      none

def job_later(job: M.Job, -project: Maybe<&2, M.Held>, +press: Maybe<&2, L.Press>, +now: M.World,
    +moments: List<&2, M.World>, +e: Nat, ok: JobOk(job, project, press, moments, e)) ->
    JobOk(job, project, press, now <> moments, e):
  match job:
    case M.Job{_, +path, +version, _}:
      (among, rest) = ok
      (goals_later(press, now, moments, e, L.Goal{path, version}, among), rest)

# Once the chosen path leads to the open project's folder, a Save of that is allowed.
def project_in(choice: Maybe<&2, Choice>) -> Maybe<&2, M.Held>:
  match choice:
    case Some{Choice{project, _}}:
      project
    case None{}:
      None{}

def path_in(choice: Maybe<&2, Choice>) -> Nat:
  match choice:
    case Some{Choice{_, path}}:
      path
    case None{}:
      0n

def OwnAt(held: M.Held, -moments: List<&2, M.World>, -project: Maybe<&2, M.Held>, -path: Nat) -> Data:
  match held:
    case M.Held{home, version, work}:
      Both(Among(L.Goal{home, Some{version}}, L.home(moments, project, path)),
        {L.work_of(project) == Some{work} : Maybe<&2, M.Content>})

def OwnOk(held: M.Held, -press: Maybe<&2, L.Press>, -moments: List<&2, M.World>, -e: Nat) -> Data:
  match held:
    case M.Held{home, version, work}:
      Both(Among(L.Goal{home, Some{version}}, L.goals(press, moments, e)),
        {L.written(press, e) == Some{work} : Maybe<&2, M.Content>})

def own_at(+held: M.Held, +now: M.World, -moments: List<&2, M.World>, +path: Nat, led: F.True_(M.own(now, held, path))) ->
    OwnAt(held, now <> moments, Some{held}, path):
  match held:
    case M.Held{+home, +version, +work}:
      (%Equal.sym(Bool, M.own(now, M.Held{home, version, work}, path), True{}, led) :
          Among(L.Goal{home, Some{version}}, Bool.pick(List<&2, L.Goal>, Bool.or(_, L.led_home(moments, M.Held{home, version, work}, path)),
            [L.Goal{home, Some{version}}], Nil{}));
        Inl{{==}}, {==})

def own_there(+held: M.Held, +now: M.World, -moments: List<&2, M.World>, -project: Maybe<&2, M.Held>, +path: Nat, -to: Nat,
    +chosen: {Some{Choice{project, to}} == Some{Choice{Some{held}, path}} : Maybe<&2, Choice>},
    led: F.True_(M.own(now, held, path))) -> OwnAt(held, now <> moments, project, to):
  %Equal.sym(Maybe<&2, M.Held>, project, Some{held},
      Equal.cong(Maybe<&2, Choice>, Maybe<&2, M.Held>, c => project_in(c), Some{Choice{project, to}}, Some{Choice{Some{held}, path}}, chosen)) :
    OwnAt(held, now <> moments, _, to)
  %Equal.sym(Nat, to, path,
      Equal.cong(Maybe<&2, Choice>, Nat, c => path_in(c), Some{Choice{project, to}}, Some{Choice{Some{held}, path}}, chosen)) :
    OwnAt(held, now <> moments, Some{held}, _)
  own_at(held, now, moments, path, led)

def none_chosen(choice: Maybe<&2, Choice>) -> Type:
  match choice:
    case None{}:
      Unit
    case Some{_}:
      Empty

def not_chosen(-claim: Type, -choice: Choice, none: {None{} == Some{choice} : Maybe<&2, Choice>}) -> claim:
  Empty.absurd(claim, %none : none_chosen(_); Unit{})

def OwnAgreed(held: M.Held, -screen: M.Screen, -moments: List<&2, M.World>, -project: Maybe<&2, M.Held>) -> Data:
  match held:
    case M.Held{home, version, work}:
      Both(Among(L.Goal{home, Some{version}}, L.agreed(screen, moments, project)),
        {L.work_of(project) == Some{work} : Maybe<&2, M.Content>})

def one_more(held: M.Held, -moments: List<&2, M.World>, -project: Maybe<&2, M.Held>, -path: Nat,
    -found: Maybe<&2, M.Version>, own: OwnAt(held, moments, project, path)) ->
    OwnAgreed(held, M.Asks{path, found}, moments, project):
  match held:
    case M.Held{_, _, _}:
      (among, wrote) = own
      (Inr{among}, wrote)

def own_agreed(screen: M.Screen, +held: M.Held, +now: M.World, -moments: List<&2, M.World>, -project: Maybe<&2, M.Held>,
    +path: Nat, chose: {asked(screen, project) == Some{Choice{Some{held}, path}} : Maybe<&2, Choice>},
    led: F.True_(M.own(now, held, path))) -> OwnAgreed(held, screen, now <> moments, project):
  match screen:
    case M.Asks{+to, +found}:
      one_more(held, now <> moments, project, to, found, own_there(held, now, moments, project, path, to, chose, led))
    case M.Same{}:
      not_chosen(OwnAgreed(held, M.Same{}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Editing{+work}:
      not_chosen(OwnAgreed(held, M.Editing{work}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Opened{+at, +version}:
      not_chosen(OwnAgreed(held, M.Opened{at, version}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Saving{}:
      not_chosen(OwnAgreed(held, M.Saving{}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Saved{+at, +version}:
      not_chosen(OwnAgreed(held, M.Saved{at, version}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Stopped{}:
      not_chosen(OwnAgreed(held, M.Stopped{}, now <> moments, project), Choice{Some{held}, path}, chose)
    case M.Gone{}:
      not_chosen(OwnAgreed(held, M.Gone{}, now <> moments, project), Choice{Some{held}, path}, chose)

def from_yes(held: M.Held, -before: List<&2, M.Step>, -moments: List<&2, M.World>, -e: Nat,
    own: OwnAgreed(held, L.screen(before, e), moments, L.project(before, e))) ->
    OwnOk(held, Some{L.Pressed{M.Yes{}, before}}, moments, e):
  match held:
    case M.Held{_, _, _}:
      own

def from_save_as(held: M.Held, -to: Nat, -before: List<&2, M.Step>, -moments: List<&2, M.World>, -e: Nat,
    own: OwnAt(held, moments, L.project(before, e), to)) -> OwnOk(held, Some{L.Pressed{M.SaveAs{to}, before}}, moments, e):
  match held:
    case M.Held{_, _, _}:
      (among, wrote) = own
      (Inr{among}, wrote)

def home_own(press: Maybe<&2, L.Press>, +e: Nat, +held: M.Held, +now: M.World, -moments: List<&2, M.World>, +path: Nat,
    chose: HomeOk(Some{held}, press, e, path), led: F.True_(M.own(now, held, path))) -> OwnOk(held, press, now <> moments, e):
  match press:
    case Some{L.Pressed{M.SaveAs{+to}, +before}}:
      from_save_as(held, to, before, now <> moments, e,
        own_there(held, now, moments, L.project(before, e), path, to, chose, led))
    case Some{L.Pressed{M.Yes{}, +before}}:
      from_yes(held, before, now <> moments, e,
        own_agreed(L.screen(before, e), held, now, moments, L.project(before, e), path, chose, led))
    case None{}:
      not_chosen(OwnOk(held, None{}, now <> moments, e), Choice{Some{held}, path}, chose)
    case Some{L.Pressed{M.Save{}, +before}}:
      not_chosen(OwnOk(held, Some{L.Pressed{M.Save{}, before}}, now <> moments, e), Choice{Some{held}, path}, chose)
    case Some{L.Pressed{M.New{+to}, +before}}:
      not_chosen(OwnOk(held, Some{L.Pressed{M.New{to}, before}}, now <> moments, e), Choice{Some{held}, path}, chose)
    case Some{L.Pressed{M.Edit{+work}, +before}}:
      not_chosen(OwnOk(held, Some{L.Pressed{M.Edit{work}, before}}, now <> moments, e), Choice{Some{held}, path}, chose)
    case Some{L.Pressed{M.Open{+to}, +before}}:
      not_chosen(OwnOk(held, Some{L.Pressed{M.Open{to}, before}}, now <> moments, e), Choice{Some{held}, path}, chose)
    case Some{L.Pressed{M.No{}, +before}}:
      not_chosen(OwnOk(held, Some{L.Pressed{M.No{}, before}}, now <> moments, e), Choice{Some{held}, path}, chose)
