import Base
import ./identity.bend as M
import ./identity_spec.bend as S

type Runs is Data:
  Runs{model: List<&2, M.Observation>, reference: List<&2, M.Observation>}

def edge(+a: Nat, +b: Nat) -> M.Row:
  M.Row{M.Identity{M.BlockedLink{}, Some{M.Tile{a}}, M.Neighbor{a, b}}, [M.Tile{b}]}

def main() -> Runs:
  +t = {Some{M.Tile{22n}} : Maybe<&2, M.Target>}
  +rows = {[edge(22n, 21n), edge(21n, 22n)] : List<&2, M.Row>}
  empty = {M.Row{M.Identity{M.StartProblem{}, None{}, M.NoLink{}}, []} : M.Row}
  +first = {M.Publish{M.Page{1n, 0n, t, rows, None{}}} : M.Entry}
  +entries = {[first, M.Choose{1n, Some{0n}}, M.Publish{M.Page{2n, 4n, None{}, [empty], None{}}},
    M.Choose{0n, None{}}, M.Publish{M.Page{1n, 0n, t, rows, Some{M.StartProblem{}}}},
    M.Choose{0n, None{}}, first, M.Publish{M.Page{1n, 1n, t, rows, None{}}}, first] : List<&2, M.Entry>}
  Runs{M.run(entries), S.exact(entries)}
