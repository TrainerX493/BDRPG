import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 picks a folder with another project for a Save As, and is asked whether to replace that.
# Before anyone answers, another program deletes that project. The save goes on without an answer.

def asked() -> List<&2, M.Step>:
  R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}, M.Choose{1n, M.SaveAs{3n}}], R.start())

def asks() -> {L.screen(asked(), 1n) == M.Asks{3n, Some{M.Version{3n, M.Manifest{103n, M.Project{30n}}}}} : M.Screen}:
  {==}

def history() -> List<&2, M.Step>:
  L.goes_on(7n, 1n, 101n, M.Rewrite{3n, None{}} <> asked())

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{3n, M.Version{3n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.met(history(), 1n, 3n, 3n, M.Manifest{101n, M.Project{11n}}, M.folder(M.run(M.Go{1n, 101n} <> history()), 3n),
    R.saved(claim, history(), 1n, 101n, 3n, 3n, M.Manifest{101n, M.Project{11n}}, shown()))
