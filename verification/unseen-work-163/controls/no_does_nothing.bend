import Base
import ./subject.bend as M
import ./statements.bend as L
import ./facts.bend as F
import ./refute.bend as R

# Editor 1 is asked whether to replace another project. No doesn't close the question, and nothing
# else does but Yes.

def there() -> Maybe<&2, M.Version>:
  Some{M.Version{3n, M.Manifest{103n, M.Project{30n}}}}

def history() -> List<&2, M.Step>:
  R.tell([M.Repoint{3n, Some{3n}}, M.Rewrite{3n, Some{M.Manifest{103n, M.Project{30n}}}}, M.Choose{1n, M.SaveAs{3n}}], R.start())

def is_new(same: {M.Same{} == M.Stopped{} : M.Screen}) -> Empty:
  F.never(Equal.cong(M.Screen, Bool, s => L.is_new(s), M.Same{}, M.Stopped{}, same))

def refuted(claim: R.NoCloses()) -> Empty:
  is_new(claim(history())(1n)(3n)(there())({==}))
