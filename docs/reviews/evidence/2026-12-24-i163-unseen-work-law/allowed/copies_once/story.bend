import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as Z

def tell(steps: List<&2, M.Step>, history: List<&2, M.Step>) -> List<&2, M.Step>:
  match steps:
    case Nil{}:
      history
    case Con{step, rest}:
      tell(rest, step <> history)

def saves(history: List<&2, M.Step>, +e: Nat, button: M.Button, n: Nat, +id: Nat) -> List<&2, M.Step>:
  L.goes_on(n, e, id, M.Choose{e, button} <> history)

def version(folder: Nat, id: Nat, work: Nat) -> M.Version:
  M.Version{folder, M.Manifest{id, M.Project{work}}}

def Holds(-history: List<&2, M.Step>, -folder: Nat, -version: M.Version) -> Data:
  {M.inside(M.run(history), folder) == Some{version} : Maybe<&2, M.Version>}

def Shows(-history: List<&2, M.Step>, -e: Nat, -screen: M.Screen) -> Data:
  {L.screen(history, e) == screen : M.Screen}

# Path 1 leads to folder 1 with work 10. Editors 1 and 2 opened it and changed it to 11 and 12.
# Path 2 leads to folder 2, with work 20 that nobody here has opened.
def start() -> List<&2, M.Step>:
  tell([M.Repoint{1n, Some{1n}}, M.Rewrite{1n, Some{M.Manifest{100n, M.Project{10n}}}},
    M.Repoint{2n, Some{2n}}, M.Rewrite{2n, Some{M.Manifest{200n, M.Project{20n}}}},
    M.Choose{1n, M.Open{1n}}, M.Choose{2n, M.Open{1n}}, M.Choose{1n, M.Edit{11n}}, M.Choose{2n, M.Edit{12n}}], Nil{})

# Path 2 holds a damaged file. Editor 1 replaces it. The same bytes come back later, as a new file, and
# editor 2 replaces that. Only one copy was ever made. If somebody deleted that one in between, none is left.
def broken() -> List<&2, M.Step>:
  M.Rewrite{2n, Some{M.Manifest{201n, M.Damaged{7n}}}} <> start()
def first() -> List<&2, M.Step>:
  saves(M.Choose{1n, M.SaveAs{2n}} <> broken(), 1n, M.Yes{}, 7n, 101n)
def back() -> List<&2, M.Step>:
  M.Rewrite{2n, Some{M.Manifest{202n, M.Damaged{7n}}}} <> first()
def second() -> List<&2, M.Step>:
  saves(M.Choose{2n, M.SaveAs{2n}} <> back(), 2n, M.Yes{}, 7n, 102n)
def story() -> Pair(Shows(second(), 2n, M.Saved{2n, version(2n, 102n, 12n)}),
    Pair({M.kept_of(M.folder(M.run(back()), 2n)) == [M.Damaged{7n}] : List<&2, M.Content>},
      {M.kept_of(M.folder(M.run(second()), 2n)) == [M.Damaged{7n}] : List<&2, M.Content>})):
  ({==}, ({==}, {==}))
