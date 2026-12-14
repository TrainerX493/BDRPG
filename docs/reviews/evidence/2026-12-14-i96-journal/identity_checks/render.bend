import Base
import ./identity.bend as M
import ./identity_spec.bend as S

def problem(p: M.Problem) -> String:
  match p:
    case M.Rejected{}:
      "r"
    case M.BlockedLink{}:
      "b"
    case M.InvalidStairRun{}:
      "i"
    case M.AbstractStair{}:
      "a"
    case M.ObstructedFloor{}:
      "f"
    case M.StartProblem{}:
      "s"

def object(t: Maybe<&2, M.Target>) -> String:
  match t:
    case None{}:
      "."
    case Some{M.Tile{n}}:
      "t" ++ Nat.show(n)
    case Some{M.Boundary{edge, id}}:
      "e" ++ Nat.show(edge) ++ "/" ++ Nat.show(id)
    case Some{M.Link{n}}:
      "l" ++ Nat.show(n)
    case Some{M.Start{n}}:
      "s" ++ Nat.show(n)

def direction(d: M.Direction) -> String:
  match d:
    case M.NoLink{}:
      "."
    case M.Neighbor{a, b}:
      "n" ++ Nat.show(a) ++ "/" ++ Nat.show(b)
    case M.Transition{x}:
      "x" ++ Nat.show(x)

def problem_key(k: Maybe<&2, M.Identity>) -> String:
  match k:
    case None{}:
      "-"
    case Some{M.Identity{p, t, d}}:
      problem(p) ++ ":" ++ object(t) ++ ":" ++ direction(d)

def screen(d: M.Display) -> String:
  match d:
    case M.Absent{}:
      "-"
    case M.Showing{m, r, t, k}:
      Nat.show(m) ++ "/" ++ Nat.show(r) ++ ":" ++ object(t) ++ ":" ++ problem_key(k)

def status(s: M.Status) -> String:
  match s:
    case M.Published{}:
      "p"
    case M.Accepted{}:
      "a"
    case M.NoPage{}:
      "x"
    case M.NoRow{}:
      "y"
    case M.NoRelated{}:
      "z"

def rows(xs: List<&2, M.Observation>) -> String:
  match xs:
    case Nil{}:
      ""
    case Con{M.Observation{s, d}, rest}:
      status(s) ++ ":" ++ screen(d) ++ ";" ++ rows(rest)

def test(+events: List<&2, M.Entry>) -> String:
  rows(M.run(events)) ++ " | " ++ rows(S.exact(events)) ++ "\n"

def main() -> IO(Unit):
  do IO<Unit>:
