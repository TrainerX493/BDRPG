import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Nobody else does anything, the file is as editor 1 left it, and Save never goes through.

def pressed() -> List<&2, M.Step>:
  M.Choose{1n, M.Save{}} <> R.start()

def held() -> M.Held:
  M.Held{1n, R.opened(), M.Project{11n}}

def refuted(claim: R.Law2()) -> Empty:
  R.never_saves(pressed(), held(), 1n, 1n, Some{M.Project{11n}}, {==}, {==},
    claim(R.start())(1n)(M.Save{})(1n)(1n)(Some{R.opened()})(x => R.quiet(R.start(), x, {==}))({==})({==}))
