import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F

# What a step of an editor leaves alone: a path that leads to a folder, and the copies in it.

# Only `enter` names a folder: a new one, where the path led nowhere. Only `stage` adds a copy.
def Leaves(disk: M.Disk, w: M.World) -> Type:
  match disk:
    case M.Untouched{}:
      Unit
    case M.Named{+path, +new}:
      Pair({M.at(w, path) == None{} : Maybe<&2, Nat>}, {new == M.unused(w) : Nat})
    case M.Changed{+f, now}:
      L.Keeps(M.kept_of(M.folder(w, f)), M.kept_of(now))

def disk_of(effect: M.Effect) -> M.Disk:
  match effect:
    case M.Effect{_, disk, _}:
      disk

def Leaves_all(effect: M.Effect, w: M.World) -> Type:
  Leaves(disk_of(effect), w)

def same_copies(-copies: List<&2, M.Content>) -> L.Keeps(copies, copies):
  (Nil{}, {==})

def save_leaves(again: Maybe<&2, Nat>, held: M.Held, -w: M.World) -> Leaves_all(M.save(again, held), w):
  match held:
    case M.Held{_, _, _}:
      Unit{}

def ask_leaves(found: Maybe<&2, M.Version>, -open: Maybe<&2, M.Held>, -path: Nat, -w: M.World) ->
    Leaves_all(M.ask(found, open, path), w):
  match found:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def open_leaves(found: Maybe<&2, M.Version>, -path: Nat, -open: Maybe<&2, M.Held>, -w: M.World) ->
    Leaves_all(M.open(found, path, open), w):
  match found:
    case None{}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Project{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Damaged{_}}}}:
      Unit{}
    case Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}:
      Unit{}

def save_as_leaves(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -to: Nat, -w: M.World) ->
    Leaves_all(M.save_as(own, found, held, to), w):
  match own found held:
    case True{} _ held:
      save_leaves(None{}, held, w)
    case False{} None{} M.Held{_, _, _}:
      Unit{}
    case False{} Some{version} held:
      ask_leaves(Some{version}, Some{held}, to, w)

def choose_leaves(+w: M.World, button: M.Button, open: Maybe<&2, M.Held>) -> Leaves_all(M.choose(w, button, open), w):
  match button open:
    case M.Edit{_} None{}:
      Unit{}
    case M.Edit{_} Some{M.Held{_, _, _}}:
      Unit{}
    case M.Open{+path} +open:
      open_leaves(M.look(w, path), path, open, w)
    case M.New{_} _:
      Unit{}
    case M.Save{} None{}:
      Unit{}
    case M.Save{} Some{held}:
      save_leaves(None{}, held, w)
    case M.SaveAs{_} None{}:
      Unit{}
    case M.SaveAs{+to} Some{+held}:
      save_as_leaves(M.own(w, held, to), M.look(w, to), held, to, w)
    case M.Yes{} _:
      Unit{}
    case M.No{} _:
      Unit{}

def answer_leaves(button: M.Button, open: Maybe<&2, M.Held>, -to: Nat, -found: Maybe<&2, M.Version>, -w: M.World) ->
    Leaves_all(M.answer(button, open, to, found), w):
  match button open:
    case M.Yes{} None{}:
      Unit{}
    case M.Yes{} Some{M.Held{_, _, _}}:
      Unit{}
    case M.No{} _:
      Unit{}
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

def press_leaves(+w: M.World, +button: M.Button, ed: M.Editor) -> Leaves_all(M.press(w, ed, button), w):
  match ed:
    case M.Editor{+open, M.Idle{}}:
      choose_leaves(w, button, open)
    case M.Editor{+open, M.Asking{+to, +found}}:
      answer_leaves(button, open, to, found, w)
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

# Giving up, with the folder unlocked or without having locked it.
def refuse_leaves(again: Maybe<&2, Nat>, -open: Maybe<&2, M.Held>, disk: M.Disk, -w: M.World, ok: Leaves(disk, w)) ->
    Leaves_all(M.refuse(again, open, disk), w):
  match again:
    case None{}:
      ok
    case Some{_}:
      ok

def look_again_leaves(own: Bool, found: Maybe<&2, M.Version>, held: M.Held, -path: Nat, -w: M.World) ->
    Leaves_all(M.look_again.at(own, found, held, path), w):
  match own:
    case True{}:
      save_leaves(None{}, held, w)
    case False{}:
      ask_leaves(found, Some{held}, path, w)

def place_leaves(own: Bool, job: M.Job, held: M.Held, -w: M.World) -> Leaves_all(M.place(own, job, held), w):
  match own job:
    case True{} M.Job{again, _, _, _}:
      save_leaves(again, held, w)
    case False{} M.Job{_, _, _, _}:
      Unit{}

def enter_leaves(-w: M.World, place: Maybe<&2, Nat>, job: M.Job, -open: Maybe<&2, M.Held>,
    at: {M.at(w, M.path_of(job)) == place : Maybe<&2, Nat>}) -> Leaves_all(M.enter(w, place, job, open), w):
  match place job:
    case Some{_} M.Job{_, _, _, _}:
      Unit{}
    case None{} M.Job{_, _, None{}, _}:
      (at, {==})
    case None{} M.Job{again, _, Some{_}, _}:
      refuse_leaves(again, open, M.Untouched{}, w, Unit{})

def lock_leaves(holder: Maybe<&2, Nat>, -e: Nat, -job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>, -w: M.World) ->
    Leaves_all(M.lock(holder, e, M.folder(w, f), job, f, open), w):
  match holder:
    case None{}:
      same_copies(M.kept_of(M.folder(w, f)))
    case Some{_}:
      Unit{}

def check_leaves(ok: Bool, -next: M.Phase, job: M.Job, +f: Nat, -open: Maybe<&2, M.Held>, +w: M.World) ->
    Leaves_all(M.check(ok, next, job, f, M.folder(w, f), open), w):
  match ok job:
    case True{} M.Job{_, _, _, _}:
      Unit{}
    case False{} M.Job{again, _, _, _}:
      refuse_leaves(again, open, M.Changed{f, M.unlocked(M.folder(w, f))}, w, same_copies(M.kept_of(M.folder(w, f))))

def stage_leaves(job: M.Job, -f: Nat, -open: Maybe<&2, M.Held>, -w: M.World) ->
    Leaves_all(M.stage(job, M.folder(w, f), f, open), w):
  match job:
    case M.Job{_, _, None{}, _}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Job{_, _, Some{M.Version{_, M.Manifest{_, M.Project{_}}}}, _}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Job{_, _, Some{M.Version{_, M.Manifest{_, M.Barred{_}}}}, _}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Job{_, _, Some{M.Version{_, M.Manifest{_, M.Damaged{+bytes}}}}, _}:
      ([M.Damaged{bytes}], {==})

def rename_leaves(job: M.Job, there: Maybe<&2, M.Manifest>, +f: Nat, -id: Nat, -open: Maybe<&2, M.Held>, +w: M.World) ->
    Leaves_all(M.rename(job, there, M.folder(w, f), f, id, open), w):
  match job there:
    case M.Job{again, _, None{}, _} Some{_}:
      refuse_leaves(again, open, M.Changed{f, M.unlocked(M.folder(w, f))}, w, same_copies(M.kept_of(M.folder(w, f))))
    case M.Job{_, _, None{}, _} None{}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Job{_, _, Some{_}, _} _:
      same_copies(M.kept_of(M.folder(w, f)))

def go_leaves(+w: M.World, -e: Nat, -id: Nat, open: Maybe<&2, M.Held>, phase: M.Phase) ->
    Leaves_all(M.go(w, e, id, M.Editor{open, phase}), w):
  match open phase:
    case _ M.Idle{}:
      Unit{}
    case _ M.Asking{_, _}:
      Unit{}
    case None{} M.Looking{_}:
      Unit{}
    case Some{+held} M.Looking{+path}:
      look_again_leaves(M.own(w, held, path), M.look(w, path), held, path, w)
    case None{} M.Placing{_}:
      Unit{}
    case Some{+held} M.Placing{M.Job{+again, +path, +version, +work}}:
      place_leaves(M.own(w, held, path), M.Job{again, path, version, work}, held, w)
    case +open M.Entering{+job}:
      enter_leaves(w, M.at(w, M.path_of(job)), job, open, {==})
    case +open M.Locking{+job, +f}:
      lock_leaves(M.lock_of(M.folder(w, f)), e, job, f, open, w)
    case +open M.Checking{+job, +f}:
      check_leaves(M.unchanged(w, job, f), M.Staging{job, f}, job, f, open, w)
    case +open M.Staging{+job, +f}:
      stage_leaves(job, f, open, w)
    case +open M.Rechecking{+job, +f}:
      check_leaves(M.unchanged(w, job, f), M.Renaming{job, f}, job, f, open, w)
    case +open M.Renaming{+job, +f}:
      rename_leaves(job, M.file_of(M.folder(w, f)), f, id, open, w)

def go_ed_leaves(+w: M.World, -e: Nat, -id: Nat, ed: M.Editor) -> Leaves_all(M.go(w, e, id, ed), w):
  match ed:
    case M.Editor{+open, +phase}:
      go_leaves(w, e, id, open, phase)

# A step that fails, and a crash, only unlock.
def let_go_leaves(-w: M.World, phase: M.Phase) -> Leaves(M.let_go(w, phase), w):
  match phase:
    case M.Idle{}:
      Unit{}
    case M.Asking{_, _}:
      Unit{}
    case M.Looking{_}:
      Unit{}
    case M.Placing{_}:
      Unit{}
    case M.Entering{_}:
      Unit{}
    case M.Locking{_, _}:
      Unit{}
    case M.Checking{_, f}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Staging{_, f}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Rechecking{_, f}:
      same_copies(M.kept_of(M.folder(w, f)))
    case M.Renaming{_, f}:
      same_copies(M.kept_of(M.folder(w, f)))

def break_leaves(-w: M.World, ed: M.Editor) -> Leaves_all(M.break(w, ed), w):
  match ed:
    case M.Editor{_, M.Idle{}}:
      Unit{}
    case M.Editor{_, M.Asking{_, _}}:
      Unit{}
    case M.Editor{_, M.Looking{+a}}:
      let_go_leaves(w, M.Looking{a})
    case M.Editor{_, M.Placing{+a}}:
      let_go_leaves(w, M.Placing{a})
    case M.Editor{_, M.Entering{+a}}:
      let_go_leaves(w, M.Entering{a})
    case M.Editor{_, M.Locking{+a, +b}}:
      let_go_leaves(w, M.Locking{a, b})
    case M.Editor{_, M.Checking{+a, +b}}:
      let_go_leaves(w, M.Checking{a, b})
    case M.Editor{_, M.Staging{+a, +b}}:
      let_go_leaves(w, M.Staging{a, b})
    case M.Editor{_, M.Rechecking{+a, +b}}:
      let_go_leaves(w, M.Rechecking{a, b})
    case M.Editor{_, M.Renaming{+a, +b}}:
      let_go_leaves(w, M.Renaming{a, b})

def crash_leaves(-w: M.World, ed: M.Editor) -> Leaves_all(M.crash(w, ed), w):
  match ed:
    case M.Editor{_, phase}:
      let_go_leaves(w, phase)

# So for every path and every folder, not only the one that the step touches.
def stays(m: Maybe<&2, Nat>, -w: M.World) -> L.Stays(m, m, w):
  match m:
    case None{}:
      Unit{}
    case Some{_}:
      {==}

def named(same: Bool, +w: M.World, +p: Nat, +path: Nat, -f: Nat, is_same: {Nat.is_eq(p, path) == same : Bool},
    free: {M.at(w, p) == None{} : Maybe<&2, Nat>}, new: {f == M.unused(w) : Nat}) ->
    L.Stays(M.at(w, path), Bool.pick(Maybe<&2, Nat>, same, Some{f}, M.at(w, path)), w):
  match same:
    case True{}:
      %F.eq_true(p, path, is_same) : L.Stays(M.at(w, _), Some{f}, w)
      %Equal.sym(Maybe<&2, Nat>, M.at(w, p), None{}, free) : L.Stays(_, Some{f}, w)
      new
    case False{}:
      stays(M.at(w, path), w)

def changed(same: Bool, -w: M.World, +g: Nat, +f: Nat, -now: M.Folder, is_same: {Nat.is_eq(g, f) == same : Bool},
    keeps: L.Keeps(M.kept_of(M.folder(w, g)), M.kept_of(now))) ->
    L.Keeps(M.kept_of(M.folder(w, f)), M.kept_of(Bool.pick(M.Folder, same, now, M.folder(w, f)))):
  match same:
    case True{}:
      %F.eq_true(g, f, is_same) : L.Keeps(M.kept_of(M.folder(w, _)), M.kept_of(now))
      keeps
    case False{}:
      same_copies(M.kept_of(M.folder(w, f)))

def Left(-w: M.World, -then: M.World, -f: Nat, -path: Nat) -> Type:
  Pair(L.Stays(M.at(w, path), M.at(then, path), w), L.Keeps(M.kept_of(M.folder(w, f)), M.kept_of(M.folder(then, f))))

def left(effect: M.Effect, +w: M.World, -e: Nat, +f: Nat, +path: Nat, ok: Leaves_all(effect, w)) ->
    Left(w, M.changed(w, e, effect), f, path):
  match effect:
    case M.Effect{_, M.Untouched{}, _}:
      (stays(M.at(w, path), w), same_copies(M.kept_of(M.folder(w, f))))
    case M.Effect{_, M.Named{+p, +new}, _}:
      (free, is_new) = ok
      (named(Nat.is_eq(p, path), w, p, path, new, {==}, free, is_new), same_copies(M.kept_of(M.folder(w, f))))
    case M.Effect{_, M.Changed{+g, +now}, _}:
      (stays(M.at(w, path), w), changed(Nat.is_eq(g, f), w, g, f, now, {==}, ok))
