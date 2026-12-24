import Base
import ./subject.bend as S

# Runs the model on the walks in a file, for tests/ordinary_highest_support.rs.
# `WIDTH BACKS PIECES` prints `WIDTH BACKS PIECES = HEIGHTS`, one height for each back
# edge, `-` for no floor. A piece is `R:LOW:LENGTH:FOOT:SLOPE`, or `F:...` when falling.
# A malformed line stops with exit 2.

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def read_nats(ws: List<&2, String>) -> Maybe<&2, List<&2, Nat>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(Nat, Nat.read(w), read_nats(t))

def read_patch(ws: List<&2, String>) -> Maybe<&2, S.Patch>:
  match ws:
    case ["R", a, b, c, d]:
      do Maybe<&2, S.Patch>:
        low : Nat <- Nat.read(a)
        length : Nat <- Nat.read(b)
        foot : Nat <- Nat.read(c)
        slope : Nat <- Nat.read(d)
        return S.Rising{low, length, foot, slope}
    case ["F", a, b, c, d]:
      do Maybe<&2, S.Patch>:
        low : Nat <- Nat.read(a)
        length : Nat <- Nat.read(b)
        foot : Nat <- Nat.read(c)
        slope : Nat <- Nat.read(d)
        return S.Falling{low, length, foot, slope}
    case _:
      None{}

def read_patches(ws: List<&2, String>) -> Maybe<&2, List<&2, S.Patch>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(S.Patch, read_patch(String.split(w, ':')), read_patches(t))

def show(y: Maybe<&2, Nat>) -> String:
  match y:
    case None{}:
      "-"
    case Some{h}:
      Nat.show(h)

def heights(+patches: List<&2, S.Patch>, +width: Nat, backs: List<&2, Nat>) -> List<&2, String>:
  match backs:
    case Nil{}:
      Nil{}
    case Con{back, t}:
      show(S.body_base(patches, back, width)) <> heights(patches, width, t)

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case [w, bs, ps]:
      do Maybe<&2, String>:
        width : Nat <- Nat.read(w)
        backs : List<&2, Nat> <- read_nats(String.split(bs, ','))
        patches : List<&2, S.Patch> <- read_patches(String.split(ps, ','))
        return String.join(heights(patches, width, backs), ",")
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
      Done{line ++ " = " ++ a ++ "\n" ++ out}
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
      IO.die(Unit, 2, "usage: bend answers.bend INPUT [INPUT ...]")

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    run_args(args)
