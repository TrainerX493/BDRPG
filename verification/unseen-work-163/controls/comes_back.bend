import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1's Save fails and says that nothing was saved. Later it saves after all, without another
# button.

def failed() -> List<&2, M.Step>:
  M.Break{1n} <> M.Choose{1n, M.Save{}} <> R.start()

def stopped() -> {L.screen(failed(), 1n) == M.Stopped{} : M.Screen}:
  {==}

def history() -> List<&2, M.Step>:
  L.goes_on(6n, 1n, 101n, failed())

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{1n, M.Version{1n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def refuted(claim: R.Law1()) -> Empty:
  R.met(history(), 1n, 1n, 1n, M.Manifest{101n, M.Project{11n}}, M.folder(M.run(M.Go{1n, 101n} <> history()), 1n),
    R.saved(claim, history(), 1n, 101n, 1n, 1n, M.Manifest{101n, M.Project{11n}}, shown()))
