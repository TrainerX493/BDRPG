import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./steps.bend as S
import ./locks.bend as H
import ./history.bend as Y
import ./free.bend as N

# LAW 2: one editor's save, alone, from its button to Saved.

# Where the save is: this editor, the folder its path leads to, and what that holds.
def On(-w: M.World, -e: Nat, -ed: M.Editor, -path: Nat, -f: Nat, -now: M.Folder) -> Data:
  P.Both({M.editor(w, e) == ed : M.Editor}, P.Both({M.at(w, path) == Some{f} : Maybe<&2, Nat>},
    {M.folder(w, f) == now : M.Folder}))

def is_ed(-w: M.World, -e: Nat, -ed: M.Editor, -path: Nat, -f: Nat, -now: M.Folder, on: On(w, e, ed, path, f, now)) ->
    {M.editor(w, e) == ed : M.Editor}:
  (a, _) = on
  a

def is_at(-w: M.World, -e: Nat, -ed: M.Editor, -path: Nat, -f: Nat, -now: M.Folder, on: On(w, e, ed, path, f, now)) ->
    {M.at(w, path) == Some{f} : Maybe<&2, Nat>}:
  (_, rest) = on
  (b, _) = rest
  b

def is_now(-w: M.World, -e: Nat, -ed: M.Editor, -path: Nat, -f: Nat, -now: M.Folder, on: On(w, e, ed, path, f, now)) ->
    {M.folder(w, f) == now : M.Folder}:
  (_, rest) = on
  (_, c) = rest
  c

# An editor is as its latest step left it.
def me(-w: M.World, +e: Nat, -ed: M.Editor, -disk: M.Disk, -screen: M.Screen) ->
    {M.editor(M.changed(w, e, M.Effect{ed, disk, screen}), e) == ed : M.Editor}:
  %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) :
    {Bool.pick(M.Editor, _, ed, M.editor(w, e)) == ed : M.Editor}
  {==}

# The next world, once we know what the step does.
def after(-w: M.World, -e: Nat, -id: Nat, -ed: M.Editor, -effect: M.Effect,
    is_ed: {M.editor(w, e) == ed : M.Editor}, does: {M.go(w, e, id, ed) == effect : M.Effect}) ->
    {M.go(w, e, id, M.editor(w, e)) == effect : M.Effect}:
  %Equal.sym(M.Editor, M.editor(w, e), ed, is_ed) : {M.go(w, e, id, _) == effect : M.Effect}
  does

def stays(-w: M.World, +e: Nat, -id: Nat, -ed: M.Editor, -next: M.Editor, -path: Nat, -f: Nat, -now: M.Folder,
    +on: On(w, e, ed, path, f, now),
    does: {M.go(w, e, id, ed) == M.Effect{next, M.Untouched{}, M.Saving{}} : M.Effect}) ->
    On(M.after(w, M.Go{e, id}), e, next, path, f, now):
  %Equal.sym(M.Effect, M.go(w, e, id, M.editor(w, e)), M.Effect{next, M.Untouched{}, M.Saving{}},
      after(w, e, id, ed, M.Effect{next, M.Untouched{}, M.Saving{}}, is_ed(w, e, ed, path, f, now, on), does)) :
    On(M.changed(w, e, _), e, next, path, f, now)
  (me(w, e, next, M.Untouched{}, M.Saving{}), (is_at(w, e, ed, path, f, now, on), is_now(w, e, ed, path, f, now, on)))

def writes(-w: M.World, +e: Nat, -id: Nat, -ed: M.Editor, -next: M.Editor, -path: Nat, +f: Nat, -now: M.Folder,
    -then: M.Folder, -screen: M.Screen, +on: On(w, e, ed, path, f, now),
    does: {M.go(w, e, id, ed) == M.Effect{next, M.Changed{f, then}, screen} : M.Effect}) ->
    On(M.after(w, M.Go{e, id}), e, next, path, f, then):
  %Equal.sym(M.Effect, M.go(w, e, id, M.editor(w, e)), M.Effect{next, M.Changed{f, then}, screen},
      after(w, e, id, ed, M.Effect{next, M.Changed{f, then}, screen}, is_ed(w, e, ed, path, f, now, on), does)) :
    On(M.changed(w, e, _), e, next, path, f, then)
  (me(w, e, next, M.Changed{f, then}, screen), (is_at(w, e, ed, path, f, now, on), S.here(w, e, next, screen, f, then)))

# What each step does, in order. `m` is the file that is there now, if any.

def job(again: Maybe<&2, Nat>, path: Nat, f: Nat, m: Maybe<&2, M.Manifest>, work: M.Content) -> M.Job:
  M.Job{again, path, M.version_in(f, m), work}

def Does(-w: M.World, -e: Nat, -id: Nat, -ed: M.Editor, -next: M.Editor, -disk: M.Disk, -screen: M.Screen) -> Data:
  {M.go(w, e, id, ed) == M.Effect{next, disk, screen} : M.Effect}

def enters(-w: M.World, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -f: Nat,
    -m: Maybe<&2, M.Manifest>, -work: M.Content, at: {M.at(w, path) == Some{f} : Maybe<&2, Nat>}) ->
    Does(w, e, id, M.Editor{open, M.Entering{job(again, path, f, m, work)}},
      M.Editor{open, M.Locking{job(again, path, f, m, work), f}}, M.Untouched{}, M.Saving{}):
  %Equal.sym(Maybe<&2, Nat>, M.at(w, path), Some{f}, at) :
    {M.enter(w, _, job(again, path, f, m, work), open) ==
      M.Effect{M.Editor{open, M.Locking{job(again, path, f, m, work), f}}, M.Untouched{}, M.Saving{}} : M.Effect}
  {==}

def locks(-w: M.World, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -f: Nat,
    -m: Maybe<&2, M.Manifest>, -work: M.Content, -kept: List<&2, M.Content>,
    now: {M.folder(w, f) == M.Folder{m, None{}, kept} : M.Folder}) ->
    Does(w, e, id, M.Editor{open, M.Locking{job(again, path, f, m, work), f}},
      M.Editor{open, M.Checking{job(again, path, f, m, work), f}}, M.Changed{f, M.Folder{m, Some{e}, kept}},
      M.Saving{}):
  %Equal.sym(M.Folder, M.folder(w, f), M.Folder{m, None{}, kept}, now) :
    {M.lock(M.lock_of(_), e, _, job(again, path, f, m, work), f, open) ==
      M.Effect{M.Editor{open, M.Checking{job(again, path, f, m, work), f}}, M.Changed{f, M.Folder{m, Some{e}, kept}},
        M.Saving{}} : M.Effect}
  {==}

def unchanged(-w: M.World, -again: Maybe<&2, Nat>, -path: Nat, +f: Nat, +m: Maybe<&2, M.Manifest>, -work: M.Content,
    -by: Maybe<&2, Nat>, -kept: List<&2, M.Content>, at: {M.at(w, path) == Some{f} : Maybe<&2, Nat>},
    now: {M.folder(w, f) == M.Folder{m, by, kept} : M.Folder}) ->
    F.True_(M.unchanged(w, job(again, path, f, m, work), f)):
  %Equal.sym(Maybe<&2, Nat>, M.at(w, path), Some{f}, at) :
    F.True_(Bool.and(M.leads_to(_, f), M.same_found(M.inside(w, f), M.version_in(f, m))))
  %Equal.sym(M.Folder, M.folder(w, f), M.Folder{m, by, kept}, now) :
    F.True_(Bool.and(Nat.is_eq(f, f), M.same_found(M.version_in(f, M.file_of(_)), M.version_in(f, m))))
  F.both(Nat.is_eq(f, f), M.same_found(M.version_in(f, m), M.version_in(f, m)), F.eq_refl(f),
    F.found_refl(M.version_in(f, m)))

def checks(-w: M.World, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -f: Nat,
    -m: Maybe<&2, M.Manifest>, -work: M.Content, -next: M.Phase,
    ok: F.True_(M.unchanged(w, job(again, path, f, m, work), f))) ->
    {M.check(M.unchanged(w, job(again, path, f, m, work), f), next, job(again, path, f, m, work), f, M.folder(w, f), open)
      == M.Effect{M.Editor{open, next}, M.Untouched{}, M.Saving{}} : M.Effect}:
  %Equal.sym(Bool, M.unchanged(w, job(again, path, f, m, work), f), True{}, ok) :
    {M.check(_, next, job(again, path, f, m, work), f, M.folder(w, f), open)
      == M.Effect{M.Editor{open, next}, M.Untouched{}, M.Saving{}} : M.Effect}
  {==}

def stages(-w: M.World, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -f: Nat,
    -m: Maybe<&2, M.Manifest>, -work: M.Content, -kept: List<&2, M.Content>,
    now: {M.folder(w, f) == M.Folder{m, Some{e}, kept} : M.Folder}) ->
    Does(w, e, id, M.Editor{open, M.Staging{job(again, path, f, m, work), f}},
      M.Editor{open, M.Rechecking{job(again, path, f, m, work), f}},
      M.Changed{f, M.Folder{m, Some{e}, M.copied(M.version_in(f, m), kept)}}, M.Saving{}):
  %Equal.sym(M.Folder, M.folder(w, f), M.Folder{m, Some{e}, kept}, now) :
    {M.stage(job(again, path, f, m, work), _, f, open) ==
      M.Effect{M.Editor{open, M.Rechecking{job(again, path, f, m, work), f}},
        M.Changed{f, M.Folder{m, Some{e}, M.copied(M.version_in(f, m), kept)}}, M.Saving{}} : M.Effect}
  {==}

# The version that this save writes.
def made(f: Nat, id: Nat, work: M.Content) -> M.Version:
  M.Version{f, M.Manifest{id, work}}

def rename_at(m: Maybe<&2, M.Manifest>, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat,
    -f: Nat, -work: M.Content, -kept: List<&2, M.Content>) ->
    {M.rename(job(again, path, f, m, work), m, M.Folder{m, Some{e}, kept}, f, id, open) ==
      M.Effect{M.Editor{Some{M.Held{path, made(f, id, work), work}}, M.Idle{}},
        M.Changed{f, M.Folder{Some{M.Manifest{id, work}}, None{}, kept}}, M.Saved{path, made(f, id, work)}} : M.Effect}:
  match m:
    case None{}:
      {==}
    case Some{_}:
      {==}

def renames(-w: M.World, -e: Nat, -id: Nat, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>, -path: Nat, -f: Nat,
    m: Maybe<&2, M.Manifest>, -work: M.Content, -kept: List<&2, M.Content>,
    now: {M.folder(w, f) == M.Folder{m, Some{e}, kept} : M.Folder}) ->
    Does(w, e, id, M.Editor{open, M.Renaming{job(again, path, f, m, work), f}},
      M.Editor{Some{M.Held{path, made(f, id, work), work}}, M.Idle{}},
      M.Changed{f, M.Folder{Some{M.Manifest{id, work}}, None{}, kept}}, M.Saved{path, made(f, id, work)}):
  %Equal.sym(M.Folder, M.folder(w, f), M.Folder{m, Some{e}, kept}, now) :
    {M.rename(job(again, path, f, m, work), M.file_of(_), _, f, id, open) ==
      M.Effect{M.Editor{Some{M.Held{path, made(f, id, work), work}}, M.Idle{}},
        M.Changed{f, M.Folder{Some{M.Manifest{id, work}}, None{}, kept}}, M.Saved{path, made(f, id, work)}} : M.Effect}
  rename_at(m, e, id, open, again, path, f, work, kept)

# The six steps from an open folder to Saved.

def Then(-history: List<&2, M.Step>, -e: Nat, -ed: M.Editor, -path: Nat, -f: Nat, -now: M.Folder) -> Data:
  On(M.run(history), e, ed, path, f, now)

def said(-w: M.World, -e: Nat, -id: Nat, -ed: M.Editor, -next: M.Editor, -disk: M.Disk, -screen: M.Screen,
    is_ed: {M.editor(w, e) == ed : M.Editor}, does: Does(w, e, id, ed, next, disk, screen)) ->
    {M.shown(w, M.Go{e, id}) == screen : M.Screen}:
  Equal.cong(M.Effect, M.Screen, x => M.screen_of(x), M.go(w, e, id, M.editor(w, e)), M.Effect{next, disk, screen},
    after(w, e, id, ed, M.Effect{next, disk, screen}, is_ed, does))

def on_screen(+e: Nat, -id: Nat, -history: List<&2, M.Step>, -path: Nat, -version: M.Version,
    says: {M.shown(M.run(history), M.Go{e, id}) == M.Saved{path, version} : M.Screen}) ->
    {L.screen(M.Go{e, id} <> history, e) == M.Saved{path, version} : M.Screen}:
  %Equal.sym(Bool, Nat.is_eq(e, e), True{}, F.eq_refl(e)) :
    {Bool.pick(M.Screen, Bool.and(_, L.is_new(L.showed(M.Go{e, id}, history))), L.showed(M.Go{e, id}, history),
      L.screen(history, e)) == M.Saved{path, version} : M.Screen}
  %Equal.sym(M.Screen, M.shown(M.run(history), M.Go{e, id}), M.Saved{path, version}, says) :
    {Bool.pick(M.Screen, L.is_new(_), _, L.screen(history, e)) == M.Saved{path, version} : M.Screen}
  {==}

def looks(-w: M.World, -path: Nat, -f: Nat, -m: Maybe<&2, M.Manifest>, -kept: List<&2, M.Content>,
    at: {M.at(w, path) == Some{f} : Maybe<&2, Nat>}, now: {M.folder(w, f) == M.Folder{m, None{}, kept} : M.Folder}) ->
    {M.look(w, path) == M.version_in(f, m) : Maybe<&2, M.Version>}:
  %Equal.sym(Maybe<&2, Nat>, M.at(w, path), Some{f}, at) :
    {M.look.in(w, _) == M.version_in(f, m) : Maybe<&2, M.Version>}
  %Equal.sym(M.Folder, M.folder(w, f), M.Folder{m, None{}, kept}, now) :
    {M.version_in(f, M.file_of(_)) == M.version_in(f, m) : Maybe<&2, M.Version>}
  {==}

def last_step(+e: Nat, +id: Nat, -history: List<&2, M.Step>, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>,
    -path: Nat, +f: Nat, +m: Maybe<&2, M.Manifest>, +work: M.Content, -kept: List<&2, M.Content>,
    +on: Then(history, e, M.Editor{open, M.Renaming{job(again, path, f, m, work), f}}, path, f, M.Folder{m, Some{e}, kept})) ->
    L.Went(M.Go{e, id} <> history, e, path, Some{work}):
  -w = {M.run(history) : M.World}
  -ed = {M.Editor{open, M.Renaming{job(again, path, f, m, work), f}} : M.Editor}
  -now = {M.Folder{m, Some{e}, kept} : M.Folder}
  -next = {M.Editor{Some{M.Held{path, made(f, id, work), work}}, M.Idle{}} : M.Editor}
  -then = {M.Folder{Some{M.Manifest{id, work}}, None{}, kept} : M.Folder}
  +does = {renames(w, e, id, open, again, path, f, m, work, kept, is_now(w, e, ed, path, f, now, on)) :
    Does(w, e, id, ed, next, M.Changed{f, then}, M.Saved{path, made(f, id, work)})}
  +on2 = {writes(w, e, id, ed, next, path, f, now, then, M.Saved{path, made(f, id, work)}, on, does) :
    Then(M.Go{e, id} <> history, e, next, path, f, then)}
  (made(f, id, work), (on_screen(e, id, history, path, made(f, id, work),
      said(w, e, id, ed, next, M.Changed{f, then}, M.Saved{path, made(f, id, work)}, is_ed(w, e, ed, path, f, now, on), does)),
    (looks(M.run(M.Go{e, id} <> history), path, f, Some{M.Manifest{id, work}}, kept,
        is_at(M.run(M.Go{e, id} <> history), e, next, path, f, then, on2),
        is_now(M.run(M.Go{e, id} <> history), e, next, path, f, then, on2)), {==})))

def six(+e: Nat, +id: Nat, -history: List<&2, M.Step>, -open: Maybe<&2, M.Held>, -again: Maybe<&2, Nat>,
    -path: Nat, +f: Nat, +m: Maybe<&2, M.Manifest>, +work: M.Content, -kept: List<&2, M.Content>,
    +on: Then(history, e, M.Editor{open, M.Entering{job(again, path, f, m, work)}}, path, f, M.Folder{m, None{}, kept})) ->
    L.Went(L.goes_on(6n, e, id, history), e, path, Some{work}):
  -j = {job(again, path, f, m, work) : M.Job}
  -h1 = {L.goes_on(1n, e, id, history) : List<&2, M.Step>}
  -h2 = {L.goes_on(2n, e, id, history) : List<&2, M.Step>}
  -h3 = {L.goes_on(3n, e, id, history) : List<&2, M.Step>}
  -h4 = {L.goes_on(4n, e, id, history) : List<&2, M.Step>}
  -h5 = {L.goes_on(5n, e, id, history) : List<&2, M.Step>}
  -now = {M.Folder{m, None{}, kept} : M.Folder}
  -mine = {M.Folder{m, Some{e}, kept} : M.Folder}
  -kept2 = {M.copied(M.version_in(f, m), kept) : List<&2, M.Content>}
  -mine2 = {M.Folder{m, Some{e}, kept2} : M.Folder}
  -entering = {M.Editor{open, M.Entering{j}} : M.Editor}
  -locking = {M.Editor{open, M.Locking{j, f}} : M.Editor}
  -checking = {M.Editor{open, M.Checking{j, f}} : M.Editor}
  -staging = {M.Editor{open, M.Staging{j, f}} : M.Editor}
  -rechecking = {M.Editor{open, M.Rechecking{j, f}} : M.Editor}
  -renaming = {M.Editor{open, M.Renaming{j, f}} : M.Editor}
  +on1 = {stays(M.run(history), e, id, entering, locking, path, f, now, on,
      enters(M.run(history), e, id, open, again, path, f, m, work, is_at(M.run(history), e, entering, path, f, now, on))) :
    Then(h1, e, locking, path, f, now)}
  +on2 = {writes(M.run(h1), e, id, locking, checking, path, f, now, mine, M.Saving{}, on1,
      locks(M.run(h1), e, id, open, again, path, f, m, work, kept, is_now(M.run(h1), e, locking, path, f, now, on1))) :
    Then(h2, e, checking, path, f, mine)}
  +on3 = {stays(M.run(h2), e, id, checking, staging, path, f, mine, on2,
      checks(M.run(h2), open, again, path, f, m, work, M.Staging{j, f},
        unchanged(M.run(h2), again, path, f, m, work, Some{e}, kept, is_at(M.run(h2), e, checking, path, f, mine, on2),
          is_now(M.run(h2), e, checking, path, f, mine, on2)))) :
    Then(h3, e, staging, path, f, mine)}
  +on4 = {writes(M.run(h3), e, id, staging, rechecking, path, f, mine, mine2, M.Saving{}, on3,
      stages(M.run(h3), e, id, open, again, path, f, m, work, kept, is_now(M.run(h3), e, staging, path, f, mine, on3))) :
    Then(h4, e, rechecking, path, f, mine2)}
  +on5 = {stays(M.run(h4), e, id, rechecking, renaming, path, f, mine2, on4,
      checks(M.run(h4), open, again, path, f, m, work, M.Renaming{j, f},
        unchanged(M.run(h4), again, path, f, m, work, Some{e}, kept2, is_at(M.run(h4), e, rechecking, path, f, mine2, on4),
          is_now(M.run(h4), e, rechecking, path, f, mine2, on4)))) :
    Then(h5, e, renaming, path, f, mine2)}
  last_step(e, id, h5, open, again, path, f, m, work, kept2, on5)
