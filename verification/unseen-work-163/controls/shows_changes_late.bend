import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1's change shows only a step after its user made it, and until then a Save doesn't know it.

def shown() -> {L.showed(M.Go{1n, 101n}, R.start()) == M.Editing{11n} : M.Screen}:
  {==}

# Nor does it after that. The change is on the screen, the editor says Saved, and the file holds
# the work from before.
def saved() -> List<&2, M.Step>:
  R.saves(M.Go{1n, 101n} <> R.start(), 1n, M.Save{}, 6n, 101n)

def lost() -> {M.inside(M.run(saved()), 1n) == Some{M.Version{1n, M.Manifest{101n, M.Project{10n}}}} : Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.disobeys(claim, R.start(), 1n, 101n, M.Editing{11n}, shown(), no => no)
