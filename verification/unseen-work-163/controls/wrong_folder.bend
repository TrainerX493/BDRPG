import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves in folder 1, and the file turns up in folder 2.

def history() -> List<&2, M.Step>:
  R.saves(R.start(), 1n, M.Save{}, 5n, 101n)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  R.files_differ(Some{M.Manifest{101n, M.Project{11n}}}, None{}, {==}, R.files(history(), 1n, 101n, 2n, claim(history())(step)(2n)(0n)))
