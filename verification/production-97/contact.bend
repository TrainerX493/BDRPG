import Base
import ../wall-grazing-162/model/approved_contact/contact.bend as M

# Runs the signed First Contact model (#95) on the scenes in a file, for
# src/navigation/collision/bend_model.rs and tests/bend_models.rs.
# `LABEL HALF HEIGHT SOLIDS QUERIES` prints `LABEL ANSWERS`, one answer for each query.
# HALF is half the body's width and HEIGHT its height.
# A solid is `TAG:X:Y:Z:DX:DY:DZ`: its lowest corner, then its size.
# A query is `S:X:Y:Z` to stand there, `E` for a route without a point, or `R:X:Y:Z` for a
# route from there. Each leg adds the one position that it changes, as in `R:0:0:5:X8:Y2`.
# An answer is `LEG:DISTANCE:RANK:TAG`, or `-` when nothing is in the way.
# A malformed line stops with exit 2. So does a size of 0 that the model can't have.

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

def pred(n: Maybe<&2, Nat>) -> Maybe<&2, Nat>:
  match n:
    case Some{1n+p}:
      Some{p}
    case _:
      None{}

def read_solid(ws: List<&2, String>) -> Maybe<&2, M.Solid>:
  match ws:
    case [t, a, b, c, d, e, f]:
      do Maybe<&2, M.Solid>:
        tag : Nat <- Nat.read(t)
        x : Nat <- Nat.read(a)
        y : Nat <- Nat.read(b)
        z : Nat <- Nat.read(c)
        dx : Nat <- pred(Nat.read(d))
        dy : Nat <- Nat.read(e)
        dz : Nat <- pred(Nat.read(f))
        return M.Solid{tag, M.Point{x, y, z}, dx, dy, dz}
    case _:
      None{}

def read_solids(ws: List<&2, String>) -> Maybe<&2, List<&2, M.Solid>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(M.Solid, read_solid(String.split(w, ':')), read_solids(t))

def read_step(w: String) -> Maybe<&2, M.Step>:
  match w:
    case SCon{'X', t}:
      do Maybe<&2, M.Step>:
        to : Nat <- Nat.read(t)
        return M.X{to}
    case SCon{'Y', t}:
      do Maybe<&2, M.Step>:
        to : Nat <- Nat.read(t)
        return M.Y{to}
    case SCon{'Z', t}:
      do Maybe<&2, M.Step>:
        to : Nat <- Nat.read(t)
        return M.Z{to}
    case _:
      None{}

def read_steps(ws: List<&2, String>) -> Maybe<&2, List<&2, M.Step>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(M.Step, read_step(w), read_steps(t))

def read_point(a: String, b: String, c: String) -> Maybe<&2, M.Point>:
  do Maybe<&2, M.Point>:
    x : Nat <- Nat.read(a)
    y : Nat <- Nat.read(b)
    z : Nat <- Nat.read(c)
    return M.Point{x, y, z}

def read_query(ws: List<&2, String>) -> Maybe<&2, M.Query>:
  match ws:
    case ["E"]:
      Some{M.EmptyRoute{}}
    case ["S", a, b, c]:
      do Maybe<&2, M.Query>:
        foot : M.Point <- read_point(a, b, c)
        return M.Stand{foot}
    case Con{"R", Con{a, Con{b, Con{c, rest}}}}:
      do Maybe<&2, M.Query>:
        start : M.Point <- read_point(a, b, c)
        steps : List<&2, M.Step> <- read_steps(rest)
        return M.Route{start, steps}
    case _:
      None{}

def show(a: M.Answer) -> String:
  match a:
    case M.Clear{}:
      "-"
    case M.Blocked{leg, distance, rank, tag}:
      Nat.show(leg) ++ ":" ++ Nat.show(distance) ++ ":" ++ Nat.show(rank) ++ ":" ++ Nat.show(tag)

def replies(ws: List<&2, String>, +body: M.Body, +scene: List<&2, M.Solid>) -> Maybe<&2, List<&2, String>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      do Maybe<&2, List<&2, String>>:
        q : M.Query <- read_query(String.split(w, ':'))
        rest : List<&2, String> <- replies(t, body, scene)
        return show(M.first(body, scene, q)) <> rest

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case [label, w, h, +ss, qs]:
      do Maybe<&2, String>:
        half : Nat <- pred(Nat.read(w))
        height : Nat <- pred(Nat.read(h))
        scene : List<&2, M.Solid> <- read_solids(items(ss))
        answers : List<&2, String> <- replies(String.split(qs, ','), M.Body{half, height}, scene)
        return label ++ " " ++ String.join(answers, ",")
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
      IO.die(Unit, 2, "usage: bend contact.bend INPUT [INPUT ...]")

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    run_args(args)
