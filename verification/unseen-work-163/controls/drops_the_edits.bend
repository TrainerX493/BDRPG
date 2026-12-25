import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves. Editor 2, who has changed the version before that, presses Save. It opens the
# changed file instead of stopping, and editor 2's own changes are gone.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(R.start(), 1n, M.Save{}, 6n, 101n), 2n, M.Save{}, 2n, 102n)

def theirs() -> M.Version:
  M.Version{1n, M.Manifest{101n, M.Project{11n}}}

def shown() -> {L.showed(M.Go{2n, 102n}, history()) == M.Opened{1n, theirs()} : M.Screen}:
  {==}

def lost() -> {L.project(M.Go{2n, 102n} <> history(), 2n) == Some{M.Held{1n, theirs(), M.Project{11n}}} : Maybe<&2, M.Held>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.disobeys(claim, history(), 2n, 102n, M.Opened{1n, theirs()}, shown(), no => no)
