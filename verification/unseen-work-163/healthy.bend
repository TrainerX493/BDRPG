import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./steps.bend as S
import ./locks.bend as H
import ./history.bend as Y
import ./free.bend as N
import ./alone.bend as T

# LAW 2, from any button to the six steps in alone.bend.

def Free(-w: M.World) -> Type:
  @f: Nat -> {M.lock_of(M.folder(w, f)) == None{} : Maybe<&2, Nat>}

def Holds(-w: M.World, -path: Nat, -version: Maybe<&2, M.Version>) -> Data:
  {M.look(w, path) == version : Maybe<&2, M.Version>}

def Is(-w: M.World, -e: Nat, -ed: M.Editor) -> Data:
  {M.editor(w, e) == ed : M.Editor}

# Some number of steps gets there.
def Done(-history: List<&2, M.Step>, -e: Nat, -id: Nat, -path: Nat, -work: M.Content) -> Type:
  Exists(Nat, n => L.Went(L.goes_on(n, e, id, history), e, path, Some{work}))

def shape(folder: M.Folder, free: {M.lock_of(folder) == None{} : Maybe<&2, Nat>}) ->
    {folder == M.Folder{M.file_of(folder), None{}, M.kept_of(folder)} : M.Folder}:
  match folder:
    case M.Folder{+file, +lock, +kept}:
      %free : {M.Folder{file, lock, kept} == M.Folder{file, _, kept} : M.Folder}
      {==}

# A step that touches nothing on disk.
def Calm(+w: M.World, e: Nat, next: M.Editor) -> M.World:
  M.changed(w, e, M.Effect{next, M.Untouched{}, M.Saving{}})

def look_in_same(place: Maybe<&2, Nat>, -w: M.World, -e: Nat, -next: M.Editor) ->
    {M.look.in(Calm(w, e, next), place) == M.look.in(w, place) : Maybe<&2, M.Version>}:
  match place:
    case None{}:
      {==}
    case Some{_}:
      {==}

def look_same(+w: M.World, -e: Nat, -next: M.Editor, +path: Nat) ->
    {M.look(Calm(w, e, next), path) == M.look(w, path) : Maybe<&2, M.Version>}:
  look_in_same(M.at(w, path), w, e, next)

def Next(-w: M.World, -e: Nat, -id: Nat, -next: M.Editor) -> Data:
  {M.after(w, M.Go{e, id}) == Calm(w, e, next) : M.World}

def calm_go(-w: M.World, -e: Nat, -id: Nat, -ed: M.Editor, -next: M.Editor, is_ed: Is(w, e, ed),
    does: T.Does(w, e, id, ed, next, M.Untouched{}, M.Saving{})) -> Next(w, e, id, next):
  Equal.cong(M.Effect, M.World, x => M.changed(w, e, x), M.go(w, e, id, M.editor(w, e)),
    M.Effect{next, M.Untouched{}, M.Saving{}},
    T.after(w, e, id, ed, M.Effect{next, M.Untouched{}, M.Saving{}}, is_ed, does))

# What we know carries over such a step to the world after it.
def calm_ed(-w: M.World, -w2: M.World, +e: Nat, -next: M.Editor, is_next: {w2 == Calm(w, e, next) : M.World}) ->
    Is(w2, e, next):
  %Equal.sym(M.World, w2, Calm(w, e, next), is_next) : Is(_, e, next)
  T.me(w, e, next, M.Untouched{}, M.Saving{})

def calm_look(+w: M.World, -w2: M.World, -e: Nat, -next: M.Editor, +path: Nat, -version: Maybe<&2, M.Version>,
    is_next: {w2 == Calm(w, e, next) : M.World}, there: Holds(w, path, version)) -> Holds(w2, path, version):
  %Equal.sym(M.World, w2, Calm(w, e, next), is_next) : Holds(_, path, version)
  Equal.trans(Maybe<&2, M.Version>, M.look(Calm(w, e, next), path), M.look(w, path), version,
    look_same(w, e, next, path), there)

def calm_free(-w: M.World, -w2: M.World, -e: Nat, -next: M.Editor, +is_next: {w2 == Calm(w, e, next) : M.World},
    free: Free(w)) -> Free(w2):
  f => %Equal.sym(M.World, w2, Calm(w, e, next), is_next) :
      {M.lock_of(M.folder(_, f)) == None{} : Maybe<&2, Nat>};
    free(f)

# From an editor about to open the folder.
def Entering(open: Maybe<&2, M.Held>, again: Maybe<&2, Nat>, path: Nat, version: Maybe<&2, M.Version>,
    work: M.Content) -> M.Editor:
  M.Editor{open, M.Entering{M.Job{again, path, version, work}}}

def in_folder(+history: List<&2, M.Step>, +e: Nat, +id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>,
    -path: Nat, +f: Nat, -version: Maybe<&2, M.Version>, +work: M.Content,
    at: {M.at(M.run(history), path) == Some{f} : Maybe<&2, Nat>},
    +there: {M.version_in(f, M.file_of(M.folder(M.run(history), f))) == version : Maybe<&2, M.Version>},
    free: {M.lock_of(M.folder(M.run(history), f)) == None{} : Maybe<&2, Nat>},
    is_ed: Is(M.run(history), e, Entering(open, again, path, version, work))) ->
    Done(history, e, id, path, work):
  +now = {M.folder(M.run(history), f) : M.Folder}
  (6n, T.six(e, id, history, open, again, path, f, M.file_of(now), work, M.kept_of(now),
    (%Equal.sym(Maybe<&2, M.Version>, M.version_in(f, M.file_of(now)), version, there) :
        Is(M.run(history), e, Entering(open, again, path, _, work));
      is_ed, (at, shape(now, free)))))

# Where there is no folder, the save makes one first.
def made(-w: M.World, -e: Nat, -next: M.Editor, +path: Nat, -f: Nat) ->
    {M.at(M.changed(w, e, M.Effect{next, M.Named{path, f}, M.Saving{}}), path) == Some{f} : Maybe<&2, Nat>}:
  %Equal.sym(Bool, Nat.is_eq(path, path), True{}, F.eq_refl(path)) :
    {Bool.pick(Maybe<&2, Nat>, _, Some{f}, M.at(w, path)) == Some{f} : Maybe<&2, Nat>}
  {==}

def makes(-w: M.World, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -work: M.Content,
    at: {M.at(w, path) == None{} : Maybe<&2, Nat>}) ->
    T.Does(w, e, id, Entering(open, again, path, None{}, work), Entering(open, again, path, None{}, work),
      M.Named{path, M.unused(w)}, M.Saving{}):
  %Equal.sym(Maybe<&2, Nat>, M.at(w, path), None{}, at) :
    {M.enter(w, _, M.Job{again, path, None{}, work}, open) ==
      M.Effect{Entering(open, again, path, None{}, work), M.Named{path, M.unused(w)}, M.Saving{}} : M.Effect}
  {==}

def no_folder(+history: List<&2, M.Step>, +e: Nat, +id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>,
    +path: Nat, +work: M.Content, at: {M.at(M.run(history), path) == None{} : Maybe<&2, Nat>},
    is_ed: Is(M.run(history), e, Entering(open, again, path, None{}, work))) ->
    Done(history, e, id, path, work):
  +w = {M.run(history) : M.World}
  +f = {M.unused(w) : Nat}
  -ed = {Entering(open, again, path, None{}, work) : M.Editor}
  -effect = {M.Effect{ed, M.Named{path, f}, M.Saving{}} : M.Effect}
  (7n, T.six(e, id, M.Go{e, id} <> history, open, again, path, f, None{}, work, Nil{},
    %Equal.sym(M.Effect, M.go(w, e, id, M.editor(w, e)), effect,
        T.after(w, e, id, ed, effect, is_ed, makes(w, e, id, open, again, path, work, at))) :
      T.On(M.changed(w, e, _), e, ed, path, f, M.Folder{None{}, None{}, Nil{}});
    (T.me(w, e, ed, M.Named{path, f}, M.Saving{}), (made(w, e, ed, path, f), N.new_folder(w)))))

def enter_at(place: Maybe<&2, Nat>, +history: List<&2, M.Step>, +e: Nat, +id: Nat, -open: Maybe<&2, M.Held>,
    -again: Maybe<&2, Nat>, +path: Nat, -version: Maybe<&2, M.Version>, +work: M.Content,
    at: {M.at(M.run(history), path) == place : Maybe<&2, Nat>},
    there: {M.look.in(M.run(history), place) == version : Maybe<&2, M.Version>}, free: Free(M.run(history)),
    is_ed: Is(M.run(history), e, Entering(open, again, path, version, work))) ->
    Done(history, e, id, path, work):
  match place:
    case None{}:
      no_folder(history, e, id, open, again, path, work, at,
        %Equal.sym(Maybe<&2, M.Version>, None{}, version, there) :
          Is(M.run(history), e, Entering(open, again, path, _, work));
        is_ed)
    case Some{+f}:
      in_folder(history, e, id, open, again, path, f, version, work, at, there, free(f), is_ed)

def enter(+history: List<&2, M.Step>, +e: Nat, +id: Nat, -open: Maybe<&2, M.Held>,
    -again: Maybe<&2, Nat>, +path: Nat, -version: Maybe<&2, M.Version>, +work: M.Content,
    there: Holds(M.run(history), path, version), free: Free(M.run(history)),
    is_ed: Is(M.run(history), e, Entering(open, again, path, version, work))) ->
    Done(history, e, id, path, work):
  enter_at(M.at(M.run(history), path), history, e, id, open, again, path, version, work, {==}, there, free, is_ed)

# One calm step more.
def goes_later(n: Nat, -e: Nat, -id: Nat, -history: List<&2, M.Step>) ->
    {L.goes_on(n, e, id, M.Go{e, id} <> history) == L.goes_on(1n+n, e, id, history) : List<&2, M.Step>}:
  match n:
    case 0n:
      {==}
    case 1n+p:
      Equal.cong(List<&2, M.Step>, List<&2, M.Step>, x => M.Go{e, id} <> x,
        L.goes_on(p, e, id, M.Go{e, id} <> history), L.goes_on(1n+p, e, id, history), goes_later(p, e, id, history))

def later(-history: List<&2, M.Step>, -e: Nat, -id: Nat, -path: Nat, -work: M.Content,
    done: Done(M.Go{e, id} <> history, e, id, path, work)) -> Done(history, e, id, path, work):
  (+n, went) = done
  (1n+n, %goes_later(n, e, id, history) : L.Went(_, e, path, Some{work}); went)

# Save As, from the check whether it is the open project's own folder.
def Placing(held: M.Held, +path: Nat, version: Maybe<&2, M.Version>, work: M.Content) -> M.Editor:
  M.Editor{Some{held}, M.Placing{M.Job{Some{path}, path, version, work}}}

def places(own: Bool, -w: M.World, -e: Nat, -id: Nat, -held: M.Held, -path: Nat, -version: Maybe<&2, M.Version>,
    -work: M.Content, -next: M.Editor, is_own: {M.own(w, held, path) == own : Bool},
    does: {M.place(own, M.Job{Some{path}, path, version, work}, held) == M.Effect{next, M.Untouched{}, M.Saving{}} : M.Effect}) ->
    T.Does(w, e, id, Placing(held, path, version, work), next, M.Untouched{}, M.Saving{}):
  %Equal.sym(Bool, M.own(w, held, path), own, is_own) :
    {M.place(_, M.Job{Some{path}, path, version, work}, held) == M.Effect{next, M.Untouched{}, M.Saving{}} : M.Effect}
  does

# The goal of a Save As, whichever folder it turns out to be.
def Reaches(goal: Maybe<&2, L.Goal>, -history: List<&2, M.Step>, -e: Nat, -id: Nat, -w: M.World, -work: M.Content) -> Type:
  match goal:
    case None{}:
      Unit
    case Some{L.Goal{path, version}}:
      Holds(w, path, version) -> Done(history, e, id, path, work)

def place(own: Bool, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +home: Nat, +mine: M.Version, +work: M.Content,
    +path: Nat, +version: Maybe<&2, M.Version>, is_own: {M.own(M.run(history), M.Held{home, mine, work}, path) == own : Bool},
    free: Free(M.run(history)),
    +is_ed: Is(M.run(history), e, Placing(M.Held{home, mine, work}, path, version, work))) ->
    Reaches(L.aim.at(own, M.Held{home, mine, work}, path, version), history, e, id, M.run(history), work):
  match own:
    case True{}:
      -held = {M.Held{home, mine, work} : M.Held}
      -next = {Entering(Some{held}, Some{path}, home, Some{mine}, work) : M.Editor}
      +step = {calm_go(M.run(history), e, id, Placing(held, path, version, work), next, is_ed,
          places(True{}, M.run(history), e, id, held, path, version, work, next, is_own, {==})) :
        Next(M.run(history), e, id, next)}
      there => later(history, e, id, home, work, enter(M.Go{e, id} <> history, e, id, Some{held}, Some{path}, home,
        Some{mine}, work, calm_look(M.run(history), M.run(M.Go{e, id} <> history), e, next, home, Some{mine}, step, there),
        calm_free(M.run(history), M.run(M.Go{e, id} <> history), e, next, step, free),
        calm_ed(M.run(history), M.run(M.Go{e, id} <> history), e, next, step)))
    case False{}:
      -held = {M.Held{home, mine, work} : M.Held}
      -next = {Entering(Some{held}, Some{path}, path, version, work) : M.Editor}
      +step = {calm_go(M.run(history), e, id, Placing(held, path, version, work), next, is_ed,
          places(False{}, M.run(history), e, id, held, path, version, work, next, is_own, {==})) :
        Next(M.run(history), e, id, next)}
      there => later(history, e, id, path, work, enter(M.Go{e, id} <> history, e, id, Some{held}, Some{path}, path,
        version, work, calm_look(M.run(history), M.run(M.Go{e, id} <> history), e, next, path, version, step, there),
        calm_free(M.run(history), M.run(M.Go{e, id} <> history), e, next, step, free),
        calm_ed(M.run(history), M.run(M.Go{e, id} <> history), e, next, step)))

# The button itself.
def Presses(-w: M.World, -ed: M.Editor, -button: M.Button, -next: M.Editor) -> Data:
  {M.press(w, ed, button) == M.Effect{next, M.Untouched{}, M.Saving{}} : M.Effect}

def calm_press(-w: M.World, -e: Nat, -button: M.Button, -ed: M.Editor, -next: M.Editor, is_ed: Is(w, e, ed),
    does: Presses(w, ed, button, next)) -> {M.after(w, M.Choose{e, button}) == Calm(w, e, next) : M.World}:
  Equal.cong(M.Effect, M.World, x => M.changed(w, e, x), M.press(w, M.editor(w, e), button),
    M.Effect{next, M.Untouched{}, M.Saving{}},
    %Equal.sym(M.Editor, M.editor(w, e), ed, is_ed) :
      {M.press(w, _, button) == M.Effect{next, M.Untouched{}, M.Saving{}} : M.Effect};
    does)

def press_enters(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +button: M.Button, -ed: M.Editor,
    -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, +path: Nat, +version: Maybe<&2, M.Version>, +work: M.Content,
    is_ed: Is(M.run(history), e, ed),
    does: Presses(M.run(history), ed, button, Entering(open, again, path, version, work)),
    free: Free(M.run(history))) ->
    Reaches(Some{L.Goal{path, version}}, M.Choose{e, button} <> history, e, id, M.run(history), work):
  -next = {Entering(open, again, path, version, work) : M.Editor}
  +step = {calm_press(M.run(history), e, button, ed, next, is_ed, does) :
    {M.run(M.Choose{e, button} <> history) == Calm(M.run(history), e, next) : M.World}}
  there => enter(M.Choose{e, button} <> history, e, id, open, again, path, version, work,
    calm_look(M.run(history), M.run(M.Choose{e, button} <> history), e, next, path, version, step, there),
    calm_free(M.run(history), M.run(M.Choose{e, button} <> history), e, next, step, free),
    calm_ed(M.run(history), M.run(M.Choose{e, button} <> history), e, next, step))

def reaches_from(goal: Maybe<&2, L.Goal>, -history: List<&2, M.Step>, -e: Nat, -id: Nat, +w: M.World, -w2: M.World,
    -work: M.Content, -next: M.Editor, is_next: {w2 == Calm(w, e, next) : M.World},
    reaches: Reaches(goal, history, e, id, w2, work)) -> Reaches(goal, history, e, id, w, work):
  match goal:
    case None{}:
      Unit{}
    case Some{L.Goal{+path, +version}}:
      there => reaches(calm_look(w, w2, e, next, path, version, is_next, there))

def own_same(-w: M.World, -w2: M.World, -e: Nat, -next: M.Editor, held: M.Held, -path: Nat, -own: Bool,
    is_next: {w2 == Calm(w, e, next) : M.World}, is_own: {M.own(w, held, path) == own : Bool}) ->
    {M.own(w2, held, path) == own : Bool}:
  match held:
    case M.Held{+home, +version, +work}:
      %Equal.sym(M.World, w2, Calm(w, e, next), is_next) : {M.own(_, M.Held{home, version, work}, path) == own : Bool}
      is_own

def press_places(+own: Bool, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +button: M.Button, -ed: M.Editor,
    +home: Nat, +mine: M.Version, +work: M.Content, +path: Nat, +version: Maybe<&2, M.Version>,
    is_own: {M.own(M.run(history), M.Held{home, mine, work}, path) == own : Bool},
    is_ed: Is(M.run(history), e, ed),
    does: Presses(M.run(history), ed, button, Placing(M.Held{home, mine, work}, path, version, work)),
    free: Free(M.run(history))) ->
    Reaches(L.aim.at(own, M.Held{home, mine, work}, path, version), M.Choose{e, button} <> history, e, id,
      M.run(history), work):
  -next = {Placing(M.Held{home, mine, work}, path, version, work) : M.Editor}
  +h1 = {M.Choose{e, button} <> history : List<&2, M.Step>}
  +step = {calm_press(M.run(history), e, button, ed, next, is_ed, does) :
    {M.run(M.Choose{e, button} <> history) == Calm(M.run(history), e, next) : M.World}}
  reaches_from(L.aim.at(own, M.Held{home, mine, work}, path, version), h1, e, id, M.run(history), M.run(h1), work, next,
    step, place(own, h1, e, id, home, mine, work, path, version,
      own_same(M.run(history), M.run(h1), e, next, M.Held{home, mine, work}, path, own, step, is_own),
      calm_free(M.run(history), M.run(h1), e, next, step, free), calm_ed(M.run(history), M.run(h1), e, next, step)))

# What the button writes, from the project on the screen.
def Writes(button: M.Button, -history: List<&2, M.Step>, -e: Nat, -id: Nat, goal: Maybe<&2, L.Goal>) -> Type:
  match goal:
    case None{}:
      Unit
    case Some{L.Goal{path, version}}:
      Holds(M.run(history), path, version) -> Exists(Nat, n =>
        L.Went(L.goes_on(n, e, id, M.Choose{e, button} <> history), e, path,
          L.written(Some{L.Pressed{button, history}}, e)))

def with_work(goal: Maybe<&2, L.Goal>, button: M.Button, -history: List<&2, M.Step>, -e: Nat, -id: Nat, -work: M.Content,
    same: {L.written(Some{L.Pressed{button, history}}, e) == Some{work} : Maybe<&2, M.Content>},
    reaches: Reaches(goal, M.Choose{e, button} <> history, e, id, M.run(history), work)) ->
    Writes(button, history, e, id, goal):
  match goal:
    case None{}:
      Unit{}
    case Some{L.Goal{+path, +version}}:
      there => %Equal.sym(Maybe<&2, M.Content>, L.written(Some{L.Pressed{button, history}}, e), Some{work}, same) :
          Exists(Nat, n => L.Went(L.goes_on(n, e, id, M.Choose{e, button} <> history), e, path, _));
        reaches(there)

# Each button, for an editor that isn't saving and shows no question.

def Knows(-open: Maybe<&2, M.Held>, -history: List<&2, M.Step>, -e: Nat) -> Data:
  {open == L.project(history, e) : Maybe<&2, M.Held>}

def work_known(-held: M.Held, -history: List<&2, M.Step>, -e: Nat, knows: Knows(Some{held}, history, e)) ->
    {L.work_of(L.project(history, e)) == L.work_of(Some{held}) : Maybe<&2, M.Content>}:
  Equal.cong(Maybe<&2, M.Held>, Maybe<&2, M.Content>, x => L.work_of(x), L.project(history, e), Some{held},
    Equal.sym(Maybe<&2, M.Held>, Some{held}, L.project(history, e), knows))

def EdIs(-history: List<&2, M.Step>, -e: Nat, -open: Maybe<&2, M.Held>, -phase: M.Phase) -> Data:
  Is(M.run(history), e, M.Editor{open, phase})

def offers(-found: Maybe<&2, M.Version>, -held: M.Held, -path: Nat, -work: M.Content,
    -home: Nat, -mine: M.Version, none: {found == None{} : Maybe<&2, M.Version>}) ->
    {M.save_as(False{}, found, M.Held{home, mine, work}, path) ==
      M.Effect{Placing(M.Held{home, mine, work}, path, None{}, work), M.Untouched{}, M.Saving{}} : M.Effect}:
  %Equal.sym(Maybe<&2, M.Version>, found, None{}, none) :
    {M.save_as(False{}, _, M.Held{home, mine, work}, path) ==
      M.Effect{Placing(M.Held{home, mine, work}, path, None{}, work), M.Untouched{}, M.Saving{}} : M.Effect}
  {==}

def rewrite_own(own: Bool, -w: M.World, -held: M.Held, -path: Nat, -effect: M.Effect,
    is_own: {M.own(w, held, path) == own : Bool},
    does: {M.save_as(own, M.look(w, path), held, path) == effect : M.Effect}) ->
    {M.save_as(M.own(w, held, path), M.look(w, path), held, path) == effect : M.Effect}:
  %Equal.sym(Bool, M.own(w, held, path), own, is_own) : {M.save_as(_, M.look(w, path), held, path) == effect : M.Effect}
  does

def save_as_writes(own: Bool, +history: List<&2, M.Step>, +e: Nat, +id: Nat, +path: Nat, +home: Nat, +mine: M.Version,
    +work: M.Content, +is_own: {M.own(M.run(history), M.Held{home, mine, work}, path) == own : Bool},
    is_ed: EdIs(history, e, Some{M.Held{home, mine, work}}, M.Idle{}),
    knows: Knows(Some{M.Held{home, mine, work}}, history, e), free: Free(M.run(history))) ->
    Writes(M.SaveAs{path}, history, e, id, L.aim.at(own, M.Held{home, mine, work}, path, None{})):
  match own:
    case True{}:
      with_work(Some{L.Goal{home, Some{mine}}}, M.SaveAs{path}, history, e, id, work,
        work_known(M.Held{home, mine, work}, history, e, knows),
        press_enters(history, e, id, M.SaveAs{path}, M.Editor{Some{M.Held{home, mine, work}}, M.Idle{}},
          Some{M.Held{home, mine, work}}, None{}, home, Some{mine}, work, is_ed,
          rewrite_own(True{}, M.run(history), M.Held{home, mine, work}, path,
            M.Effect{Entering(Some{M.Held{home, mine, work}}, None{}, home, Some{mine}, work), M.Untouched{}, M.Saving{}},
            is_own, {==}), free))
    case False{}:
      +there =>
        with_work(Some{L.Goal{path, None{}}}, M.SaveAs{path}, history, e, id, work,
          work_known(M.Held{home, mine, work}, history, e, knows),
          press_places(False{}, history, e, id, M.SaveAs{path}, M.Editor{Some{M.Held{home, mine, work}}, M.Idle{}},
            home, mine, work, path, None{}, is_own, is_ed,
            rewrite_own(False{}, M.run(history), M.Held{home, mine, work}, path,
              M.Effect{Placing(M.Held{home, mine, work}, path, None{}, work), M.Untouched{}, M.Saving{}},
              is_own, offers(M.look(M.run(history), path), M.Held{home, mine, work}, path, work, home, mine, there)),
            free))(there)

def choice_writes(+history: List<&2, M.Step>, +e: Nat, +id: Nat, button: M.Button, open: Maybe<&2, M.Held>,
    is_ed: EdIs(history, e, open, M.Idle{}), knows: Knows(open, history, e), free: Free(M.run(history))) ->
    Writes(button, history, e, id, L.aim.choice(M.run(history), button, open)):
  match button open:
    case M.Edit{_} _:
      Unit{}
    case M.Open{_} _:
      Unit{}
    case M.Yes{} _:
      Unit{}
    case M.No{} _:
      Unit{}
    case M.Save{} None{}:
      Unit{}
    case M.SaveAs{_} None{}:
      Unit{}
    case M.New{+path} +open:
      with_work(Some{L.Goal{path, None{}}}, M.New{path}, history, e, id, M.blank(), {==},
        press_enters(history, e, id, M.New{path}, M.Editor{open, M.Idle{}}, open, None{}, path, None{}, M.blank(), is_ed,
          {==}, free))
    case M.Save{} Some{M.Held{+home, +mine, +work}}:
      with_work(Some{L.Goal{home, Some{mine}}}, M.Save{}, history, e, id, work,
        work_known(M.Held{home, mine, work}, history, e, knows),
        press_enters(history, e, id, M.Save{}, M.Editor{Some{M.Held{home, mine, work}}, M.Idle{}},
          Some{M.Held{home, mine, work}}, None{}, home, Some{mine}, work, is_ed, {==}, free))
    case M.SaveAs{+path} Some{M.Held{+home, +mine, +work}}:
      save_as_writes(M.own(M.run(history), M.Held{home, mine, work}, path), history, e, id, path, home, mine, work,
        {==}, is_ed, knows, free)

# And for one that shows a question.
def answer_writes(+history: List<&2, M.Step>, +e: Nat, +id: Nat, button: M.Button, open: Maybe<&2, M.Held>, +path: Nat,
    +found: Maybe<&2, M.Version>, is_ed: EdIs(history, e, open, M.Asking{path, found}), knows: Knows(open, history, e),
    free: Free(M.run(history))) ->
    Writes(button, history, e, id, L.aim.answer(M.run(history), button, open, path, found)):
  match button open:
    case M.Edit{_} _:
      Unit{}
    case M.Open{_} _:
      Unit{}
    case M.New{_} _:
      Unit{}
    case M.Save{} _:
      Unit{}
    case M.SaveAs{_} _:
      Unit{}
    case M.No{} _:
      Unit{}
    case M.Yes{} None{}:
      Unit{}
    case M.Yes{} Some{M.Held{+home, +mine, +work}}:
      +own = {M.own(M.run(history), M.Held{home, mine, work}, path) : Bool}
      with_work(L.aim.at(own, M.Held{home, mine, work}, path, found), M.Yes{}, history, e, id, work,
        work_known(M.Held{home, mine, work}, history, e, knows),
        press_places(own, history, e, id, M.Yes{}, M.Editor{Some{M.Held{home, mine, work}}, M.Asking{path, found}},
          home, mine, work, path, found, {==}, is_ed, {==}, free))

# Every state the editor can be in when nobody is saving.

def calm_aim(screen: M.Screen, -w: M.World, -button: M.Button, -project: Maybe<&2, M.Held>,
    calm: F.True_(P.calm(screen))) ->
    {L.aim(w, screen, button, project) == L.aim.choice(w, button, project) : Maybe<&2, L.Goal>}:
  match screen:
    case M.Same{}:
      {==}
    case M.Editing{_}:
      {==}
    case M.Opened{_, _}:
      {==}
    case M.Saved{_, _}:
      {==}
    case M.Stopped{}:
      {==}
    case M.Gone{}:
      {==}
    case M.Saving{}:
      {==}
    case M.Asks{+path, +found}:
      Empty.absurd({L.aim(w, M.Asks{path, found}, button, project) == L.aim.choice(w, button, project) : Maybe<&2, L.Goal>},
        F.never(calm))

def Writes_now(+history: List<&2, M.Step>, +e: Nat, -id: Nat, +button: M.Button, project: Maybe<&2, M.Held>) -> Type:
  Writes(button, history, e, id, L.aim(M.run(history), L.screen(history, e), button, project))

def at_rest(+history: List<&2, M.Step>, +e: Nat, open: Maybe<&2, M.Held>, phase: M.Phase, quiet: L.Quiet(history),
    ok: P.PhaseOk(phase, open, L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e,
      L.last(history, e), x => L.slipped(history, e, x))) -> N.Rests(phase):
  N.rests(phase, open, L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e,
    L.last(history, e), x => L.slipped(history, e, x), ok, quiet(e))

def in_phase(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +button: M.Button, +open: Maybe<&2, M.Held>, phase: M.Phase,
    is_ed: EdIs(history, e, open, phase), knows: Knows(open, history, e), quiet: L.Quiet(history),
    ok: P.PhaseOk(phase, open, L.screen(history, e), L.press(history, e), L.since(history, e), M.run(history), e,
      L.last(history, e), x => L.slipped(history, e, x))) -> Writes_now(history, e, id, button, open):
  match phase:
    case M.Idle{}:
      %Equal.sym(Maybe<&2, L.Goal>, L.aim(M.run(history), L.screen(history, e), button, open),
          L.aim.choice(M.run(history), button, open), calm_aim(L.screen(history, e), M.run(history), button, open, ok)) :
        Writes(button, history, e, id, _)
      choice_writes(history, e, id, button, open, is_ed, knows, f => N.free(history, f, quiet))
    case M.Asking{+path, +found}:
      %Equal.sym(M.Screen, L.screen(history, e), M.Asks{path, found}, ok) :
        Writes(button, history, e, id, L.aim(M.run(history), _, button, open))
      answer_writes(history, e, id, button, open, path, found, is_ed, knows, f => N.free(history, f, quiet))
    case M.Looking{+a}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Looking{a}, quiet, ok))
    case M.Placing{+a}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Placing{a}, quiet, ok))
    case M.Entering{+a}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Entering{a}, quiet, ok))
    case M.Locking{+a, +b}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Locking{a, b}, quiet, ok))
    case M.Checking{+a, +b}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Checking{a, b}, quiet, ok))
    case M.Staging{+a, +b}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Staging{a, b}, quiet, ok))
    case M.Rechecking{+a, +b}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Rechecking{a, b}, quiet, ok))
    case M.Renaming{+a, +b}:
      Empty.absurd(Writes_now(history, e, id, button, open), at_rest(history, e, open, M.Renaming{a, b}, quiet, ok))

def with_editor(+history: List<&2, M.Step>, +e: Nat, +id: Nat, +button: M.Button, ed: M.Editor,
    is_ed: Is(M.run(history), e, ed), quiet: L.Quiet(history),
    ok: P.Fits(ed, L.project(history, e), L.screen(history, e), L.press(history, e), L.since(history, e),
      M.run(history), e, L.last(history, e), x => L.slipped(history, e, x))) ->
    Writes_now(history, e, id, button, L.project(history, e)):
  match ed:
    case M.Editor{+open, +phase}:
      (+same, rest) = ok
      %same : Writes_now(history, e, id, button, _)
      in_phase(history, e, id, button, open, phase, is_ed, same, quiet, rest)

def through(+history: List<&2, M.Step>, +e: Nat, +button: M.Button, +id: Nat, -path: Nat, -version: Maybe<&2, M.Version>,
    quiet: L.Quiet(history),
    wanted: {L.aim(M.run(history), L.screen(history, e), button, L.project(history, e)) == Some{L.Goal{path, version}} : Maybe<&2, L.Goal>}) ->
    Writes(button, history, e, id, Some{L.Goal{path, version}}):
  %wanted : Writes(button, history, e, id, _)
  with_editor(history, e, id, button, M.editor(M.run(history), e), {==}, quiet, Y.good(history, e))
