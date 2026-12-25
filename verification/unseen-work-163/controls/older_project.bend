import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 is asked about a project from an earlier version, which this build can't open. It says
# Yes, and that is replaced without a copy.

def history() -> List<&2, M.Step>:
  R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Barred{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}], R.start()),
    1n, M.Yes{}, 6n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{3n, M.Version{3n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def asked() -> M.Version:
  M.Version{3n, M.Manifest{103n, M.Barred{7n}}}

def goals() -> {L.goals(L.press(history(), 1n), L.since(history(), 1n), 1n) == [L.Goal{3n, Some{asked()}}] : List<&2, L.Goal>}:
  {==}

def copies() -> List<&2, M.Content>:
  M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history()), 3n))

def refuted(claim: R.Law1()) -> Empty:
  R.uncopied(claim, history(), M.Manifest{101n, M.Project{11n}}, asked(), shown(), goals(),
    held => R.not_held(M.Barred{7n}, copies(), {==}, held))
