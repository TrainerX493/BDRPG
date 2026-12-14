import Base
import ./identity.bend as M
import ./identity_spec.bend as S

# Two rows share a subject. Both histories end on the same empty page.
def sample() -> List<&2, M.Entry>:
  +t = {Some{M.Tile{0n}} : Maybe<&2, M.Target>}
  a = {M.Row{M.Identity{M.BlockedLink{}, t, M.Neighbor{0n, 1n}}, [M.Tile{1n}]} : M.Row}
  b = {M.Row{M.Identity{M.BlockedLink{}, t, M.Neighbor{0n, 2n}}, [M.Tile{2n}]} : M.Row}
  +e = {M.Publish{M.Page{0n, 0n, t, [a, b], None{}}} : M.Entry}
  [e, M.Choose{1n, None{}}, e, M.Publish{M.Page{1n, 0n, None{}, [], None{}}}]

def correct(xs: List<&2, M.Observation>) -> Bool:
  match xs:
    case Con{_, Con{_, Con{M.Observation{M.Published{}, M.Showing{_, _, _, Some{M.Identity{_, _, M.Neighbor{_, 2n}}}}}, _}}}:
      True{}
    case _:
      False{}

def motive(x: Bool) -> Type:
  match x:
    case False{}:
      Unit
    case True{}:
      Empty

def clash(e: {False{} == True{} : Bool}) -> Empty:
  %e : motive(_)
  Unit{}

law refute:
  for f: @entries: List<&2, M.Entry> -> {M.run(entries) == S.exact(entries) : List<&2, M.Observation>}
  Empty

def refute(f):
  clash(Equal.cong(List<&2, M.Observation>, Bool, correct, M.run(sample()), S.exact(sample()), f(sample())))
