import Base

# How BDRPG saves, one step at a time. README.md maps every step to the Rust code.
# Editors, folders, file identities and folder names ("paths") are all plain numbers.

# What a project.json holds. The numbers stand for the exact bytes.
type Content is Data:
  Project{work: Nat}    # a project this build opens
  Damaged{bytes: Nat}   # a file it can't read, which a save may replace after keeping a copy
  Barred{bytes: Nat}    # a project from an earlier version, a link or another special file

type Manifest is Data:
  Manifest{id: Nat, content: Content}

# One exact version of a project: the folder, the file in it and what that file holds.
type Version is Data:
  Version{folder: Nat, file: Manifest}

# A project open in an editor: the name it was opened or saved under, the version that
# editor last opened or saved, and the work on its screen.
type Held is Data:
  Held{path: Nat, version: Version, work: Content}

# A save that has begun: where to, what it may replace, and what it writes. After a change
# underneath, a Save As asks `again` about the place its user chose. Other saves stop.
type Job is Data:
  Job{again: Maybe<&2, Nat>, path: Nat, expect: Maybe<&2, Version>, work: Content}

# What an editor does next.
type Phase is Data:
  Idle{}
  Asking{path: Nat, found: Maybe<&2, Version>}   # waits for Yes or No
  Looking{path: Nat}                             # looks again after a change
  Placing{job: Job}                              # Save As: is this the open project's own folder?
  Entering{job: Job}                             # opens the folder, or makes it
  Locking{job: Job, folder: Nat}
  Checking{job: Job, folder: Nat}
  Staging{job: Job, folder: Nat}                 # keeps the copy, writes the new file beside
  Rechecking{job: Job, folder: Nat}
  Renaming{job: Job, folder: Nat}

type Editor is Data:
  Editor{project: Maybe<&2, Held>, phase: Phase}

# `kept` lists every copy ever put in the folder, even if somebody removes it later.
type Folder is Data:
  Folder{file: Maybe<&2, Manifest>, lock: Maybe<&2, Nat>, kept: List<&2, Content>}

# Numbered entries, latest first. A number without an entry has the default.
type Table<-A: Data> is Data:
  Blank{}
  Entry{key: Nat, value: A, rest: Table<A>}

def get(-A: Data, table: Table<A>, +key: Nat, default: A) -> A:
  match table:
    case Blank{}:
      default
    case Entry{k, value, rest}:
      Bool.pick(A, Nat.is_eq(k, key), value, get(A, rest, key, default))

# `names` says which folder each path leads to now, if any.
type World is Data:
  World{names: Table<Maybe<&2, Nat>>, folders: Table<Folder>, editors: Table<Editor>}

type Button is Data:
  Edit{work: Nat}       # any change to the open project
  Open{path: Nat}
  Save{}
  SaveAs{path: Nat}
  New{path: Nat}
  Yes{}                 # answers the question on the screen
  No{}

type Step is Data:
  Choose{editor: Nat, button: Button}
  Go{editor: Nat, id: Nat}                       # its save does the next thing; `id` is for a new file
  Break{editor: Nat}                              # the next thing fails: full disk, no permission
  Crash{editor: Nat}
  Rewrite{folder: Nat, file: Maybe<&2, Manifest>}        # an outside program changes or deletes the file
  Repoint{path: Nat, folder: Maybe<&2, Nat>}        # an outside program moves folders

# What a step puts on its editor's screen.
type Screen is Data:
  Same{}                                         # nothing new
  Editing{work: Nat}
  Opened{path: Nat, version: Version}
  Asks{path: Nat, found: Maybe<&2, Version>}     # "Replace this?", or "Nothing is here now. Save?"
  Saving{}
  Saved{path: Nat, version: Version}
  Stopped{}                                      # nothing was saved
  Gone{}                                         # crashed, or never started

# Comparisons.

def same_content(a: Content, b: Content) -> Bool:
  match a b:
    case Project{x} Project{y}:
      Nat.is_eq(x, y)
    case Damaged{x} Damaged{y}:
      Nat.is_eq(x, y)
    case Barred{x} Barred{y}:
      Nat.is_eq(x, y)
    case _ _:
      False{}

def same_file(a: Manifest, b: Manifest) -> Bool:
  match a b:
    case Manifest{i, x} Manifest{j, y}:
      Bool.and(Nat.is_eq(i, j), same_content(x, y))

def same_version(a: Version, b: Version) -> Bool:
  match a b:
    case Version{f, x} Version{g, y}:
      Bool.and(Nat.is_eq(f, g), same_file(x, y))

def same_found(a: Maybe<&2, Version>, b: Maybe<&2, Version>) -> Bool:
  match a b:
    case None{} None{}:
      True{}
    case Some{x} Some{y}:
      same_version(x, y)
    case _ _:
      False{}

def leads_to(place: Maybe<&2, Nat>, folder: Nat) -> Bool:
  match place:
    case None{}:
      False{}
    case Some{f}:
      Nat.is_eq(f, folder)

# Reading the world.

def names(w: World) -> Table<Maybe<&2, Nat>>:
  match w:
    case World{names, _, _}:
      names

def folders(w: World) -> Table<Folder>:
  match w:
    case World{_, folders, _}:
      folders

def editors(w: World) -> Table<Editor>:
  match w:
    case World{_, _, editors}:
      editors

def at(w: World, +path: Nat) -> Maybe<&2, Nat>:
  get(Maybe<&2, Nat>, names(w), path, None{})

def folder(w: World, +f: Nat) -> Folder:
  get(Folder, folders(w), f, Folder{None{}, None{}, Nil{}})

def editor(w: World, +e: Nat) -> Editor:
  get(Editor, editors(w), e, Editor{None{}, Idle{}})

def file_of(folder: Folder) -> Maybe<&2, Manifest>:
  match folder:
    case Folder{file, _, _}:
      file

def lock_of(folder: Folder) -> Maybe<&2, Nat>:
  match folder:
    case Folder{_, lock, _}:
      lock

def kept_of(folder: Folder) -> List<&2, Content>:
  match folder:
    case Folder{_, _, kept}:
      kept

def content_of(file: Manifest) -> Content:
  match file:
    case Manifest{_, content}:
      content

# The version in folder `f`, and the one that `path` leads to now.
def version_in(f: Nat, file: Maybe<&2, Manifest>) -> Maybe<&2, Version>:
  match file:
    case None{}:
      None{}
    case Some{file}:
      Some{Version{f, file}}

def inside(w: World, +f: Nat) -> Maybe<&2, Version>:
  version_in(f, file_of(folder(w, f)))

def look.in(w: World, place: Maybe<&2, Nat>) -> Maybe<&2, Version>:
  match place:
    case None{}:
      None{}
    case Some{+f}:
      inside(w, f)

def look(+w: World, +path: Nat) -> Maybe<&2, Version>:
  look.in(w, at(w, path))

# Whether `path` leads to the folder of this open project.
def same_place(a: Maybe<&2, Nat>, b: Maybe<&2, Nat>) -> Bool:
  match a b:
    case Some{f} Some{g}:
      Nat.is_eq(f, g)
    case _ _:
      False{}

def own(+w: World, held: Held, +path: Nat) -> Bool:
  match held:
    case Held{+home, _, _}:
      same_place(at(w, path), at(w, home))

# A folder number that nothing uses yet, for a new folder.
def above(-A: Data, table: Table<A>) -> Nat:
  match table:
    case Blank{}:
      0n
    case Entry{key, _, rest}:
      Nat.max(1n+key, above(A, rest))

def above_places(table: Table<Maybe<&2, Nat>>) -> Nat:
  match table:
    case Blank{}:
      0n
    case Entry{_, None{}, rest}:
      above_places(rest)
    case Entry{_, Some{f}, rest}:
      Nat.max(1n+f, above_places(rest))

def unused(+w: World) -> Nat:
  Nat.max(above(Folder, folders(w)), above_places(names(w)))

# What one step of an editor does: its own new state, at most one change on disk, its screen.
type Disk is Data:
  Untouched{}
  Named{path: Nat, folder: Nat}
  Changed{folder: Nat, now: Folder}

type Effect is Data:
  Effect{editor: Editor, disk: Disk, screen: Screen}

def nothing(ed: Editor) -> Effect:
  Effect{ed, Untouched{}, Same{}}

def begin(project: Maybe<&2, Held>, phase: Phase) -> Effect:
  Effect{Editor{project, phase}, Untouched{}, Saving{}}

def stop(project: Maybe<&2, Held>, disk: Disk) -> Effect:
  Effect{Editor{project, Idle{}}, disk, Stopped{}}

# Buttons.

# The work of a new, empty project.
def blank() -> Content:
  Project{0n}

def edit(project: Maybe<&2, Held>, +work: Nat) -> Effect:
  match project:
    case None{}:
      nothing(Editor{None{}, Idle{}})
    case Some{Held{path, version, _}}:
      Effect{Editor{Some{Held{path, version, Project{work}}}, Idle{}}, Untouched{}, Editing{work}}

def open(found: Maybe<&2, Version>, +path: Nat, project: Maybe<&2, Held>) -> Effect:
  match found:
    case Some{Version{+f, Manifest{+id, Project{+work}}}}:
      +version = {Version{f, Manifest{id, Project{work}}} : Version}
      Effect{Editor{Some{Held{path, version, Project{work}}}, Idle{}}, Untouched{}, Opened{path, version}}
    case _:
      stop(project, Untouched{})

def save(again: Maybe<&2, Nat>, +held: Held) -> Effect:
  match held:
    case Held{path, version, work}:
      begin(Some{held}, Entering{Job{again, path, Some{version}, work}})

# The question about what a look found. No save replaces a barred file.
def ask(+found: Maybe<&2, Version>, project: Maybe<&2, Held>, +path: Nat) -> Effect:
  match found:
    case Some{Version{_, Manifest{_, Barred{_}}}}:
      stop(project, Untouched{})
    case _:
      Effect{Editor{project, Asking{path, found}}, Untouched{}, Asks{path, found}}

# Save As into the open project's own folder is a Save. Where nothing is, it asks nothing.
def save_as(own: Bool, found: Maybe<&2, Version>, +held: Held, +path: Nat) -> Effect:
  match own found held:
    case True{} _ _:
      save(None{}, held)
    case False{} None{} Held{_, _, work}:
      begin(Some{held}, Placing{Job{Some{path}, path, None{}, work}})
    case False{} Some{version} _:
      ask(Some{version}, Some{held}, path)

def choose(+w: World, button: Button, project: Maybe<&2, Held>) -> Effect:
  match button project:
    case Edit{+work} project:
      edit(project, work)
    case Open{+path} project:
      open(look(w, path), path, project)
    case New{+path} project:
      begin(project, Entering{Job{None{}, path, None{}, blank()}})
    case Save{} Some{+held}:
      save(None{}, held)
    case SaveAs{+path} Some{+held}:
      save_as(own(w, held, path), look(w, path), held, path)
    case _ project:
      nothing(Editor{project, Idle{}})

# A question takes only Yes and No.
def agree(+held: Held, +path: Nat, found: Maybe<&2, Version>) -> Effect:
  match held:
    case Held{_, _, work}:
      begin(Some{held}, Placing{Job{Some{path}, path, found, work}})

def answer(button: Button, project: Maybe<&2, Held>, +path: Nat, found: Maybe<&2, Version>) -> Effect:
  match button project:
    case Yes{} Some{+held}:
      agree(held, path, found)
    case No{} project:
      stop(project, Untouched{})
    case _ project:
      nothing(Editor{project, Asking{path, found}})

# An editor that is saving takes no button.
def press(+w: World, ed: Editor, button: Button) -> Effect:
  match ed:
    case Editor{project, phase}:
      match phase:
        case Idle{}:
          choose(w, button, project)
        case Asking{+path, found}:
          answer(button, project, path, found)
        case phase:
          nothing(Editor{project, phase})

# The save itself.

def unlocked(+folder: Folder) -> Folder:
  Folder{file_of(folder), None{}, kept_of(folder)}

# The place no longer holds what this save may replace, so nothing is written.
def refuse(again: Maybe<&2, Nat>, project: Maybe<&2, Held>, disk: Disk) -> Effect:
  match again:
    case None{}:
      stop(project, disk)
    case Some{path}:
      Effect{Editor{project, Looking{path}}, disk, Saving{}}

# After a change, Save As looks again, and asks about what is there now even if that is nothing.
def look_again.at(own: Bool, found: Maybe<&2, Version>, +held: Held, +path: Nat) -> Effect:
  match own:
    case True{}:
      save(None{}, held)
    case False{}:
      ask(found, Some{held}, path)

def look_again(+w: World, +path: Nat, project: Maybe<&2, Held>) -> Effect:
  match project:
    case None{}:
      stop(None{}, Untouched{})
    case Some{+held}:
      look_again.at(own(w, held, path), look(w, path), held, path)

def place(own: Bool, +job: Job, +held: Held) -> Effect:
  match own job:
    case True{} Job{again, _, _, _}:
      save(again, held)
    case False{} _:
      begin(Some{held}, Entering{job})

def enter(+w: World, place: Maybe<&2, Nat>, +job: Job, project: Maybe<&2, Held>) -> Effect:
  match place job:
    case Some{f} _:
      begin(project, Locking{job, f})
    case None{} Job{_, path, None{}, _}:
      Effect{Editor{project, Entering{job}}, Named{path, unused(w)}, Saving{}}
    case None{} Job{again, _, Some{_}, _}:
      refuse(again, project, Untouched{})

def lock(holder: Maybe<&2, Nat>, +e: Nat, +now: Folder, job: Job, +f: Nat, project: Maybe<&2, Held>) -> Effect:
  match holder:
    case None{}:
      Effect{Editor{project, Checking{job, f}}, Changed{f, Folder{file_of(now), Some{e}, kept_of(now)}},
        Saving{}}
    case Some{_}:
      stop(project, Untouched{})

# The path still leads to the locked folder, and that holds exactly what this save may replace.
def unchanged(+w: World, job: Job, +f: Nat) -> Bool:
  match job:
    case Job{_, +path, expect, _}:
      Bool.and(leads_to(at(w, path), f), same_found(inside(w, f), expect))

def check(ok: Bool, next: Phase, job: Job, +f: Nat, now: Folder, project: Maybe<&2, Held>) -> Effect:
  match ok job:
    case True{} _:
      begin(project, next)
    case False{} Job{again, _, _, _}:
      refuse(again, project, Changed{f, unlocked(now)})

# If this save is to replace a file that this build can't read, it first keeps exactly the
# bytes that its user was asked about.
def copied(expect: Maybe<&2, Version>, kept: List<&2, Content>) -> List<&2, Content>:
  match expect:
    case Some{Version{_, Manifest{_, Damaged{bytes}}}}:
      Damaged{bytes} <> kept
    case _:
      kept

def stage(+job: Job, +now: Folder, +f: Nat, project: Maybe<&2, Held>) -> Effect:
  match job:
    case Job{_, _, expect, _}:
      Effect{Editor{project, Rechecking{job, f}},
        Changed{f, Folder{file_of(now), lock_of(now), copied(expect, kept_of(now))}}, Saving{}}

# Puts the new file in place, unlocks the folder and says so. Where nothing was to be
# replaced, the rename itself refuses to replace a file that is there after all.
def rename(job: Job, there: Maybe<&2, Manifest>, +now: Folder, +f: Nat, +id: Nat,
    project: Maybe<&2, Held>) -> Effect:
  match job there:
    case Job{again, _, None{}, _} Some{_}:
      refuse(again, project, Changed{f, unlocked(now)})
    case Job{_, +path, _, +work} _:
      +file = {Manifest{id, work} : Manifest}
      +version = {Version{f, file} : Version}
      Effect{Editor{Some{Held{path, version, work}}, Idle{}},
        Changed{f, Folder{Some{file}, None{}, kept_of(now)}}, Saved{path, version}}

def place_job(+w: World, project: Maybe<&2, Held>, +job: Job) -> Effect:
  match project job:
    case None{} _:
      stop(None{}, Untouched{})
    case Some{+held} Job{_, +path, _, _}:
      place(own(w, held, path), job, held)

def path_of(job: Job) -> Nat:
  match job:
    case Job{_, path, _, _}:
      path

# The next thing that an editor's save does. `id` is what the disk calls the new file.
def go(+w: World, +e: Nat, +id: Nat, ed: Editor) -> Effect:
  match ed:
    case Editor{project, phase}:
      match phase:
        case Looking{+path}:
          look_again(w, path, project)
        case Placing{+job}:
          place_job(w, project, job)
        case Entering{+job}:
          enter(w, at(w, path_of(job)), job, project)
        case Locking{+job, +f}:
          lock(lock_of(folder(w, f)), e, folder(w, f), job, f, project)
        case Checking{+job, +f}:
          check(unchanged(w, job, f), Staging{job, f}, job, f, folder(w, f), project)
        case Staging{+job, +f}:
          stage(job, folder(w, f), f, project)
        case Rechecking{+job, +f}:
          check(unchanged(w, job, f), Renaming{job, f}, job, f, folder(w, f), project)
        case Renaming{+job, +f}:
          rename(job, file_of(folder(w, f)), folder(w, f), f, id, project)
        case phase:
          nothing(Editor{project, phase})

# When a save ends early, the save or the system unlocks the folder.
def let_go(w: World, phase: Phase) -> Disk:
  match phase:
    case Checking{_, +f}:
      Changed{f, unlocked(folder(w, f))}
    case Staging{_, +f}:
      Changed{f, unlocked(folder(w, f))}
    case Rechecking{_, +f}:
      Changed{f, unlocked(folder(w, f))}
    case Renaming{_, +f}:
      Changed{f, unlocked(folder(w, f))}
    case _:
      Untouched{}

def break(w: World, ed: Editor) -> Effect:
  match ed:
    case Editor{project, phase}:
      match phase:
        case Idle{}:
          nothing(Editor{project, Idle{}})
        case Asking{path, found}:
          nothing(Editor{project, Asking{path, found}})
        case phase:
          stop(project, let_go(w, phase))

def crash(w: World, ed: Editor) -> Effect:
  match ed:
    case Editor{_, phase}:
      Effect{Editor{None{}, Idle{}}, let_go(w, phase), Gone{}}

# The world after a step of editor `e`.
def names_now(disk: Disk, names: Table<Maybe<&2, Nat>>) -> Table<Maybe<&2, Nat>>:
  match disk:
    case Named{path, f}:
      Entry{path, Some{f}, names}
    case _:
      names

def folders_now(disk: Disk, folders: Table<Folder>) -> Table<Folder>:
  match disk:
    case Changed{f, now}:
      Entry{f, now, folders}
    case _:
      folders

def changed(+w: World, e: Nat, effect: Effect) -> World:
  match effect:
    case Effect{ed, +disk, _}:
      World{names_now(disk, names(w)), folders_now(disk, folders(w)), Entry{e, ed, editors(w)}}

def after(+w: World, step: Step) -> World:
  match step:
    case Choose{+e, button}:
      changed(w, e, press(w, editor(w, e), button))
    case Go{+e, +id}:
      changed(w, e, go(w, e, id, editor(w, e)))
    case Break{+e}:
      changed(w, e, break(w, editor(w, e)))
    case Crash{+e}:
      changed(w, e, crash(w, editor(w, e)))
    case Rewrite{+f, file}:
      +now = folder(w, f)
      World{names(w), Entry{f, Folder{file, lock_of(now), kept_of(now)}, folders(w)}, editors(w)}
    case Repoint{path, place}:
      World{Entry{path, place, names(w)}, folders(w), editors(w)}

# What a step puts on its editor's screen.
def screen_of(effect: Effect) -> Screen:
  match effect:
    case Effect{_, _, screen}:
      screen

def shown(+w: World, step: Step) -> Screen:
  match step:
    case Choose{+e, button}:
      screen_of(press(w, editor(w, e), button))
    case Go{+e, +id}:
      screen_of(go(w, e, id, editor(w, e)))
    case Break{+e}:
      screen_of(break(w, editor(w, e)))
    case Crash{+e}:
      screen_of(crash(w, editor(w, e)))
    case Rewrite{_, _}:
      Same{}
    case Repoint{_, _}:
      Same{}

# The world after a history, latest step first. It starts with no folders, files or editors.
def run(history: List<&2, Step>) -> World:
  match history:
    case Nil{}:
      World{Blank{}, Blank{}, Blank{}}
    case Con{step, before}:
      after(run(before), step)
