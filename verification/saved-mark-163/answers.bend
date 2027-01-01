import Base
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as P

# Runs the model on the histories in a file and prints its answers, for the Rust test that does the
# same in the real editor. A line is a history: its name, the maps that the project begins with, and
# then what the user did, such as `n1 0.0.0,x C.0.1.4 N.0.7 S.1 D.0+O.1`. The program prints
# `LINE = ANSWERS`. A malformed line stops it with exit 2.
#
# A map is `name.content.used`, or `x` where one was deleted. The project begins in folder 0.
#
#   O.0        map 0 is opened              A.7      a new map with name 7
#   C.0.12.3   a change of map 0: now it has content 12, and used 3 new numbers
#   U.0.11     Undo or Redo on map 0: now it has content 11
#   N.0.7      map 0 gets name 7            S.1      a save that works. S.0 fails
#   D.0        map 0 is deleted             V.4.1    Save As to folder 4 works. V.4.0 fails
#   F          the editor does nothing, because it refuses, or because there is nothing to do
#
# Steps with a + between them are one move of the user, such as deleting the open map.
#
# There is one answer for the beginning, and then one for each move: `U/0/0.0.0/0.12.3` is the mark
# (U unsaved, S saved), the project's folder, what the file there has, and everything in the project.
# A = is the same as in the answer before.

# READING

def reads(-A: Data, first: Maybe<&2, A>, rest: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match first rest:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def read_map(parts: List<&2, String>) -> Maybe<&2, M.Sheet>:
  match parts:
    case ["x"]:
      Some{M.Gone{}}
    case [name, content, used]:
      do Maybe<&2, M.Sheet>:
        name : Nat <- Nat.read(name)
        content : Nat <- Nat.read(content)
        used : Nat <- Nat.read(used)
        return M.Sheet{name, content, used}
    case _:
      None{}

def read_maps(words: List<&2, String>) -> Maybe<&2, List<&2, M.Sheet>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(M.Sheet, read_map(String.split(word, '.')), read_maps(rest))

def works(word: String) -> Maybe<&2, Bool>:
  match word:
    case "1":
      Some{True{}}
    case "0":
      Some{False{}}
    case _:
      None{}

def on(map: String, act: Maybe<&2, M.Act>) -> Maybe<&2, M.Step>:
  do Maybe<&2, M.Step>:
    map : Nat <- Nat.read(map)
    act : M.Act <- act
    return M.On{map, act}

def read_step(parts: List<&2, String>) -> Maybe<&2, M.Step>:
  match parts:
    case ["O", map]:
      on(map, Some{M.Open{}})
    case ["C", map, content, numbers]:
      on(map, do Maybe<&2, M.Act>:
        content : Nat <- Nat.read(content)
        numbers : Nat <- Nat.read(numbers)
        return M.Change{content, numbers})
    case ["U", map, content]:
      on(map, do Maybe<&2, M.Act>:
        content : Nat <- Nat.read(content)
        return M.Undo{content})
    case ["N", map, name]:
      on(map, do Maybe<&2, M.Act>:
        name : Nat <- Nat.read(name)
        return M.Rename{name})
    case ["D", map]:
      on(map, Some{M.Delete{}})
    case ["A", name]:
      do Maybe<&2, M.Step>:
        name : Nat <- Nat.read(name)
        return M.Add{name}
    case ["S", works_]:
      do Maybe<&2, M.Step>:
        works_ : Bool <- works(works_)
        return M.Save{works_}
    case ["V", folder, works_]:
      do Maybe<&2, M.Step>:
        folder : Nat <- Nat.read(folder)
        works_ : Bool <- works(works_)
        return M.SaveAs{folder, works_}
    case ["F"]:
      Some{M.Refused{}}
    case _:
      None{}

def read_move(words: List<&2, String>) -> Maybe<&2, List<&2, M.Step>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(M.Step, read_step(String.split(word, '.')), read_move(rest))

def read_moves(words: List<&2, String>) -> Maybe<&2, List<&2, List<&2, M.Step>>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{word, rest}:
      reads(List<&2, M.Step>, read_move(String.split(word, '+')), read_moves(rest))

# RUNNING. One step after the other, and not each history from its beginning.

type Now is Data:
  Now{world: M.World, folder: Nat, project: List<&2, M.Sheet>}

def begin(+start: List<&2, M.Sheet>) -> Now:
  Now{M.run(start, 0n, Nil{}), L.folder(0n, Nil{}), L.project(start, Nil{})}

def go(steps: List<&2, M.Step>, now: Now) -> Now:
  match steps now:
    case Nil{} now:
      now
    case Con{+step, rest} Now{world, folder, project}:
      go(rest, Now{M.step(world, step), L.folder(folder, [step]), L.project(project, [step])})

# These are the model and the words of the laws, for the whole history.
def same_run(-start: List<&2, M.Sheet>, -home: Nat, -before: List<&2, M.Step>, -step: M.Step) ->
    {M.run(start, home, step <> before) == M.step(M.run(start, home, before), step) : M.World}:
  {==}

def same_folder(-home: Nat, -before: List<&2, M.Step>, step: M.Step) -> {L.folder(home, step <> before) == L.folder(L.folder(home, before), [step]) : Nat}:
  match step:
    case M.On{_, _}:
      {==}
    case M.Add{_}:
      {==}
    case M.Refused{}:
      {==}
    case M.Save{_}:
      {==}
    case M.SaveAs{_, True{}}:
      {==}
    case M.SaveAs{_, False{}}:
      {==}

def same_project(-start: List<&2, M.Sheet>, -before: List<&2, M.Step>, step: M.Step) ->
    {L.project(start, step <> before) == L.project(L.project(start, before), [step]) : List<&2, M.Sheet>}:
  match step:
    case M.On{_, _}:
      {==}
    case M.Add{_}:
      {==}
    case M.Refused{}:
      {==}
    case M.Save{_}:
      {==}
    case M.SaveAs{_, _}:
      {==}

# SHOWING

def show_map(map: M.Sheet) -> String:
  match map:
    case M.Sheet{name, content, used}:
      Nat.show(name) ++ "." ++ Nat.show(content) ++ "." ++ Nat.show(used)
    case M.Gone{}:
      "x"

def show_maps(maps: List<&2, M.Sheet>) -> List<&2, String>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{map, rest}:
      show_map(map) <> show_maps(rest)

def show_file(file: Maybe<&2, List<&2, M.Sheet>>) -> String:
  match file:
    case Some{maps}:
      String.join(show_maps(maps), ",")
    case None{}:
      "none"

def show_mark(mark: Bool) -> String:
  match mark:
    case True{}:
      "U"
    case False{}:
      "S"

def as_before(before: String, +now: String) -> String:
  Bool.pick(String, String.eq(before, now), "=", now)

def file_now(now: Now) -> String:
  match now:
    case Now{world, folder, _}:
      show_file(M.file(world, folder))

def project_now(now: Now) -> String:
  match now:
    case Now{_, _, project}:
      String.join(show_maps(project), ",")

def mark_and_folder(now: Now) -> String:
  match now:
    case Now{world, folder, _}:
      show_mark(M.mark(world)) ++ "/" ++ Nat.show(folder)

def show(+now: Now, file: String, project: String) -> String:
  mark_and_folder(now) ++ "/" ++ as_before(file, file_now(now)) ++ "/" ++ as_before(project, project_now(now))

# `file` and `project` are what the answer before showed.
def play(moves: List<&2, List<&2, M.Step>>, +now: Now, file: String, project: String) -> List<&2, String>:
  match moves:
    case Nil{}:
      [show(now, file, project)]
    case Con{move, rest}:
      show(now, file, project) <> play(rest, go(move, now), file_now(now), project_now(now))

def answer(line: List<&2, String>) -> Maybe<&2, String>:
  match line:
    case Con{_, Con{start, moves}}:
      do Maybe<&2, String>:
        +start : List<&2, M.Sheet> <- read_maps(String.split(start, ','))
        moves : List<&2, List<&2, M.Step>> <- read_moves(moves)
        return String.join(play(moves, begin(start), "", ""), " ")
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
