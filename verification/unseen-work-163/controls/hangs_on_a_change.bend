import Base
import ./subject.bend as M
import ./statements.bend as L
import ./refute.bend as R

# Editor 1 answers its user's change by saying that it is saving, and takes no button from then on.
# A change begins no save, so the second law still asks for a Save to go through.

def open() -> List<&2, M.Step>:
  R.tell([M.Repoint{1n, Some{1n}}, M.Rewrite{1n, Some{M.Manifest{100n, M.Project{10n}}}}, M.Choose{1n, M.Open{1n}}], Nil{})

def busy() -> List<&2, M.Step>:
  M.Choose{1n, M.Edit{11n}} <> open()

def says() -> {L.screen(busy(), 1n) == M.Saving{} : M.Screen}:
  {==}

def ed() -> M.Editor:
  M.Editor{Some{M.Held{1n, R.opened(), M.Project{11n}}}, M.Asking{0n, None{}}}

def not_begun(acted: Bool, -before: List<&2, M.Step>, -earlier: Maybe<&2, L.Press>, none: {earlier == None{} : Maybe<&2, L.Press>}) ->
    {L.press.newer(acted, M.Saving{}, M.Choose{1n, M.Edit{11n}}, before, earlier) == None{} : Maybe<&2, L.Press>}:
  match acted:
    case True{}:
      {==}
    case False{}:
      none

def quiet(+x: Nat) -> R.Rests(busy(), x):
  not_begun(L.acted(M.Choose{1n, M.Edit{11n}}, open(), x), open(), L.press(open(), x), R.quiet(open(), x, {==}))

def refuted(claim: R.Law2()) -> Empty:
  R.never_saves(M.Choose{1n, M.Save{}} <> busy(), ed(), 1n, 101n, Some{M.Project{10n}}, {==}, {==}, {==},
    claim(busy())(1n)(M.Save{})(101n)(1n)(Some{R.opened()})(x => quiet(x))({==})({==}))
