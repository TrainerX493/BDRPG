import Base
import ./LAWS.bend as L
import ./PROOF.bend as P

# Applies LAWS.bend's erase to graphs; see docs/FORMAL-VERIFICATION.md#rustbend-parity.
# Importing PROOF.bend makes the checker refuse to run while any law fails.
# Each input line is `LABEL X NODES LINKS`: NODES is `n,n,...` and LINKS is
# `s:d,s:d,...`, either `-` when empty. Each output line is `LABEL NODES LINKS`
# for erase(graph, X), in input order. A malformed line prints it to stderr and
# exits 2. Input past 1 MiB is ignored.

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def read_nodes(ws: List<&2, String>) -> Maybe<&2, List<&2, Nat>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(Nat, Nat.read(w), read_nodes(t))

def read_link(ws: List<&2, String>) -> Maybe<&2, L.Link>:
  match ws:
    case Con{s, Con{d, Nil{}}}:
      do Maybe<&2, L.Link>:
        a : Nat <- Nat.read(s)
        b : Nat <- Nat.read(d)
        return L.Link{a, b}
    case _:
      None{}

def read_links(ws: List<&2, String>) -> Maybe<&2, List<&2, L.Link>>:
  match ws:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(L.Link, read_link(String.split(w, ':')), read_links(t))

def items.go(+s: String, empty: Bool) -> List<&2, String>:
  match empty:
    case True{}:
      Nil{}
    case False{}:
      String.split(s, ',')

def items(+s: String) -> List<&2, String>:
  items.go(s, String.eq(s, "-"))

def show_nodes(ns: List<&2, Nat>) -> List<&2, String>:
  match ns:
    case Nil{}:
      Nil{}
    case Con{n, t}:
      Nat.show(n) <> show_nodes(t)

def show_links(ls: List<&2, L.Link>) -> List<&2, String>:
  match ls:
    case Nil{}:
      Nil{}
    case Con{L.Link{s, d}, t}:
      (Nat.show(s) ++ ":" ++ Nat.show(d)) <> show_links(t)

def field(xs: List<&2, String>) -> String:
  match xs:
    case Nil{}:
      "-"
    case Con{h, t}:
      String.join(h <> t, ",")

def show(g: L.Graph) -> String:
  match g:
    case L.Graph{ns, ls}:
      field(show_nodes(ns)) ++ " " ++ field(show_links(ls))

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{label, Con{x, Con{+ns, Con{+ls, Nil{}}}}}:
      do Maybe<&2, String>:
        id : Nat <- Nat.read(x)
        nodes : List<&2, Nat> <- read_nodes(items(ns))
        links : List<&2, L.Link> <- read_links(items(ls))
        return label ++ " " ++ show(L.erase(L.Graph{nodes, links}, id))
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
