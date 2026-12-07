import Base
import ./PROOF.bend as P

# Answers deletion queries with the model in PROOF.bend; see docs/FORMAL-VERIFICATION.md.
# Each input line is `LABEL node KEY BIT` or `LABEL link KEY KEY BIT`, where KEY
# is D (Deleted) or K<n> (Kept{n}) and BIT is 0 or 1. Each output line is
# `LABEL BIT`. A malformed line prints it to stderr and exits 2. Input past 1 MiB is ignored.

def bit(b: Bool) -> String:
  match b:
    case False{}:
      "0"
    case True{}:
      "1"

def read_bit.go(zero: Bool, one: Bool) -> Maybe<&2, Bool>:
  match zero one:
    case True{} _:
      Some{False{}}
    case _ True{}:
      Some{True{}}
    case _ _:
      None{}

def read_bit(+s: String) -> Maybe<&2, Bool>:
  read_bit.go(String.eq(s, "0"), String.eq(s, "1"))

def read_key.go(+s: String, deleted: Bool, kept: Bool) -> Maybe<&2, P.Key>:
  match deleted kept:
    case True{} _:
      Some{P.Deleted{}}
    case _ True{}:
      Maybe.map(&2, Nat, P.Key, n => P.Kept{n}, Nat.read(String.drop(s, 1n)))
    case _ _:
      None{}

def read_key(+s: String) -> Maybe<&2, P.Key>:
  read_key.go(s, String.eq(s, "D"), String.starts_with(s, "K"))

def node(label: String, k: String, b: String) -> Maybe<&2, String>:
  do Maybe<&2, String>:
    key : P.Key <- read_key(k)
    was : Bool <- read_bit(b)
    return label ++ " " ++ bit(P.node_after(key, was))

def link(label: String, s: String, t: String, b: String) -> Maybe<&2, String>:
  do Maybe<&2, String>:
    src : P.Key <- read_key(s)
    dst : P.Key <- read_key(t)
    was : Bool <- read_bit(b)
    return label ++ " " ++ bit(P.link_after(src, dst, was))

def query.go(label: String, is_node: Bool, is_link: Bool, args: List<&2, String>) ->
  Maybe<&2, String>:
  match is_node is_link args:
    case True{} _ Con{k, Con{b, Nil{}}}:
      node(label, k, b)
    case _ True{} Con{s, Con{t, Con{b, Nil{}}}}:
      link(label, s, t, b)
    case _ _ _:
      None{}

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{label, Con{+kind, args}}:
      query.go(label, String.eq(kind, "node"), String.eq(kind, "link"), args)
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

def input_path(args: List<String>) -> IO(String):
  match args:
    case Con{_, Con{path, Nil{}}}:
      IO.pure(String, path)
    case _:
      IO.die(String, 2, "usage: bend deletion_parity.bend INPUT")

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

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    path : String <- input_path(args)
    file : File <- IO.try(File, File.open(path, "r"))
    read : File & Result<&1, &1, U32 & String, String> <- File.read(file, 1048576)
    respond(read)
