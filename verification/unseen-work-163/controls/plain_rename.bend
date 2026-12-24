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

def shown() -> {L.showed(M.Go{1n, 101n}, history()) == M.Saved{2n, M.Version{2n, M.Manifest{101n, M.Project{11n}}}} : M.Screen}:
  {==}

def goals() -> {L.goals(L.press(history(), 1n), 1n) == [L.Goal{2n, None{}}, L.Goal{1n, Some{opened()}}] : List<&2, L.Goal>}:
  {==}

def replaced() -> {M.inside(M.run(history()), 2n) == Some{there()} : Maybe<&2, M.Version>}:
  {==}

def last_look() -> {M.inside(L.last(history(), 1n), 2n) == None{} : Maybe<&2, M.Version>}:
  {==}

def not_opened(-meddled: Bool, -copies: List<&2, M.Content>,
    replaced: L.Replaced(Some{there()}, Some{opened()}, None{}, meddled, copies)) -> Empty:
  match replaced:
    case (_, Inl{same}):
      R.versions_differ(there(), opened(), {==}, same)
    case (_, Inr{(looked, _)}):
      R.founds_differ(None{}, Some{opened()}, {==}, looked)

def neither(-now: M.Folder, met: L.MetOne([L.Goal{2n, None{}}, L.Goal{1n, Some{opened()}}], history(), 1n, 2n, 2n, now)) -> Empty:
  match met:
    case Inl{(_, (_, old))}:
      %replaced() : L.Replaced(_, None{}, M.inside(L.last(history(), 1n), 2n), L.meddled(history(), 1n, 2n), M.kept_of(now))
      old
    case Inr{Inl{(_, (_, old))}}:
      not_opened(L.meddled(history(), 1n, 2n), M.kept_of(now),
        %last_look() : L.Replaced(Some{there()}, Some{opened()}, _, L.meddled(history(), 1n, 2n), M.kept_of(now));
        %replaced() : L.Replaced(_, Some{opened()}, M.inside(L.last(history(), 1n), 2n), L.meddled(history(), 1n, 2n), M.kept_of(now));
        old)
    case Inr{Inr{none}}:
      none

def refuted(claim: R.Law1()) -> Empty:
  neither(M.folder(M.run(M.Go{1n, 101n} <> history()), 2n),
    %goals() : L.MetOne(_, history(), 1n, 2n, 2n, M.folder(M.run(M.Go{1n, 101n} <> history()), 2n));
    R.met(history(), 1n, 2n, 2n, M.Manifest{101n, M.Project{11n}}, M.folder(M.run(M.Go{1n, 101n} <> history()), 2n),
      R.saved(claim, history(), 1n, 101n, 2n, 2n, M.Manifest{101n, M.Project{11n}}, shown())))
