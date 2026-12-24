import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./phases.bend as P
import ./refute.bend as R

# Editor 1 saves. Editor 2, who still has the version before that, presses Save. It unlocks the
# folder and tries again, for ever: every third step it is back where it was.

def job() -> M.Job:
  M.Job{None{}, 1n, Some{R.opened()}, M.Project{12n}}

def there() -> Maybe<&2, M.Manifest>:
  Some{M.Manifest{101n, M.Project{11n}}}

# Editor 2 is in this phase, path 1 leads to folder 1, and that is as editor 1 left it.
def On(-history: List<&2, M.Step>, -phase: M.Phase, -lock: Maybe<&2, Nat>) -> Data:
  P.Both({L.screen(history, 2n) == M.Saving{} : M.Screen},
    P.Both({M.editor(M.run(history), 2n) == M.Editor{Some{M.Held{1n, R.opened(), M.Project{12n}}}, phase} : M.Editor},
      P.Both({M.at(M.run(history), 1n) == Some{1n} : Maybe<&2, Nat>},
        {M.folder(M.run(history), 1n) == M.Folder{there(), lock, Nil{}} : M.Folder})))

def Next(-w: M.World, -effect: M.Effect, -phase: M.Phase, -lock: Maybe<&2, Nat>) -> Data:
  P.Both({M.screen_of(effect) == M.Saving{} : M.Screen},
    P.Both({M.editor(M.changed(w, 2n, effect), 2n) == M.Editor{Some{M.Held{1n, R.opened(), M.Project{12n}}}, phase} : M.Editor},
      P.Both({M.at(M.changed(w, 2n, effect), 1n) == Some{1n} : Maybe<&2, Nat>},
        {M.folder(M.changed(w, 2n, effect), 1n) == M.Folder{there(), lock, Nil{}} : M.Folder})))

def shows(-history: List<&2, M.Step>, -shown: M.Screen, says: {shown == M.Saving{} : M.Screen}) ->
    {Bool.pick(M.Screen, L.is_new(shown), shown, L.screen(history, 2n)) == M.Saving{} : M.Screen}:
  %Equal.sym(M.Screen, shown, M.Saving{}, says) : {Bool.pick(M.Screen, L.is_new(_), _, L.screen(history, 2n)) == M.Saving{} : M.Screen}
  {==}

def step(-history: List<&2, M.Step>, -ed: M.Editor, -phase: M.Phase, -lock: Maybe<&2, Nat>,
    +is_ed: {M.editor(M.run(history), 2n) == ed : M.Editor}, next: Next(M.run(history), M.go(M.run(history), 2n, 102n, ed), phase, lock)) ->
    On(M.Go{2n, 102n} <> history, phase, lock):
  (says, rest) = next
  (%Equal.sym(M.Editor, M.editor(M.run(history), 2n), ed, is_ed) :
      {Bool.pick(M.Screen, L.is_new(M.screen_of(M.go(M.run(history), 2n, 102n, _))), M.screen_of(M.go(M.run(history), 2n, 102n, _)),
        L.screen(history, 2n)) == M.Saving{} : M.Screen};
    shows(history, M.screen_of(M.go(M.run(history), 2n, 102n, ed)), says),
    %Equal.sym(M.Editor, M.editor(M.run(history), 2n), ed, is_ed) :
      P.Both({M.editor(M.changed(M.run(history), 2n, M.go(M.run(history), 2n, 102n, _)), 2n) ==
          M.Editor{Some{M.Held{1n, R.opened(), M.Project{12n}}}, phase} : M.Editor},
        P.Both({M.at(M.changed(M.run(history), 2n, M.go(M.run(history), 2n, 102n, _)), 1n) == Some{1n} : Maybe<&2, Nat>},
          {M.folder(M.changed(M.run(history), 2n, M.go(M.run(history), 2n, 102n, _)), 1n) == M.Folder{there(), lock, Nil{}} : M.Folder}));
    rest)

def held() -> Maybe<&2, M.Held>:
  Some{M.Held{1n, R.opened(), M.Project{12n}}}

def enters(-history: List<&2, M.Step>, on: On(history, M.Entering{job()}, None{})) ->
    On(M.Go{2n, 102n} <> history, M.Locking{job(), 1n}, None{}):
  (_, rest) = on
  (is_ed, rest2) = rest
  (+at, now) = rest2
  step(history, M.Editor{held(), M.Entering{job()}}, M.Locking{job(), 1n}, None{}, is_ed,
    %Equal.sym(Maybe<&2, Nat>, M.at(M.run(history), 1n), Some{1n}, at) :
      Next(M.run(history), M.enter(M.run(history), _, job(), held()), M.Locking{job(), 1n}, None{});
    ({==}, ({==}, (at, now))))

def locks(-history: List<&2, M.Step>, on: On(history, M.Locking{job(), 1n}, None{})) ->
    On(M.Go{2n, 102n} <> history, M.Checking{job(), 1n}, Some{2n}):
  (_, rest) = on
  (is_ed, rest2) = rest
  (at, now) = rest2
  step(history, M.Editor{held(), M.Locking{job(), 1n}}, M.Checking{job(), 1n}, Some{2n}, is_ed,
    %Equal.sym(M.Folder, M.folder(M.run(history), 1n), M.Folder{there(), None{}, Nil{}}, now) :
      Next(M.run(history), M.lock(M.lock_of(_), 2n, _, job(), 1n, held()), M.Checking{job(), 1n}, Some{2n});
    ({==}, ({==}, (at, {==}))))

def checks(-history: List<&2, M.Step>, on: On(history, M.Checking{job(), 1n}, Some{2n})) ->
    On(M.Go{2n, 102n} <> history, M.Entering{job()}, None{}):
  (_, rest) = on
  (is_ed, rest2) = rest
  (+at, now) = rest2
  step(history, M.Editor{held(), M.Checking{job(), 1n}}, M.Entering{job()}, None{}, is_ed,
    %Equal.sym(M.Folder, M.folder(M.run(history), 1n), M.Folder{there(), Some{2n}, Nil{}}, now) :
      Next(M.run(history), M.check(Bool.and(M.leads_to(M.at(M.run(history), 1n), 1n), M.same_found(M.version_in(1n, M.file_of(_)), Some{R.opened()})),
        M.Staging{job(), 1n}, job(), 1n, _, held()), M.Entering{job()}, None{});
    %Equal.sym(Maybe<&2, Nat>, M.at(M.run(history), 1n), Some{1n}, at) :
      Next(M.run(history), M.check(Bool.and(M.leads_to(_, 1n), False{}), M.Staging{job(), 1n}, job(), 1n,
        M.Folder{there(), Some{2n}, Nil{}}, held()), M.Entering{job()}, None{});
    ({==}, ({==}, (at, {==}))))

def saving(-history: List<&2, M.Step>, -phase: M.Phase, -lock: Maybe<&2, Nat>, on: On(history, phase, lock)) ->
    F.True_(L.saving(L.screen(history, 2n))):
  (says, _) = on
  %Equal.sym(M.Screen, L.screen(history, 2n), M.Saving{}, says) : F.True_(L.saving(_))
  {==}

def still_saving(+steps: Nat, -history: List<&2, M.Step>, +on: On(history, M.Entering{job()}, None{})) ->
    F.True_(L.saving(L.screen(L.goes_on(steps, 2n, 102n, history), 2n))):
  match steps:
    case 0n:
      saving(history, M.Entering{job()}, None{}, on)
    case 1n:
      saving(M.Go{2n, 102n} <> history, M.Locking{job(), 1n}, None{}, enters(history, on))
    case 2n:
      saving(L.goes_on(2n, 2n, 102n, history), M.Checking{job(), 1n}, Some{2n},
        locks(M.Go{2n, 102n} <> history, enters(history, on)))
    case 3n+more:
      %R.three_later(more, 2n, 102n, history) : F.True_(L.saving(L.screen(_, 2n)))
      still_saving(more, L.goes_on(3n, 2n, 102n, history),
        checks(L.goes_on(2n, 2n, 102n, history), locks(M.Go{2n, 102n} <> history, enters(history, on))))

def pressed() -> List<&2, M.Step>:
  M.Choose{2n, M.Save{}} <> R.saves(R.start(), 1n, M.Save{}, 6n, 101n)

def on() -> On(pressed(), M.Entering{job()}, None{}):
  ({==}, ({==}, ({==}, {==})))

def never(ends: Exists(Nat, steps => {L.saving(L.screen(L.goes_on(steps, 2n, 102n, pressed()), 2n)) == False{} : Bool})) -> Empty:
  (+steps, done) = ends
  F.clash(L.saving(L.screen(L.goes_on(steps, 2n, 102n, pressed()), 2n)), done, still_saving(steps, pressed(), on()))

def refuted(claim: R.Ends()) -> Empty:
  never(claim(pressed())(2n)(102n))
