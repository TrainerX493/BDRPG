import Base
import ./portal-walk-162/model/prior_r3/port.bend as P
import ./portal-walk-162/model/domain.bend as D
import ./portal-walk-162/model/witnesses.bend as W
import ./portal-walk-162/model/reference.bend as R
import ./portal-walk-162/model/subject.bend as S
import ./portal-walk-162/model/authored_word_refinement.bend as A

def tile(t: P.TileId) -> String:
  P.TileId{bits} = t
  Nat.show(Word.to_nat(64n, bits))

def transition(t: D.TransitionId) -> String:
  D.TransitionId{bits} = t
  Nat.show(Word.to_nat(64n, bits))

def pair(a: P.TileId, b: P.TileId) -> String:
  tile(a) ++ ">" ++ tile(b)

def floor(f: D.Floor) -> String:
  D.Floor{id, P.Site{x, z}, D.Level{level}} = f
  tile(id) ++ ":" ++ U32.show(x) ++ "," ++ U32.show(z) ++ "," ++ Nat.show(level)

def boundary(e: D.SharedEdge) -> String:
  match e:
    case D.NoBoundary{}:
      "no-boundary"
    case D.Opening{}:
      "opening"
    case D.Wall{}:
      "wall"
    case D.Door{}:
      "door"

def authored(m: D.Snapshot) -> String:
  D.AuthoredMap{a, b, c, D.AuthoredPortal{id, from, to}, edge} = m
  floor(a) ++ " " ++ floor(b) ++ " " ++ floor(c) ++
    " portal:" ++ transition(id) ++ ":" ++ pair(from, to) ++ " " ++ boundary(edge)

def key(k: D.Key) -> String:
  match k:
    case D.Transition{id}:
      "transition:" ++ transition(id)
    case D.Neighbor{from, to}:
      "neighbor:" ++ pair(from, to)

def travel(t: D.Travel) -> String:
  match t:
    case D.ViaPortal{}:
      "portal"
    case D.Walk{}:
      "walk"

def selected(s: D.Selected) -> String:
  D.Link{k, from, to, t} = s
  key(k) ++ " " ++ pair(from, to) ++ " " ++ travel(t)

def step(s: D.Step) -> String:
  match s:
    case D.Landed{link, D.At{now}}:
      "landed " ++ selected(link) ++ " " ++ tile(now)
    case D.WrongOrigin{link, D.At{now}}:
      "wrong-origin " ++ selected(link) ++ " " ++ tile(now)
    case D.MissingLink{k, D.At{now}}:
      "missing-link " ++ key(k) ++ " " ++ tile(now)

def trace(t: D.Trace) -> String:
  D.TwoSteps{a, b} = t
  step(a) ++ "\n" ++ step(b) ++ "\n"

def report(model: D.Trace, spec: Maybe<&2, D.Trace>) -> IO(Unit):
  match spec:
    case None{}:
      IO.die(Unit, 2, "independent PW1 reference found no route")
    case Some{expected}:
      IO.write(trace(model) ++ trace(expected))

def checked(agrees: Bool, +m: D.Snapshot) -> IO(Unit):
  match agrees:
    case False{}:
      IO.die(Unit, 2, "Rust and Bend authored snapshots differ")
    case True{}:
      report(S.run(m, R.start_state(m), R.portal_request(m), R.walk_request(m)),
        A.expected_route_fast(m))

def run_args(args: List<String>, +m: D.Snapshot) -> IO(Unit):
  match args:
    case Con{_, Con{snapshot, Nil{}}}:
      checked(String.eq(snapshot, authored(m)), m)
    case _:
      IO.die(Unit, 2, "usage: bend portal-walk-readback.bend AUTHORED_PROJECTION")

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    run_args(args, W.authored())
