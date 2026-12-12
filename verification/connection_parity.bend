import Base
import ./connections.bend as C

# Answers connections.bend's queries; see docs/FORMAL-VERIFICATION.md#connection-fixture.
# `H LABEL HEADING TURN MAX EXITS` prints `LABEL REQUESTED CHOSEN`, CHOSEN `-` when none.
# `M LABEL REACH FLOORS BOUNDARIES JUMPS` prints `LABEL LINKS`, LINKS `-` when none.
# Either prints `LABEL invalid` when the model rejects the case. A malformed line
# prints it to stderr and exits 2. Inputs are sized by the Rust harness.

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def items.go(+s: String, empty: Bool) -> List<&2, String>:
  match empty:
    case True{}:
      Nil{}
    case False{}:
      String.split(s, ',')

def items(+s: String) -> List<&2, String>:
  items.go(s, String.eq(s, "-"))

def negate(n: Maybe<&2, Nat>) -> Maybe<&2, C.Int>:
  match n:
    case Some{0n}:
      Some{C.Pos{0n}}
    case Some{1n+p}:
      Some{C.Neg{p}}
    case None{}:
      None{}

def pos(n: Maybe<&2, Nat>) -> Maybe<&2, C.Int>:
  match n:
    case Some{p}:
      Some{C.Pos{p}}
    case None{}:
      None{}

def Int.read(s: String) -> Maybe<&2, C.Int>:
  match s:
    case SCon{'-', t}:
      negate(Nat.read(t))
    case t:
      pos(Nat.read(t))

def read_nats(ws: List<&2, String>) -> Maybe<&2, List<&2, Nat>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(Nat, Nat.read(w), read_nats(t))

def read_side(s: String) -> Maybe<&2, C.Side>:
  match s:
    case "N":
      Some{C.North{}}
    case "E":
      Some{C.East{}}
    case "S":
      Some{C.South{}}
    case "W":
      Some{C.West{}}
    case _:
      None{}

def read_face(s: String) -> Maybe<&2, C.Face>:
  match s:
    case "wall":
      Some{C.Wall{}}
    case "door":
      Some{C.Door{}}
    case "open":
      Some{C.Opening{}}
    case _:
      None{}

def read_floor(ws: List<&2, String>) -> Maybe<&2, C.Floor>:
  match ws:
    case Con{id, Con{x, Con{z, Con{l, Nil{}}}}}:
      do Maybe<&2, C.Floor>:
        i : Nat <- Nat.read(id)
        a : C.Int <- Int.read(x)
        b : C.Int <- Int.read(z)
        c : C.Int <- Int.read(l)
        return C.Floor{i, a, b, c}
    case _:
      None{}

def read_boundary(ws: List<&2, String>) -> Maybe<&2, C.Boundary>:
  match ws:
    case Con{n, Con{s, Con{f, Nil{}}}}:
      do Maybe<&2, C.Boundary>:
        i : Nat <- Nat.read(n)
        side : C.Side <- read_side(s)
        face : C.Face <- read_face(f)
        return C.Boundary{i, side, face}
    case _:
      None{}

def read_jump(ws: List<&2, String>) -> Maybe<&2, C.Jump>:
  match ws:
    case Con{s, Con{d, Nil{}}}:
      do Maybe<&2, C.Jump>:
        a : Nat <- Nat.read(s)
        b : Nat <- Nat.read(d)
        return C.Jump{a, b}
    case _:
      None{}

def read_floors(ws: List<&2, String>) -> Maybe<&2, List<&2, C.Floor>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(C.Floor, read_floor(String.split(w, ':')), read_floors(t))

def read_boundaries(ws: List<&2, String>) -> Maybe<&2, List<&2, C.Boundary>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(C.Boundary, read_boundary(String.split(w, ':')), read_boundaries(t))

def read_jumps(ws: List<&2, String>) -> Maybe<&2, List<&2, C.Jump>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(C.Jump, read_jump(String.split(w, ':')), read_jumps(t))

def field(xs: List<&2, String>) -> String:
  match xs:
    case Nil{}:
      "-"
    case Con{h, t}:
      String.join(h <> t, ",")

def show_travel(t: C.Crossing) -> String:
  match t:
    case C.OnFoot{}:
      "walk"
    case C.ViaDoor{id}:
      "door:" ++ Nat.show(id)
    case C.ViaPortal{}:
      "portal"

def show_links(ls: List<&2, C.Connection>) -> List<&2, String>:
  match ls:
    case Nil{}:
      Nil{}
    case Con{C.Connection{s, d, t}, rest}:
      (Nat.show(s) ++ ">" ++ Nat.show(d) ++ ":" ++ show_travel(t)) <> show_links(rest)

def show_choice(c: Maybe<&2, Nat>) -> String:
  match c:
    case None{}:
      "-"
    case Some{h}:
      Nat.show(h)

def show_heading(result: Maybe<&2, C.HeadingRequest>) -> String:
  match result:
    case None{}:
      "invalid"
    case Some{C.HeadingRequest{requested, chosen}}:
      Nat.show(requested) ++ " " ++ show_choice(chosen)

def plan.answer(+p: C.Plan, ok: Bool) -> String:
  match ok:
    case False{}:
      "invalid"
    case True{}:
      field(show_links(C.connections(p)))

def plan(+p: C.Plan) -> String:
  plan.answer(p, C.valid(p))

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{"H", Con{label, Con{h, Con{t, Con{max, Con{+exits, Nil{}}}}}}}:
      do Maybe<&2, String>:
        a : Nat <- Nat.read(h)
        b : C.Int <- Int.read(t)
        c : Nat <- Nat.read(max)
        xs : List<&2, Nat> <- read_nats(items(exits))
        return label ++ " " ++ show_heading(C.request_heading(a, b, c, xs))
    case Con{"M", Con{label, Con{r, Con{+fs, Con{+bs, Con{+js, Nil{}}}}}}}:
      do Maybe<&2, String>:
        reach : Nat <- Nat.read(r)
        floors : List<&2, C.Floor> <- read_floors(items(fs))
        boundaries : List<&2, C.Boundary> <- read_boundaries(items(bs))
        jumps : List<&2, C.Jump> <- read_jumps(items(js))
        return label ++ " " ++ plan(C.Plan{reach, floors, boundaries, jumps})
    case _:
      None{}

def answers.line(+line: String, blank: Bool, got: Maybe<&2, String>,
  rest: Result<&2, &2, String, String>) -> Result<&2, &2, String, String>:
  match blank got rest:
    case True{} _ _:
      rest
    case _ None{} _:
      Fail{line}
    case _ Some{a} Done{out}:
      Done{a ++ "\n" ++ out}
    case _ _ Fail{bad}:
      Fail{bad}

def answers(lines: List<&2, String>) -> Result<&2, &2, String, String>:
  match lines:
    case Nil{}:
      Done{""}
    case Con{+line, rest}:
      answers.line(line, String.is_empty(line), query(String.split(line, ' ')), answers(rest))

def report(r: Result<&2, &2, String, String>) -> IO(Unit):
  match r:
    case Done{out}:
      IO.write(out)
    case Fail{line}:
      IO.die(Unit, 2, "malformed query: " ++ line)

def respond(read: File & Result<&1, &1, U32 & String, String>) -> IO(Unit):
  (file, got) = read
  do IO<Unit>:
    File.close(file)
    text : String <- IO.pass(String, got)
    report(answers(String.lines(text)))

def run_files(paths: List<String>) -> IO(Unit):
  match paths:
    case Nil{}:
      IO.pure(Unit, Unit{})
    case Con{path, rest}:
      do IO<Unit>:
        file : File <- IO.try(File, File.open(path, "r"))
        read : File & Result<&1, &1, U32 & String, String> <- File.read(file, 1048576)
        respond(read)
        run_files(rest)

def run_args(args: List<String>) -> IO(Unit):
  match args:
    case Con{_, Con{path, rest}}:
      run_files(path <> rest)
    case _:
      IO.die(Unit, 2, "usage: bend connection_parity.bend INPUT [INPUT ...]")

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    run_args(args)
