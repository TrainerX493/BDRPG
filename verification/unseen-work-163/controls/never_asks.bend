import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./refute.bend as R

# Editor 1 picks a folder with another project for a Save As. Nothing is saved, and it never asks.

def history() -> List<&2, M.Step>:
  R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}], R.start())

def there() -> M.Version:
  M.Version{3n, M.Manifest{103n, M.Project{30n}}}

def is_question(screen: M.Screen) -> Bool:
  match screen:
    case M.Asks{_, _}:
      True{}
    case _:
      False{}

def silent(asks: {M.Stopped{} == M.Asks{3n, Some{there()}} : M.Screen}) -> Empty:
  F.never(Equal.cong(M.Screen, Bool, s => is_question(s), M.Stopped{}, M.Asks{3n, Some{there()}}, asks))

def refuted(claim: R.Asks()) -> Empty:
  silent(claim(history())(1n)(3n)(M.Held{1n, R.opened(), M.Project{11n}})(there())({==})({==})({==})({==})({==}))
