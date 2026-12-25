import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 2 undoes its change and saves. The bytes are what editor 1 opened, but the file is a
# later one, and editor 1 replaces it. Nothing is lost here. The law still says no.

def history() -> List<&2, M.Step>:
  R.saves(R.saves(M.Choose{2n, M.Edit{10n}} <> R.start(), 2n, M.Save{}, 6n, 102n), 1n, M.Save{}, 5n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def replaced() -> {M.inside(M.run(history()), 1n) == Some{M.Version{1n, M.Manifest{102n, M.Project{10n}}}} : Maybe<&2, M.Version>}:
  {==}

def never_agreed() -> R.Never_agreed(history(), 1n, M.Version{1n, M.Manifest{102n, M.Project{10n}}}):
  {==}

def no_outsider() -> R.Unhelped(history(), 1n, M.Version{1n, M.Manifest{102n, M.Project{10n}}}):
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.unseen(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}},
    M.Version{1n, M.Manifest{102n, M.Project{10n}}}, shown(), replaced(), never_agreed(), no_outsider())
