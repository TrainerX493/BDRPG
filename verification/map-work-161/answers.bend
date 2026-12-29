import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Runs the model on the histories in a file and prints its answers, for the Rust test that does the
# same in a real Session. A line is what the maps hold as the project is opened, and then the steps:
# `10.20 O.1 E.21 U`. The program prints `LINE = ANSWER`. A malformed line stops it with exit 2.
#
#   O.1      opens map 1                     E.21  E    a change to 21, or one that is refused
#   G        a drag begins                   R.21  R    lets go, and that is what it drew
#   A.21  A  a question, and what Yes gives  Y  C       Yes; No or Escape
#   U  D     Undo, Redo
#
# The answer has one word for the start and one after each step: the open map, and what each map
# holds, with `<` if Undo would bring something back there and `>` if Redo would. After | comes the
# row of each map in the end, as the law says it: what it holds, then < and each step for Undo, then
# > and each one for Redo, nearest first. So `1:10.21< | 10 21<20`.

def reads(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def numbers(words: List<&2, String>) -> Maybe<&2, List<&2, Nat>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(Nat, Nat.read(word), numbers(rest))

def with(letter: String, n: Nat) -> Maybe<&2, M.Step>:
  match letter:
    case "O":
      Some{M.Open{n}}
    case "E":
      Some{M.Edit{Some{n}}}
    case "R":
      Some{M.Release{Some{n}}}
    case "A":
      Some{M.Ask{Some{n}}}
    case _:
      None{}

def read_step(parts: List<&2, String>) -> Maybe<&2, M.Step>:
  match parts:
    case ["E"]:
      Some{M.Edit{None{}}}
    case ["G"]:
      Some{M.Grab{}}
    case ["R"]:
      Some{M.Release{None{}}}
    case ["A"]:
      Some{M.Ask{None{}}}
    case ["Y"]:
      Some{M.Yes{}}
    case ["C"]:
      Some{M.Cancel{}}
    case ["U"]:
      Some{M.Undo{}}
    case ["D"]:
      Some{M.Redo{}}
    case [letter, n]:
      do Maybe<&2, M.Step>:
        n : Nat <- Nat.read(n)
        step : M.Step <- with(letter, n)
        return step
    case _:
      None{}

def read_steps(words: List<&2, String>) -> Maybe<&2, List<&2, M.Step>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(M.Step, read_step(String.split(word, '.')), read_steps(rest))

# Showing.

def join(words: List<&2, String>, +between: String) -> String:
  match words:
    case Nil{}:
      ""
    case Con{word, Nil{}}:
      word
    case Con{word, rest}:
      word ++ between ++ join(rest, between)

def show_all(contents: List<&2, Nat>) -> List<&2, String>:
  match contents:
    case Nil{}:
      Nil{}
    case Con{content, rest}:
      Nat.show(content) <> show_all(rest)

def mark(contents: List<&2, Nat>, sign: String) -> String:
  match contents:
    case Nil{}:
      ""
    case Con{_, _}:
      sign

def steps(contents: List<&2, Nat>, sign: String) -> String:
  match contents:
    case Nil{}:
      ""
    case contents:
      sign ++ join(show_all(contents), ".")

def show_row(row: Maybe<&2, L.Row>, whole: Bool) -> String:
  match row whole:
    case None{} _:
      "?"
    case Some{L.Row{now, undos, redos}} False{}:
      Nat.show(now) ++ mark(undos, "<") ++ mark(redos, ">")
    case Some{L.Row{now, undos, redos}} True{}:
      Nat.show(now) ++ steps(undos, "<") ++ steps(redos, ">")

def show_rows(maps: List<&2, M.Sheet>, +whole: Bool) -> List<&2, String>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{map, rest}:
      show_row(L.row.of(Some{map}), whole) <> show_rows(rest, whole)

def open_map(w: M.World) -> Nat:
  match w:
    case M.World{_, open, _, _}:
      open

def show_now(+w: M.World) -> String:
  Nat.show(open_map(w)) ++ ":" ++ join(show_rows(L.maps(w), False{}), ".")

# One step after the other. This is M.run, as the check below says.
def play(steps: List<&2, M.Step>, +w: M.World) -> String:
  match steps:
    case Nil{}:
      show_now(w) ++ " | " ++ join(show_rows(L.maps(w), True{}), " ")
    case Con{step, rest}:
      show_now(w) ++ " " ++ play(rest, M.step(w, step))

def one_more(-start: List<&2, Nat>, -history: List<&2, M.Step>, -step: M.Step) ->
    {M.run(start, step <> history) == M.step(M.run(start, history), step) : M.World}:
  {==}

def answer(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{start, rest}:
      do Maybe<&2, String>:
        start : List<&2, Nat> <- numbers(String.split(start, '.'))
        steps : List<&2, M.Step> <- read_steps(rest)
        return play(steps, M.run(start, Nil{}))
    case _:
      None{}

def answers.line(+line: String, blank: Bool, got: Maybe<&2, String>, rest: Result<&2, &2, String, String>) ->
    Result<&2, &2, String, String>:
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
      answers.line(line, String.is_empty(line), answer(String.split(line, ' ')), answers(rest))

def report(r: Result<&2, &2, String, String>) -> IO(Unit):
  match r:
    case Done{out}:
      IO.write(out)
    case Fail{line}:
      IO.die(Unit, 2, "malformed history: " ++ line)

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
