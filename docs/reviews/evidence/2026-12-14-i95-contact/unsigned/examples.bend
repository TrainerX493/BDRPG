import Base
import ./contact.bend as M
import ./contact_spec.bend as S

def show(answer: M.Answer) -> String:
  match answer:
    case M.Clear{}:
      "clear"
    case M.Blocked{i, d, r, t}:
      Nat.show(i) ++ "/" ++ Nat.show(d) ++ "/" ++ Nat.show(r) ++ "/" ++ Nat.show(t)

def row(label: String, +scene: List<&2, M.Solid>, +q: M.Query) -> IO(Unit):
  model = M.first(M.Body{0n, 1n}, scene, q)
  spec = S.exact(M.Body{0n, 1n}, scene, q)
  IO.print(label ++ " " ++ show(model) ++ " " ++ show(spec))

def main() -> IO(Unit):
  +tie = {[M.Solid{7n, M.Point{1n, 1n, 0n}, 0n, 0n, 0n}, M.Solid{5n, M.Point{0n, 1n, 0n}, 0n, 0n, 0n}] : List<&2, M.Solid>}
  +pair = {[M.Solid{7n, M.Point{3n, 5n, 2n}, 1n, 0n, 0n}, M.Solid{7n, M.Point{2n, 1n, 0n}, 0n, 0n, 1n}] : List<&2, M.Solid>}
  +slab = {[M.Solid{4n, M.Point{0n, 5n, 0n}, 0n, 0n, 0n}] : List<&2, M.Solid>}
  +start = {M.Point{0n, 0n, 0n} : M.Point}
  do IO<Unit>:
    row("empty-scene", [], M.Stand{start})
    row("empty-route", tie, M.EmptyRoute{})
    row("one-point", tie, M.Route{start, []})
    row("stand", tie, M.Stand{start})
    row("stationary", tie, M.Route{start, [M.Z{0n}, M.X{4n}]})
    row("inward-tie", tie, M.Route{start, [M.X{4n}]})
    row("outward", tie, M.Route{M.Point{3n, 0n, 0n}, [M.X{4n}]})
    row("end-graze", tie, M.Route{M.Point{4n, 0n, 0n}, [M.X{3n}]})
    row("reverse-x", tie, M.Route{M.Point{4n, 0n, 0n}, [M.X{0n}]})
    row("earlier-leg", pair, M.Route{M.Point{0n, 0n, 1n}, [M.X{0n}, M.X{4n}, M.Y{4n}, M.Z{7n}]})
    row("reverse-z", pair, M.Route{M.Point{4n, 4n, 7n}, [M.Z{1n}, M.Y{0n}, M.X{0n}, M.X{0n}]})
    row("flush-floor", slab, M.Stand{M.Point{0n, 5n, 0n}})
    row("flush-ceiling", slab, M.Route{start, [M.Y{3n}]})
    row("vertical-up", slab, M.Route{start, [M.Y{8n}]})
    row("vertical-down", slab, M.Route{M.Point{0n, 8n, 0n}, [M.Y{0n}]})
