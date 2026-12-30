import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P
import ./quick.bend as Q

# Runs the model on the histories in a file and prints its answers, for the Rust test that does the
# same in the real editor. A line is the whole story of one map: its name and then its steps, such as
# `a1 C,+0.1:9 U C,-0.2,=0.3,+0.10 S X`. The program prints `LINE = ANSWER`. A malformed line stops it
# with exit 2.
#
#   C        a change, with these edits one after the other:
#     +0.1:9   new things of kind 0 with the numbers 1 to 9. Their mark, and their state, is the
#              number of this step. The first one is 1
#     =0.3     number 3 of kind 0 changes. Its state is now the number of this step
#     -0.2     number 2 of kind 0 goes
#   U  D     Undo, Redo
#   S        the project is saved. That is no step for the model
#   X        the project is closed and opened again. What was done since S never happened
#
# The answer has one word for each step, with what is different on the map since the step before:
#
#     +0.1:9@1/4   these are there, with mark 1 and in state 4. @4 is short for @4/4
#     -0.2         that one isn't there any more
#     >0.10        the next free number of kind 0 is 10 now. Each kind begins with 1
#     .            nothing

type Token is Data:
  Does{step: M.Step}
  Saved{}
  Closed{}

def reads(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

# READING

type Sign is Data:
  New{}
  Now{}
  Gone{}

def edit(sign: Sign, +step: Nat, kind: Nat, number: Nat) -> M.Edit:
  match sign:
    case New{}:
      M.Add{kind, number, step, step}
    case Now{}:
      M.Set{kind, number, step}
    case Gone{}:
      M.Remove{kind, number}

# This many edits, from this number up.
def many(count: Nat, +sign: Sign, +step: Nat, +kind: Nat, +number: Nat, rest: List<&2, M.Edit>) -> List<&2, M.Edit>:
  match count:
    case 0n:
      rest
    case 1n+count:
      edit(sign, step, kind, number) <> many(count, sign, step, kind, 1n+number, rest)

def numbers(+from: Nat, words: List<&2, String>) -> Maybe<&2, Nat>:
  match words:
    case Nil{}:
      Some{1n}
    case [last]:
      do Maybe<&2, Nat>:
        last : Nat <- Nat.read(last)
        return Nat.sub(1n+last, from)
    case _:
      None{}

def read_range(sign: Sign, +step: Nat, kind: String, range: List<&2, String>, rest: Maybe<&2, List<&2, M.Edit>>) -> Maybe<&2, List<&2, M.Edit>>:
  match range:
    case Con{from, last}:
      do Maybe<&2, List<&2, M.Edit>>:
        +kind : Nat <- Nat.read(kind)
        +from : Nat <- Nat.read(from)
        count : Nat <- numbers(from, last)
        rest : List<&2, M.Edit> <- rest
        return many(count, sign, step, kind, from, rest)
    case _:
      None{}

def read_edit(sign: Sign, +step: Nat, words: List<&2, String>, rest: Maybe<&2, List<&2, M.Edit>>) -> Maybe<&2, List<&2, M.Edit>>:
  match words:
    case [kind, range]:
      read_range(sign, step, kind, String.split(range, ':'), rest)
    case _:
      None{}

def read_edits(words: List<&2, String>, +step: Nat) -> Maybe<&2, List<&2, M.Edit>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{SCon{'+', range}, rest}:
      read_edit(New{}, step, String.split(range, '.'), read_edits(rest, step))
    case Con{SCon{'=', range}, rest}:
      read_edit(Now{}, step, String.split(range, '.'), read_edits(rest, step))
    case Con{SCon{'-', range}, rest}:
      read_edit(Gone{}, step, String.split(range, '.'), read_edits(rest, step))
    case _:
      None{}

def read_word(word: List<&2, String>, step: Nat) -> Maybe<&2, Token>:
  match word:
    case ["U"]:
      Some{Does{M.Undo{}}}
    case ["D"]:
      Some{Does{M.Redo{}}}
    case ["S"]:
      Some{Saved{}}
    case ["X"]:
      Some{Closed{}}
    case Con{"C", edits}:
      do Maybe<&2, Token>:
        edits : List<&2, M.Edit> <- read_edits(edits, step)
        return Does{M.Change{edits}}
    case _:
      None{}

def read_words(words: List<&2, String>, +step: Nat) -> Maybe<&2, List<&2, Token>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(Token, read_word(String.split(word, ','), step), read_words(rest, 1n+step))

# WHAT IS DIFFERENT. Things in a row with one kind, mark and state, and with one number after the
# other, are written as one.

type Run is Data:
  Run{kind: Nat, from: Nat, last: Nat, which: Nat, state: Nat}

def longer.if(next: Bool, +thing: Run, +first: Run, rest: List<&2, Run>) -> List<&2, Run>:
  match next thing first:
    case True{} Run{kind, from, _, which, state} Run{_, _, last, _, _}:
      Run{kind, from, last, which, state} <> rest
    case False{} thing first:
      thing <> first <> rest

def longer(+thing: Run, runs: List<&2, Run>) -> List<&2, Run>:
  match thing runs:
    case thing Nil{}:
      [thing]
    case Run{+k, +n, +m, +w, +s} Con{Run{+kind, +from, +last, +which, +state}, rest}:
      longer.if(Bool.and(M.is_it(k, 1n+m, kind, from), Bool.and(Nat.is_eq(w, which), Nat.is_eq(s, state))),
        Run{k, n, m, w, s}, Run{kind, from, last, which, state}, rest)

def is_there(things: List<&2, M.Thing>, +kind: Nat, +number: Nat, +which: Nat, +state: Nat) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{M.Thing{k, n, w, s}, rest}:
      Bool.or(Bool.and(M.is_it(k, n, kind, number), Bool.and(Nat.is_eq(w, which), Nat.is_eq(s, state))), is_there(rest, kind, number, which, state))

def also.if(there: Bool, +thing: Run, runs: List<&2, Run>) -> List<&2, Run>:
  match there:
    case True{}:
      runs
    case False{}:
      longer(thing, runs)

# What `now` has that `before` hasn't, or has otherwise.
def came(now: List<&2, M.Thing>, +before: List<&2, M.Thing>) -> List<&2, Run>:
  match now:
    case Nil{}:
      Nil{}
    case Con{M.Thing{+k, +n, +w, +s}, rest}:
      also.if(is_there(before, k, n, w, s), Run{k, n, n, w, s}, came(rest, before))

def went(before: List<&2, M.Thing>, +now: List<&2, M.Thing>) -> List<&2, Run>:
  match before:
    case Nil{}:
      Nil{}
    case Con{M.Thing{+k, +n, _, _}, rest}:
      also.if(M.has(now, k, n), Run{k, n, n, 0n, 0n}, went(rest, now))

# SHOWING

def show_range.if(one: Bool, last: Nat) -> String:
  match one:
    case True{}:
      ""
    case False{}:
      ":" ++ Nat.show(last)

def show_range(kind: Nat, +from: Nat, +last: Nat) -> String:
  Nat.show(kind) ++ "." ++ Nat.show(from) ++ show_range.if(Nat.is_eq(from, last), last)

def show_state.if(one: Bool, state: Nat) -> String:
  match one:
    case True{}:
      ""
    case False{}:
      "/" ++ Nat.show(state)

def show_came(runs: List<&2, Run>, rest: List<&2, String>) -> List<&2, String>:
  match runs:
    case Nil{}:
      rest
    case Con{Run{kind, from, last, +which, +state}, more}:
      ("+" ++ show_range(kind, from, last) ++ "@" ++ Nat.show(which) ++ show_state.if(Nat.is_eq(which, state), state)) <> show_came(more, rest)

def show_went(runs: List<&2, Run>, rest: List<&2, String>) -> List<&2, String>:
  match runs:
    case Nil{}:
      rest
    case Con{Run{kind, from, last, _, _}, more}:
      ("-" ++ show_range(kind, from, last)) <> show_went(more, rest)

def show_next.if(same: Bool, kind: Nat, number: Nat, rest: List<&2, String>) -> List<&2, String>:
  match same:
    case True{}:
      rest
    case False{}:
      (">" ++ Nat.show(kind) ++ "." ++ Nat.show(number)) <> rest

# Floors, sides, portals, Custom Surfaces and anchors.
def show_next(kinds: List<&2, Nat>, +before: M.Sheet, +now: M.Sheet) -> List<&2, String>:
  match kinds:
    case Nil{}:
      Nil{}
    case Con{+kind, rest}:
      +number = M.next(now, kind)
      show_next.if(Nat.is_eq(M.next(before, kind), number), kind, number, show_next(rest, before, now))

def join(words: List<&2, String>, +between: String) -> String:
  match words:
    case Nil{}:
      ""
    case Con{word, Nil{}}:
      word
    case Con{word, rest}:
      word ++ between ++ join(rest, between)

def show_word(words: List<&2, String>) -> String:
  match words:
    case Nil{}:
      "."
    case words:
      join(words, ",")

def show_step(+before: M.Sheet, +now: M.Sheet) -> String:
  show_word(show_went(went(M.on(before), M.on(now)), show_came(came(M.on(now), M.on(before)), show_next([0n, 1n, 2n, 3n, 4n], before, now))))

# RUNNING

# One step after the other. `saved` is the map as it was saved last. This is Q.run of the steps that
# count, as the first two checks say, and that has the same things and next numbers as M.run, the
# model that the laws are about.
def play(words: List<&2, Token>, +now: M.Sheet, +saved: M.Sheet) -> List<&2, String>:
  match words:
    case Nil{}:
      Nil{}
    case Con{Does{step}, rest}:
      +after = Q.step(now, step)
      show_step(now, after) <> play(rest, after, saved)
    case Con{Saved{}, rest}:
      "." <> play(rest, now, now)
    case Con{Closed{}, rest}:
      +after = Q.step(saved, M.Reopen{})
      show_step(now, after) <> play(rest, after, after)

def one_more(-history: List<&2, M.Step>, -step: M.Step) -> {Q.run(step <> history) == Q.step(Q.run(history), step) : M.Sheet}:
  {==}

def closed(-history_when_saved: List<&2, M.Step>) -> {Q.run(M.Reopen{} <> history_when_saved) == Q.step(Q.run(history_when_saved), M.Reopen{}) : M.Sheet}:
  {==}

def same_answers(+history: List<&2, M.Step>, +kind: Nat) ->
    {M.on(Q.run(history)) == M.on(M.run(history)) : List<&2, M.Thing>} & {M.next(Q.run(history), kind) == M.next(M.run(history), kind) : Nat}:
  Q.same_answers(history, kind)

def answer(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{_, steps}:
      do Maybe<&2, String>:
        words : List<&2, Token> <- read_words(steps, 1n)
        return join(play(words, Q.run(Nil{}), Q.run(Nil{})), " ")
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
