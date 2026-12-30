import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Runs the model on the histories in a file and prints its answers, for the Rust test that does the
# same in the real editor. A line is the whole story of one map: its name, what is on it at first, and
# the steps. The program prints `LINE = ANSWER`. A malformed line stops it with exit 2.
#
# The first word is the map, such as `M,N24.29.9,F1.20.20.170,S1.21.20.170.1.0`. N has the highest
# number that a floor, a side and a portal ever got. Every other item is a thing, with its fields in
# the order of subject.bend:
#
#   F  a floor      S  a side      P  a portal      J  a Step or Ramp      B  the Start
#   H  something of a floor        A  something of no floor. For the side of a line, 1 is west
#
# Then each step:
#
#   E,X.Z.H,X.Z.H.WEST            erase these floors and sides
#   P,H.FINISH.MOVES,X.Z          paint floors in these cells at H
#   W,SORT,X.Z.H.WEST             draw these sides
#   J,FINISH,ONE.OTHER            the finish of these pairs
#   B,FLOOR   F,FACING   T,KIND.NUMBER.STATE   the Start on a floor, its facing, a setting
#   C,...                         a paste: X.Z.H a floor, X.Z.H.WEST.SORT a side, from X.Z.H to X.Z.H
#                                 a portal, and with FINISH after that a Step or Ramp
#   U  D                          Undo, Redo
#   S                             the project is saved. That is no step for the model
#   X                             the project is closed and opened again. What was done since S never
#                                 happened
#
# The answer has one word for each, with what is different on the map since the one before:
#
#   +F1.20.20.210     this is there now. It replaces what had the same letter and number, the same two
#                     floors (J), or the same kind, number and floor (H)
#   -F1               that isn't there any more
#   #93               so many things are there now, when it isn't the same as before
#   !                 the map isn't in order, by the words of the third law
#   .                 nothing is different

type Token is Data:
  Does{step: M.Step}
  Saved{}
  Closed{}

# READING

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

def number_lists(words: List<&2, String>) -> Maybe<&2, List<&2, List<&2, Nat>>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(List<&2, Nat>, numbers(String.split(word, '.')), number_lists(rest))

def is_west(west: Nat) -> Bool:
  Nat.is_eq(west, 1n)

def thing(fields: List<&2, Nat>, letter: Char) -> Maybe<&2, M.Thing>:
  match fields letter:
    case [n, x, z, h] 'F':
      Some{M.Floor{n, M.Place{x, z, h}}}
    case [n, x, z, h, west, sort] 'S':
      Some{M.Side{n, M.Line{x, z, h, is_west(west)}, sort}}
    case [n, from, to] 'P':
      Some{M.Portal{n, from, to}}
    case [one, other, sort] 'J':
      Some{M.Finish{one, other, sort}}
    case [floor, facing] 'B':
      Some{M.Start{floor, facing}}
    case [kind, n, floor, state] 'H':
      Some{M.Hung{kind, n, floor, state}}
    case [kind, n, state] 'A':
      Some{M.Alone{kind, n, state}}
    case _ _:
      None{}

def read_thing(letter: Char, fields: Maybe<&2, List<&2, Nat>>) -> Maybe<&2, M.Thing>:
  match fields:
    case None{}:
      None{}
    case Some{fields}:
      thing(fields, letter)

def read_things(words: List<&2, String>) -> Maybe<&2, List<&2, M.Thing>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{SCon{letter, fields}, rest}:
      reads(M.Thing, read_thing(letter, numbers(String.split(fields, '.'))), read_things(rest))
    case _:
      None{}

def map(last: Maybe<&2, List<&2, Nat>>, things: Maybe<&2, List<&2, M.Thing>>) -> Maybe<&2, M.Version>:
  match last things:
    case Some{[floors, sides, portals]} Some{things}:
      Some{M.Version{things, floors, sides, portals}}
    case _ _:
      None{}

def read_map(word: List<&2, String>) -> Maybe<&2, M.Version>:
  match word:
    case Con{"M", Con{SCon{'N', last}, things}}:
      map(numbers(String.split(last, '.')), read_things(things))
    case _:
      None{}

def erase(items: List<&2, List<&2, Nat>>, floors: List<&2, M.Place>, sides: List<&2, M.Line>) -> Maybe<&2, M.Request>:
  match items:
    case Nil{}:
      Some{M.Erase{floors, sides}}
    case Con{[x, z, h], rest}:
      erase(rest, M.Place{x, z, h} <> floors, sides)
    case Con{[x, z, h, west], rest}:
      erase(rest, floors, M.Line{x, z, h, is_west(west)} <> sides)
    case _:
      None{}

def cells(items: List<&2, List<&2, Nat>>) -> Maybe<&2, List<&2, M.Cell>>:
  match items:
    case Nil{}:
      Some{Nil{}}
    case Con{[x, z], rest}:
      reads(M.Cell, Some{M.Cell{x, z}}, cells(rest))
    case _:
      None{}

def lines(items: List<&2, List<&2, Nat>>) -> Maybe<&2, List<&2, M.Line>>:
  match items:
    case Nil{}:
      Some{Nil{}}
    case Con{[x, z, h, west], rest}:
      reads(M.Line, Some{M.Line{x, z, h, is_west(west)}}, lines(rest))
    case _:
      None{}

def ties(items: List<&2, List<&2, Nat>>) -> Maybe<&2, List<&2, M.Tie>>:
  match items:
    case Nil{}:
      Some{Nil{}}
    case Con{[one, other], rest}:
      reads(M.Tie, Some{M.Tie{one, other}}, ties(rest))
    case _:
      None{}

def paste.with(item: List<&2, Nat>, rest: Maybe<&2, M.Request>) -> Maybe<&2, M.Request>:
  match item rest:
    case [x, z, h] Some{M.Paste{floors, sides, finishes, portals}}:
      Some{M.Paste{M.Place{x, z, h} <> floors, sides, finishes, portals}}
    case [x, z, h, west, sort] Some{M.Paste{floors, sides, finishes, portals}}:
      Some{M.Paste{floors, M.Drawn{M.Line{x, z, h, is_west(west)}, sort} <> sides, finishes, portals}}
    case [x, z, h, y, w, i] Some{M.Paste{floors, sides, finishes, portals}}:
      Some{M.Paste{floors, sides, finishes, M.Way{M.Place{x, z, h}, M.Place{y, w, i}, 0n} <> portals}}
    case [x, z, h, y, w, i, sort] Some{M.Paste{floors, sides, finishes, portals}}:
      Some{M.Paste{floors, sides, M.Way{M.Place{x, z, h}, M.Place{y, w, i}, sort} <> finishes, portals}}
    case _ _:
      None{}

# The numbers of new things go by the order in the request, so it stays.
def paste(items: List<&2, List<&2, Nat>>) -> Maybe<&2, M.Request>:
  match items:
    case Nil{}:
      Some{M.Paste{Nil{}, Nil{}, Nil{}, Nil{}}}
    case Con{item, rest}:
      paste.with(item, paste(rest))

def request(items: List<&2, List<&2, Nat>>, letter: String) -> Maybe<&2, M.Request>:
  match items letter:
    case items "E":
      erase(items, Nil{}, Nil{})
    case Con{[height, finish, moves], items} "P":
      do Maybe<&2, M.Request>:
        cells : List<&2, M.Cell> <- cells(items)
        return M.Paint{cells, height, finish, is_west(moves)}
    case Con{[sort], items} "W":
      do Maybe<&2, M.Request>:
        lines : List<&2, M.Line> <- lines(items)
        return M.Draw{lines, sort}
    case Con{[finish], items} "J":
      do Maybe<&2, M.Request>:
        ties : List<&2, M.Tie> <- ties(items)
        return M.Connect{ties, finish}
    case [[floor]] "B":
      Some{M.Begin{floor}}
    case [[facing]] "F":
      Some{M.Face{facing}}
    case [[kind, n, state]] "T":
      Some{M.Set{kind, n, state}}
    case items "C":
      paste(items)
    case _ _:
      None{}

def change(letter: String, items: Maybe<&2, List<&2, List<&2, Nat>>>) -> Maybe<&2, Token>:
  match items:
    case None{}:
      None{}
    case Some{items}:
      do Maybe<&2, Token>:
        request : M.Request <- request(items, letter)
        return Does{M.Change{request}}

def read_word(word: List<&2, String>) -> Maybe<&2, Token>:
  match word:
    case ["U"]:
      Some{Does{M.Undo{}}}
    case ["D"]:
      Some{Does{M.Redo{}}}
    case ["S"]:
      Some{Saved{}}
    case ["X"]:
      Some{Closed{}}
    case Con{letter, items}:
      change(letter, number_lists(items))
    case Nil{}:
      None{}

def read_words(words: List<&2, String>) -> Maybe<&2, List<&2, Token>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(Token, read_word(String.split(word, ',')), read_words(rest))

# WHAT IS DIFFERENT

# Whether this has the same letter and number as that, or the same floors.
def replaces(a: M.Thing, b: M.Thing) -> Bool:
  match a b:
    case M.Floor{n, _} M.Floor{m, _}:
      Nat.is_eq(n, m)
    case M.Side{n, _, _} M.Side{m, _, _}:
      Nat.is_eq(n, m)
    case M.Portal{n, _, _} M.Portal{m, _, _}:
      Nat.is_eq(n, m)
    case M.Finish{a, b, _} M.Finish{c, d, _}:
      Bool.and(Nat.is_eq(a, c), Nat.is_eq(b, d))
    case M.Start{_, _} M.Start{_, _}:
      True{}
    case M.Hung{k, n, f, _} M.Hung{l, m, g, _}:
      Bool.and(Nat.is_eq(k, l), Bool.and(Nat.is_eq(n, m), Nat.is_eq(f, g)))
    case M.Alone{k, n, _} M.Alone{l, m, _}:
      Bool.and(Nat.is_eq(k, l), Nat.is_eq(n, m))
    case _ _:
      False{}

def has_one_like(things: List<&2, M.Thing>, +thing: M.Thing) -> Bool:
  match things:
    case Nil{}:
      False{}
    case Con{first, rest}:
      Bool.or(replaces(first, thing), has_one_like(rest, thing))

def unless(no: Bool, +word: String, rest: List<&2, String>) -> List<&2, String>:
  match no:
    case True{}:
      rest
    case False{}:
      word <> rest

def dots(numbers: List<&2, Nat>) -> String:
  match numbers:
    case Nil{}:
      ""
    case [last]:
      Nat.show(last)
    case Con{number, rest}:
      Nat.show(number) ++ "." ++ dots(rest)

def one_or_none(b: Bool) -> Nat:
  Bool.pick(Nat, b, 1n, 0n)

def show(thing: M.Thing) -> String:
  match thing:
    case M.Floor{n, M.Place{x, z, h}}:
      "F" ++ dots([n, x, z, h])
    case M.Side{n, M.Line{x, z, h, west}, sort}:
      "S" ++ dots([n, x, z, h, one_or_none(west), sort])
    case M.Portal{n, from, to}:
      "P" ++ dots([n, from, to])
    case M.Finish{one, other, sort}:
      "J" ++ dots([one, other, sort])
    case M.Start{floor, facing}:
      "B" ++ dots([floor, facing])
    case M.Hung{kind, n, floor, state}:
      "H" ++ dots([kind, n, floor, state])
    case M.Alone{kind, n, state}:
      "A" ++ dots([kind, n, state])

def name(thing: M.Thing) -> String:
  match thing:
    case M.Floor{n, _}:
      "F" ++ dots([n])
    case M.Side{n, _, _}:
      "S" ++ dots([n])
    case M.Portal{n, _, _}:
      "P" ++ dots([n])
    case M.Finish{one, other, _}:
      "J" ++ dots([one, other])
    case M.Start{_, _}:
      "B"
    case M.Hung{kind, n, floor, _}:
      "H" ++ dots([kind, n, floor])
    case M.Alone{kind, n, _}:
      "A" ++ dots([kind, n])

def came(now: List<&2, M.Thing>, +before: List<&2, M.Thing>) -> List<&2, String>:
  match now:
    case Nil{}:
      Nil{}
    case Con{+thing, rest}:
      unless(L.there(before, thing), "+" ++ show(thing), came(rest, before))

def went(before: List<&2, M.Thing>, +now: List<&2, M.Thing>, more: List<&2, String>) -> List<&2, String>:
  match before:
    case Nil{}:
      more
    case Con{+thing, rest}:
      unless(has_one_like(now, thing), "-" ++ name(thing), went(rest, now, more))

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

def difference(+before: List<&2, M.Thing>, +now: List<&2, M.Thing>) -> String:
  +count = List.length(&2, M.Thing, now)
  show_word(went(before, now, List.append(&2, String, came(now, before),
    unless(Nat.is_eq(List.length(&2, M.Thing, before), count), "#" ++ Nat.show(count), unless(L.in_order(now), "!", Nil{})))))

# RUNNING

# One step after the other. `saved` is the map as it was saved last. This is M.run of the steps that
# count, as the two checks below say.
def play(words: List<&2, Token>, +now: M.Sheet, +saved: M.Sheet) -> List<&2, String>:
  match words:
    case Nil{}:
      Nil{}
    case Con{Does{step}, rest}:
      +after = M.step(now, step)
      difference(M.on_map(now), M.on_map(after)) <> play(rest, after, saved)
    case Con{Saved{}, rest}:
      "." <> play(rest, now, now)
    case Con{Closed{}, rest}:
      +after = M.step(saved, M.Reopen{})
      difference(M.on_map(now), M.on_map(after)) <> play(rest, after, after)

def one_more(-start: M.Version, -history: List<&2, M.Step>, -step: M.Step) -> {M.run(start, step <> history) == M.step(M.run(start, history), step) : M.Sheet}:
  {==}

def closed(-start: M.Version, -history_when_saved: List<&2, M.Step>) -> {M.run(start, M.Reopen{} <> history_when_saved) == M.step(M.run(start, history_when_saved), M.Reopen{}) : M.Sheet}:
  {==}

def told(start: Maybe<&2, M.Version>, words: Maybe<&2, List<&2, Token>>) -> Maybe<&2, String>:
  match start words:
    case Some{+start} Some{words}:
      Some{join(difference(Nil{}, M.things(start)) <> play(words, M.run(start, Nil{}), M.run(start, Nil{})), " ")}
    case _ _:
      None{}

def answer(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{_, Con{map, steps}}:
      told(read_map(String.split(map, ',')), read_words(steps))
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
