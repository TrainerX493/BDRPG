import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 saves into an empty folder without a question. A project appears there in the instant
# before the rename, which replaces it. The law's exception doesn't cover this: a save that may
# replace nothing must never do so.

def history() -> List<&2, M.Step>:
  M.Rewrite{2n, Some{M.Manifest{107n, M.Project{20n}}}} <> R.saves(R.start(), 1n, M.SaveAs{2n}, 6n, 101n)

def there() -> M.Version:
  M.Version{2n, M.Manifest{107n, M.Project{20n}}}

def opened() -> M.Version:
  M.Version{1n, M.Manifest{100n, M.Project{10n}}}

def goal(met: L.MetOne(L.goals(L.press(history(), 1n), 1n), history(), 1n, 2n, 2n,
    M.folder(M.run(M.Go{1n, 101n} <> history()), 2n))) -> Empty:
  match met:
    case Inl{(_, (_, replaced))}:
      replaced
    case Inr{Inl{(_, (_, (_, Inl{same})))}}:
      R.versions_differ(there(), opened(), {==}, same)
    case Inr{Inl{(_, (_, (_, Inr{(looked, _)})))}}:
      R.founds_differ(None{}, Some{opened()}, {==}, looked)
    case Inr{Inr{none}}:
      none

def wrong(rule: L.SavedRight(history(), 1n, 2n, 2n, M.Manifest{101n, M.Project{11n}},
    M.folder(M.run(M.Go{1n, 101n} <> history()), 2n))) -> Empty:
  (_, rest) = rule
  (_, met) = rest
  goal(met)

def refuted(claim: R.Law1()) -> Empty:
  step = {M.Go{1n, 101n} : M.Step}
  wrong(claim(history())(step)(2n))
