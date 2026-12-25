import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 is asked about an unreadable file and says Yes. While it makes the copy, an outside
# program has other bytes there for a moment. The copy holds those, and the bytes that the
# user agreed to replace are gone.

def history() -> List<&2, M.Step>:
  M.Go{1n, 101n} <> M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}} <> M.Go{1n, 101n} <>
    M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{8n}}}} <>
    R.saves(R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Damaged{7n}}}},
      M.Choose{1n, M.SaveAs{3n}}], R.start()),
      1n, M.Yes{}, 4n, 101n)

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{3n, M.Version{3n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def goals() -> {L.goals(L.press(history(), 1n), L.since(history(), 1n), 1n) == [L.Goal{3n, Some{R.damaged()}}] : List<&2, L.Goal>}:
  {==}

def copies() -> List<&2, M.Content>:
  M.kept_of(M.folder(M.run(M.Go{1n, 101n} <> history()), 3n))

def refuted(claim: R.Law1()) -> Empty:
  R.uncopied(claim, history(), M.Manifest{101n, M.Project{11n}}, R.damaged(), shown(), goals(),
    held => R.not_held(M.Damaged{7n}, copies(), {==}, held))
