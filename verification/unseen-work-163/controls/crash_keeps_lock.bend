import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 crashes in the middle of a save, and its lock stays. Nobody is saving any more, but
# editor 2 can never save in that folder again.

def crashed() -> List<&2, M.Step>:
  M.Crash{1n} <> R.saves(R.start(), 1n, M.Save{}, 3n, 101n)

def refused() -> List<&2, M.Step>:
  R.saves(crashed(), 2n, M.Save{}, 2n, 102n)

def held() -> M.Held:
  M.Held{1n, R.opened(), M.Project{12n}}

def idle() -> R.Idle(refused(), 2n, held()):
  {==}

def stopped() -> R.Stopped(refused(), 2n):
  {==}

def none(+steps: Nat, went: L.Went(L.goes_on(steps, 2n, 102n, M.Choose{2n, M.Save{}} <> crashed()), 2n, 1n, Some{M.Project{12n}})) ->
    Empty:
  match steps:
    case 0n:
      R.not_saved(M.Saving{}, 1n, {==}, R.says(M.Choose{2n, M.Save{}} <> crashed(), 2n, 1n, Some{M.Project{12n}}, went))
    case 1n:
      R.not_saved(M.Saving{}, 1n, {==}, R.says(R.saves(crashed(), 2n, M.Save{}, 1n, 102n), 2n, 1n, Some{M.Project{12n}}, went))
    case 2n+more:
      R.never_saves_after(more, refused(), held(), 2n, 102n, 1n, Some{M.Project{12n}}, idle(), stopped(),
        R.twice_later(more, 2n, 102n, M.Choose{2n, M.Save{}} <> crashed(), 1n, Some{M.Project{12n}}, went))

def quiet(+x: Nat) -> {L.saving(L.screen(crashed(), x)) == False{} : Bool}:
  R.quiet_after(R.saves(R.start(), 1n, M.Save{}, 3n, 101n), 1n, x, {==})

def exhausted(steps: Exists(Nat, n =>
    L.Went(L.goes_on(n, 2n, 102n, M.Choose{2n, M.Save{}} <> crashed()), 2n, 1n, Some{M.Project{12n}}))) -> Empty:
  (+n, went) = steps
  none(n, went)

def wanted() -> {L.aim(M.run(crashed()), L.screen(crashed(), 2n), M.Save{}, L.project(crashed(), 2n)) ==
    Some{L.Goal{1n, Some{R.opened()}}} : Maybe<&2, L.Goal>}:
  {==}

def there() -> {M.look(M.run(crashed()), 1n) == Some{R.opened()} : Maybe<&2, M.Version>}:
  {==}

def refuted(claim: R.Law2()) -> Empty:
  exhausted(claim(crashed())(2n)(M.Save{})(102n)(1n)(Some{R.opened()})(x => quiet(x))(wanted())(there()))
