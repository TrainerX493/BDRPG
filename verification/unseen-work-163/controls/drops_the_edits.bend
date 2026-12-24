import Base
import ./subject.bend as M
import ./statements.bend as L
import ./phases.bend as P
import ./refute.bend as R

# Editor 1 saves. Editor 2, who has changed the version before that, presses Save. It opens the
# changed file instead of stopping, and editor 2's own changes are gone.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 2n, 102n)

def work_or(project: Maybe<&2, M.Held>) -> M.Content:
  match project:
    case None{}:
      M.Barred{0n}
    case Some{M.Held{_, _, work}}:
      work

def mine() -> Maybe<&2, M.Held>:
  Some{M.Held{1n, R.opened(), M.Project{12n}}}

def theirs() -> M.Version:
  M.Version{1n, M.Manifest{101n, M.Project{11n}}}

def shown() -> {L.showed(M.Go{2n, 102n}, history()) == M.Opened{1n, theirs()} : M.Screen}:
  {==}

def before() -> {L.project(history(), 2n) == mine() : Maybe<&2, M.Held>}:
  {==}

def after() -> {L.project(M.Go{2n, 102n} <> history(), 2n) == Some{M.Held{1n, theirs(), M.Project{11n}}} : Maybe<&2, M.Held>}:
  {==}

def dropped(-screen: M.Screen, -old: Maybe<&2, M.Held>, -new: Maybe<&2, M.Held>, shown: {screen == M.Opened{1n, theirs()} : M.Screen},
    before: {old == mine() : Maybe<&2, M.Held>}, after: {new == Some{M.Held{1n, theirs(), M.Project{11n}}} : Maybe<&2, M.Held>},
    kept: P.UnlessSaved(screen, old, new)) -> Empty:
  R.contents_differ(M.Project{11n}, M.Project{12n}, {==},
    Equal.cong(Maybe<&2, M.Held>, Maybe<&2, M.Content>, p => Some{work_or(p)}, Some{M.Held{1n, theirs(), M.Project{11n}}}, mine(),
      %after : {_ == mine() : Maybe<&2, M.Held>};
      %before : {new == _ : Maybe<&2, M.Held>};
      %shown : P.UnlessSaved(_, old, new);
      kept))

def refuted(claim: R.KeepsEdits()) -> Empty:
  dropped(L.showed(M.Go{2n, 102n}, history()), L.project(history(), 2n), L.project(M.Go{2n, 102n} <> history(), 2n),
    shown(), before(), after(), claim(history())(M.Go{2n, 102n})(2n)({==}))
