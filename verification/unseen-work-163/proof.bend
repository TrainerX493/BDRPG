import Base
import ./statements.bend as L
import ./replaced.bend as R
import ./healthy.bend as W

# Both laws, from the files above them. README.md says what each file proves.

def L.no_unseen_work_is_replaced(history, step, folder, path):
  R.respects(history, step, folder, path)

def L.a_healthy_save_goes_through(history, e, button, id, path, version, quiet, wanted, there):
  W.through(history, e, button, id, path, version, quiet, wanted)(there)
