import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 says by itself that it is saving, and takes no button from then on. No button began that
# save, so the second law still asks for a Save to go through.

def busy() -> List<&2, M.Step>:
  M.Go{1n, 101n} <> R.start()

def says() -> {L.screen(busy(), 1n) == M.Saving{} : M.Screen}:
  {==}

def ed() -> M.Editor:
  M.Editor{Some{M.Held{1n, R.opened(), M.Project{11n}}}, M.Asking{0n, None{}}}

def not_begun(acted: Bool, -before: List<&2, M.Step>, -earlier: Maybe<&2, L.Press>, none: {earlier == None{} : Maybe<&2, L.Press>}) ->
    {L.press.newer(acted, M.Saving{}, M.Go{1n, 101n}, before, earlier) == None{} : Maybe<&2, L.Press>}:
  match acted:
    case True{}:
      none
    case False{}:
      none

def quiet(+x: Nat) -> R.Rests(busy(), x):
  not_begun(L.acted(M.Go{1n, 101n}, R.start(), x), R.start(), L.press(R.start(), x), R.quiet(R.start(), x, {==}))

def refuted(claim: R.Law2()) -> Empty:
  R.never_saves(M.Choose{1n, M.Save{}} <> busy(), ed(), 1n, 101n, Some{M.Project{11n}}, {==}, {==}, {==},
    claim(busy())(1n)(M.Save{})(101n)(1n)(Some{R.opened()})(x => quiet(x))({==})({==}))
