import Base
import ./subject.bend as M
import ./proof.bend as P

# Runs the model on the histories in a file and prints its answers, for the Rust tests that
# replay them on real folders. A line is a starting arrangement and moves; the program prints
# `LINE = OUTCOMES DISK`. A malformed line stops it with exit 2. Editors are a, b and c.
#
#   a.O.1       opens the project at place 1          a.S.21    changes it to work 21 and saves
#   a.A.1.21    the same with Save As to place 1      a.W.1     makes a new project at place 1
#   a.A.3       the same as a.A.3.21, but without a change
#   a.Y  a.N    answers the question                  a.X       crashes
#   R.1.p.30    an outside program puts a new file at place 1: a project (p), one that can't
#               be read (d), or one from an earlier version (o)
#   I.1.p.30    the same, but rewrites the file in place
#   D.1  U.1    deletes the file at place 1, or takes its folder away
#   V.1         puts the file at place 1, if any, in a new folder that takes the old one's place
#   T           swaps the folders at places 1 and 2
#
# `a.S.21/r/b.S.22+D.1` runs the later moves inside the save, before the step that the letter
# names: l the first look, c the copy and the new file, s the second look, r the rename, and
# w the message after it. More of them can follow in that order: `a.S.21/c/T/s/T`.
#
# Outcomes: - nothing, o21 opened with work 21, s saved, x21 stopped with work 21 on the screen (x
# where no project is open), g gone, ?p30:21 or ?d30:21 asks about that file, ?0:21 asks about an
# empty place. Those of the later moves come in brackets. The disk lists places 1 to 3: _ no
# folder, 0 no file, or the file, then + and its copies. After | comes the work on the screens of
# a, b and c, or - where no project is open.

type Move is Data:
  Opens{e: Nat, place: Nat}
  Saves{e: Nat, work: Nat}
  SavesAs{e: Nat, place: Nat, work: Nat}
  SavesSame{e: Nat, place: Nat}
  Makes{e: Nat, place: Nat}
  Says{e: Nat, yes: Bool}
  Dies{e: Nat}
  Puts{place: Nat, content: M.Content, in_place: Bool}
  Deletes{place: Nat}
  Takes{place: Nat}
  Rehouses{place: Nat}
  Swaps{}

type Now is Data:
  Now{world: M.World, said: String}

# What the save of an editor does next.
def stage(ed: M.Editor) -> Nat:
  match ed:
    case M.Editor{_, M.Checking{_, _}}:
      1n
    case M.Editor{_, M.Staging{_, _}}:
      2n
    case M.Editor{_, M.Rechecking{_, _}}:
      3n
    case M.Editor{_, M.Renaming{_, _}}:
      4n
    case _:
      0n

def show_content(content: M.Content) -> String:
  match content:
    case M.Project{n}:
      "p" ++ Nat.show(n)
    case M.Damaged{n}:
      "d" ++ Nat.show(n)
    case M.Barred{n}:
      "o" ++ Nat.show(n)

def show_file(file: Maybe<&2, M.Manifest>) -> String:
  match file:
    case None{}:
      "0"
    case Some{M.Manifest{_, content}}:
      show_content(content)

def show_version(version: Maybe<&2, M.Version>) -> String:
  match version:
    case None{}:
      "0"
    case Some{M.Version{_, M.Manifest{_, content}}}:
      show_content(content)

def show_work(version: M.Version) -> String:
  match version:
    case M.Version{_, M.Manifest{_, M.Project{n}}}:
      Nat.show(n)
    case _:
      "?"

# The work on the screen of an editor.
def works.held(open: Maybe<&2, M.Held>, none: String) -> String:
  match open:
    case Some{M.Held{_, _, M.Project{n}}}:
      Nat.show(n)
    case Some{_}:
      "?"
    case None{}:
      none

def works(ed: M.Editor, none: String) -> String:
  match ed:
    case M.Editor{open, _}:
      works.held(open, none)

def show_screen(screen: M.Screen, ed: M.Editor) -> String:
  match screen:
    case M.Same{}:
      "-"
    case M.Editing{_}:
      "-"
    case M.Opened{_, version}:
      "o" ++ show_work(version)
    case M.Asks{_, found}:
      "?" ++ show_version(found) ++ ":" ++ works(ed, "")
    case M.Saving{}:
      "~"
    case M.Saved{_, _}:
      "s"
    case M.Stopped{}:
      "x" ++ works(ed, "")
    case M.Gone{}:
      "g"

# Goes on while the editor says that it is saving. Every save ends well within `fuel` steps.
def finish(fuel: Nat, w: M.World, +e: Nat, +id: Nat, screen: M.Screen) -> Now:
  match fuel screen:
    case 1n+more M.Saving{}:
      +w = w
      finish(more, M.after(w, M.Go{e, id}), e, id, M.shown(w, M.Go{e, id}))
    case _ +screen:
      +w = w
      Now{w, show_screen(screen, M.editor(w, e))}

def alone(+w: M.World, +e: Nat, +id: Nat, +step: M.Step) -> Now:
  finish(20n, M.after(w, step), e, id, M.shown(w, step))

def edited(+w: M.World, e: Nat, work: Nat) -> M.World:
  M.after(w, M.Choose{e, M.Edit{work}})

def number(file: Maybe<&2, M.Manifest>, in_place: Bool, id: Nat) -> Nat:
  match file in_place:
    case Some{M.Manifest{old, _}} True{}:
      old
    case _ _:
      id

def write(+w: M.World, place: Maybe<&2, Nat>, content: M.Content, in_place: Bool, id: Nat) -> M.World:
  match place:
    case None{}:
      w
    case Some{+f}:
      M.after(w, M.Rewrite{f, Some{M.Manifest{number(M.file_of(M.folder(w, f)), in_place, id), content}}})

def delete(+w: M.World, place: Maybe<&2, Nat>) -> M.World:
  match place:
    case None{}:
      w
    case Some{+f}:
      M.after(w, M.Rewrite{f, None{}})

def rehouse.at(+w: M.World, +path: Nat, +f: Nat, +new: Nat, file: Maybe<&2, M.Manifest>) -> M.World:
  match file:
    case None{}:
      w
    case Some{file}:
      M.after(M.after(M.after(w, M.Repoint{path, Some{new}}), M.Rewrite{new, Some{file}}), M.Rewrite{f, None{}})

def rehouse(+w: M.World, +path: Nat, place: Maybe<&2, Nat>) -> M.World:
  match place:
    case None{}:
      w
    case Some{+f}:
      rehouse.at(w, path, f, M.unused(w), M.file_of(M.folder(w, f)))

def swap(+w: M.World) -> M.World:
  M.after(M.after(w, M.Repoint{1n, M.at(w, 2n)}), M.Repoint{2n, M.at(w, 1n)})

def answer(yes: Bool) -> M.Button:
  match yes:
    case True{}:
      M.Yes{}
    case False{}:
      M.No{}

# One move with nothing inside. A file that it makes gets number `id`.
def move(+w: M.World, +id: Nat, it: Move) -> Now:
  match it:
    case Opens{+e, place}:
      alone(w, e, id, M.Choose{e, M.Open{place}})
    case Saves{+e, work}:
      alone(edited(w, e, work), e, id, M.Choose{e, M.Save{}})
    case SavesAs{+e, place, work}:
      alone(edited(w, e, work), e, id, M.Choose{e, M.SaveAs{place}})
    case SavesSame{+e, place}:
      alone(w, e, id, M.Choose{e, M.SaveAs{place}})
    case Makes{+e, place}:
      alone(w, e, id, M.Choose{e, M.New{place}})
    case Says{+e, yes}:
      alone(w, e, id, M.Choose{e, answer(yes)})
    case Dies{+e}:
      alone(w, e, id, M.Crash{e})
    case Puts{+place, content, in_place}:
      Now{write(w, M.at(w, place), content, in_place, id), "-"}
    case Deletes{+place}:
      Now{delete(w, M.at(w, place)), "-"}
    case Takes{place}:
      Now{M.after(w, M.Repoint{place, None{}}), "-"}
    case Rehouses{+place}:
      Now{rehouse(w, place, M.at(w, place)), "-"}
    case Swaps{}:
      Now{swap(w), "-"}

def also(said: String, now: Now) -> Now:
  match said now:
    case SNil{} now:
      now
    case +said Now{w, more}:
      Now{w, said ++ "," ++ more}

def moves(its: List<&2, Move>, +id: Nat, now: Now) -> Now:
  match its now:
    case Nil{} now:
      now
    case Con{it, rest} Now{w, said}:
      moves(rest, 1n+id, also(said, move(w, id, it)))

# The button of a move that saves, by which editor and in which world.
type Start is Data:
  Start{w: M.World, e: Nat, button: M.Button}

def start(w: M.World, it: Move) -> Maybe<&2, Start>:
  match it:
    case Saves{+e, work}:
      Some{Start{edited(w, e, work), e, M.Save{}}}
    case SavesAs{+e, place, work}:
      Some{Start{edited(w, e, work), e, M.SaveAs{place}}}
    case SavesSame{e, place}:
      Some{Start{w, e, M.SaveAs{place}}}
    case Makes{e, place}:
      Some{Start{w, e, M.New{place}}}
    case Says{e, True{}}:
      Some{Start{w, e, M.Yes{}}}
    case _:
      None{}

# Moves inside a save, and the step that they come before.
type Cut is Data:
  Cut{at: Nat, inside: List<&2, Move>}

# The save goes on until it is about to take the step that the other moves come before.
type Reached is Data:
  Reached{w: M.World, screen: M.Screen, there: Bool}

def reach(fuel: Nat, there: Bool, w: M.World, +e: Nat, +id: Nat, screen: M.Screen, +at: Nat) -> Reached:
  match fuel there w screen:
    case 1n+more False{} +w M.Saving{}:
      +next = {M.after(w, M.Go{e, id}) : M.World}
      reach(more, Nat.is_eq(stage(M.editor(next, e)), at), next, e, id, M.shown(w, M.Go{e, id}), at)
    case _ +there w +screen:
      Reached{w, screen, there}

# What the editor shows after the other moves: it may have crashed in one of them.
def survives(ed: M.Editor, screen: M.Screen) -> M.Screen:
  match ed:
    case M.Editor{None{}, M.Idle{}}:
      M.Gone{}
    case _:
      screen

def add(said: String, now: Now) -> Now:
  match now:
    case Now{w, more}:
      Now{w, said ++ more}

# A save under way: the world, what the moves inside it said, and its editor's screen.
type Halfway is Data:
  Halfway{w: M.World, said: String, screen: M.Screen}

def cuts.inside(now: Now, said: String, screen: M.Screen, +e: Nat) -> Halfway:
  match now:
    case Now{+w, more}:
      Halfway{w, said ++ "[" ++ more ++ "]", survives(M.editor(w, e), screen)}

def there(reached: Reached, last: Bool) -> Bool:
  match reached last:
    case Reached{_, _, True{}} _:
      True{}
    case Reached{_, M.Saved{_, _}, _} True{}:
      True{}
    case _ _:
      False{}

def cuts.at(there: Bool, reached: Reached, said: String, +e: Nat, +id: Nat, inside: List<&2, Move>) -> Halfway:
  match there reached:
    case True{} Reached{w, screen, _}:
      cuts.inside(moves(inside, id, Now{w, ""}), said, screen, e)
    case False{} Reached{w, screen, _}:
      Halfway{w, said ++ "[]", screen}

def cuts.next(+reached: Reached, +at: Nat, said: String, +e: Nat, +id: Nat, inside: List<&2, Move>) -> Halfway:
  cuts.at(there(reached, Nat.is_eq(at, 5n)), reached, said, e, id, inside)

# Runs the save up to each cut, the moves there, and then the rest of it.
def cuts(its: List<&2, Cut>, now: Halfway, +e: Nat, +id: Nat, +next: Nat) -> Now:
  match its now:
    case Nil{} Halfway{w, said, screen}:
      add(said, finish(20n, w, e, id, screen))
    case Con{Cut{+at, inside}, rest} Halfway{w, said, screen}:
      cuts(rest, cuts.next(reach(20n, False{}, w, e, id, screen, at), at, said, e, next, inside),
        e, id, Nat.add(6n, next))

def turn(start: Maybe<&2, Start>, +id: Nat, its: List<&2, Cut>) -> Maybe<&2, Now>:
  match start:
    case None{}:
      None{}
    case Some{Start{+w, +e, +button}}:
      Some{cuts(its, Halfway{M.after(w, M.Choose{e, button}), "", M.shown(w, M.Choose{e, button})}, e, id, 1n+id)}

# Reading.

type Turn is Data:
  Turn{it: Move, cuts: List<&2, Cut>}

def read_editor(name: String) -> Maybe<&2, Nat>:
  match name:
    case "a":
      Some{1n}
    case "b":
      Some{2n}
    case "c":
      Some{3n}
    case _:
      None{}

def read_content(kind: String, n: Nat) -> Maybe<&2, M.Content>:
  match kind:
    case "p":
      Some{M.Project{n}}
    case "d":
      Some{M.Damaged{n}}
    case "o":
      Some{M.Barred{n}}
    case _:
      None{}

def read_file(place: String, kind: String, n: String, in_place: Bool) -> Maybe<&2, Move>:
  do Maybe<&2, Move>:
    p : Nat <- Nat.read(place)
    m : Nat <- Nat.read(n)
    content : M.Content <- read_content(kind, m)
    return Puts{p, content, in_place}

def read_button(name: String, rest: List<&2, String>) -> Maybe<&2, Move>:
  match rest:
    case ["O", place]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        p : Nat <- Nat.read(place)
        return Opens{e, p}
    case ["S", work]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        n : Nat <- Nat.read(work)
        return Saves{e, n}
    case ["A", place, work]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        p : Nat <- Nat.read(place)
        n : Nat <- Nat.read(work)
        return SavesAs{e, p, n}
    case ["A", place]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        p : Nat <- Nat.read(place)
        return SavesSame{e, p}
    case ["W", place]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        p : Nat <- Nat.read(place)
        return Makes{e, p}
    case ["Y"]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        return Says{e, True{}}
    case ["N"]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        return Says{e, False{}}
    case ["X"]:
      do Maybe<&2, Move>:
        e : Nat <- read_editor(name)
        return Dies{e}
    case _:
      None{}

def read_move(words: List<&2, String>) -> Maybe<&2, Move>:
  match words:
    case ["T"]:
      Some{Swaps{}}
    case ["D", place]:
      do Maybe<&2, Move>:
        p : Nat <- Nat.read(place)
        return Deletes{p}
    case ["U", place]:
      do Maybe<&2, Move>:
        p : Nat <- Nat.read(place)
        return Takes{p}
    case ["V", place]:
      do Maybe<&2, Move>:
        p : Nat <- Nat.read(place)
        return Rehouses{p}
    case ["R", place, kind, n]:
      read_file(place, kind, n, False{})
    case ["I", place, kind, n]:
      read_file(place, kind, n, True{})
    case Con{name, rest}:
      read_button(name, rest)
    case _:
      None{}

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def read_moves(words: List<&2, String>) -> Maybe<&2, List<&2, Move>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{w, rest}:
      cons(Move, read_move(String.split(w, '.')), read_moves(rest))

def read_at(letter: String) -> Maybe<&2, Nat>:
  match letter:
    case "l":
      Some{1n}
    case "c":
      Some{2n}
    case "s":
      Some{3n}
    case "r":
      Some{4n}
    case "w":
      Some{5n}
    case _:
      None{}

def read_cuts(parts: List<&2, String>) -> Maybe<&2, List<&2, Cut>>:
  match parts:
    case Nil{}:
      Some{Nil{}}
    case Con{letter, Con{inside, rest}}:
      do Maybe<&2, List<&2, Cut>>:
        at : Nat <- read_at(letter)
        its : List<&2, Move> <- read_moves(String.split(inside, '+'))
        more : List<&2, Cut> <- read_cuts(rest)
        return Cut{at, its} <> more
    case _:
      None{}

def read_turn(parts: List<&2, String>) -> Maybe<&2, Turn>:
  match parts:
    case Con{it, rest}:
      do Maybe<&2, Turn>:
        move : Move <- read_move(String.split(it, '.'))
        cuts : List<&2, Cut> <- read_cuts(rest)
        return Turn{move, cuts}
    case _:
      None{}

def read_turns(words: List<&2, String>) -> Maybe<&2, List<&2, Turn>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{w, rest}:
      cons(Turn, read_turn(String.split(w, '/')), read_turns(rest))

def before.at(now: Now) -> M.World:
  match now:
    case Now{w, _}:
      w

# Where a history begins. Places 1 and 2 have empty folders, and place 3 has none.
def before(+n: Nat, its: List<&2, Move>) -> M.World:
  before.at(moves(its, n, Now{M.run([M.Repoint{2n, Some{2n}}, M.Repoint{1n, Some{1n}}]), ""}))

def arrangement(name: String) -> Maybe<&2, M.World>:
  match name:
    case "1":
      Some{before(1n, [Puts{1n, M.Project{10n}, False{}}, Opens{1n, 1n}, Opens{2n, 1n}])}
    case "2":
      Some{before(1n, [Puts{1n, M.Project{10n}, False{}}, Puts{2n, M.Project{20n}, False{}}, Opens{1n, 1n}, Opens{2n, 2n}])}
    case "3":
      Some{before(1n, [Puts{1n, M.Project{10n}, False{}}, Puts{2n, M.Damaged{20n}, False{}}, Opens{1n, 1n}, Opens{2n, 1n}])}
    case _:
      None{}

# Running.

def one(+w: M.World, +id: Nat, it: Turn) -> Maybe<&2, Now>:
  match it:
    case Turn{it, Nil{}}:
      Some{move(w, id, it)}
    case Turn{it, cuts}:
      turn(start(w, it), id, cuts)

def then(said: String, now: Maybe<&2, Now>) -> Maybe<&2, Now>:
  match now:
    case None{}:
      None{}
    case Some{now}:
      Some{also(said, now)}

def play(turns: List<&2, Turn>, +id: Nat, now: Maybe<&2, Now>) -> Maybe<&2, Now>:
  match turns now:
    case Con{it, rest} Some{Now{w, said}}:
      play(rest, Nat.add(20n, id), then(said, one(w, id, it)))
    case _ now:
      now

def show_copies(copies: List<&2, M.Content>) -> String:
  match copies:
    case Nil{}:
      ""
    case Con{first, rest}:
      show_copies(rest) ++ "+" ++ show_content(first)

def show_folder(folder: M.Folder) -> String:
  match folder:
    case M.Folder{file, _, kept}:
      show_file(file) ++ show_copies(kept)

def show_place(+w: M.World, place: Maybe<&2, Nat>) -> String:
  match place:
    case None{}:
      "_"
    case Some{+f}:
      show_folder(M.folder(w, f))

def show_disk(+w: M.World) -> String:
  show_place(w, M.at(w, 1n)) ++ " " ++ show_place(w, M.at(w, 2n)) ++ " " ++ show_place(w, M.at(w, 3n))

def show_works(+w: M.World) -> String:
  works(M.editor(w, 1n), "-") ++ " " ++ works(M.editor(w, 2n), "-") ++ " " ++ works(M.editor(w, 3n), "-")

def show_now(now: Now) -> String:
  match now:
    case Now{+w, said}:
      said ++ " " ++ show_disk(w) ++ " | " ++ show_works(w)

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{name, rest}:
      do Maybe<&2, String>:
        w : M.World <- arrangement(name)
        turns : List<&2, Turn> <- read_turns(rest)
        now : Now <- play(turns, 100n, Some{Now{w, ""}})
        return show_now(now)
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
      answers.line(line, String.is_empty(line), query(String.split(line, ' ')), answers(rest))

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
