import Base
import ./map.bend as P
import ./subject.bend as M

# Runs the model on the painted maps in a file, for tests/ordinary_painted_maps.rs.
# `HALF BODY TALL REACH STEEP TILES WALLS FINISHES WAYS` prints the same line with
# ` = RAMPS HEIGHTS OPEN PLACES` after it. Rows go south and are split by `/`, and the tiles of
# a row go east and are split by `,`.
#   TALL      how high the body is, or `-` to look only at which tiles are joined
#   TILES     a height, with `s` in front for Smooth uphill, or `-` for no tile
#   WALLS     X:Z:E or X:Z:S, on that side of the spot
#   FINISHES  X:Z:E:R or X:Z:E:S for a painted Ramp or Step on that side, or X:Z:S:R, X:Z:S:S
#   WAYS      X:Z:SIDE:GONE:GONE..., from a tile to the next one on that side
#   RAMPS     X:Z:SIDE, from its low tile
#   HEIGHTS   the height of a player at the center of each tile
#   OPEN      for each tile's ways east, south, west and north: `o` open, `x` blocked, `j` joined
#             (when TALL is `-`), `-` no way there
#   PLACES    the heights at the GONE places of each way, or LOW^HIGH where the player is lifted
# A list with nothing in it is `-`. A malformed line stops with exit 2.

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def side(s: String) -> Maybe<&2, P.Side>:
  match s:
    case "E":
      Some{P.East{}}
    case "S":
      Some{P.South{}}
    case "W":
      Some{P.West{}}
    case "N":
      Some{P.North{}}
    case _:
      None{}

def show_side(s: P.Side) -> String:
  match s:
    case P.East{}:
      "E"
    case P.South{}:
      "S"
    case P.West{}:
      "W"
    case P.North{}:
      "N"

# ---------------- Reading a map ----------------

def tile(+s: P.Spot, smooth: Bool, h: Maybe<&2, Nat>, rest: Maybe<&2, List<&2, P.Tile>>) -> Maybe<&2, List<&2, P.Tile>>:
  match h rest:
    case Some{h} Some{tiles}:
      Some{P.Tile{s, h, smooth} <> tiles}
    case _ _:
      None{}

def read_tile(+s: P.Spot, word: String, rest: Maybe<&2, List<&2, P.Tile>>) -> Maybe<&2, List<&2, P.Tile>>:
  match word:
    case "-":
      rest
    case SCon{'s', h}:
      tile(s, True{}, Nat.read(h), rest)
    case h:
      tile(s, False{}, Nat.read(h), rest)

def read_row(words: List<&2, String>, +x: Nat, +z: Nat, rest: Maybe<&2, List<&2, P.Tile>>) -> Maybe<&2, List<&2, P.Tile>>:
  match words:
    case Nil{}:
      rest
    case Con{w, t}:
      read_tile(P.Spot{x, z}, w, read_row(t, 1n+x, z, rest))

def read_rows(rows: List<&2, String>, +z: Nat) -> Maybe<&2, List<&2, P.Tile>>:
  match rows:
    case Nil{}:
      Some{Nil{}}
    case Con{row, t}:
      read_row(String.split(row, ','), 0n, z, read_rows(t, 1n+z))

def read_line(x: String, z: String, side: String) -> Maybe<&2, P.Line>:
  match side:
    case "E":
      do Maybe<&2, P.Line>:
        x : Nat <- Nat.read(x)
        z : Nat <- Nat.read(z)
        return P.Line{P.Spot{x, z}, True{}}
    case "S":
      do Maybe<&2, P.Line>:
        x : Nat <- Nat.read(x)
        z : Nat <- Nat.read(z)
        return P.Line{P.Spot{x, z}, False{}}
    case _:
      None{}

def read_wall(words: List<&2, String>) -> Maybe<&2, P.Line>:
  match words:
    case [x, z, side]:
      read_line(x, z, side)
    case _:
      None{}

def read_walls(words: List<&2, String>) -> Maybe<&2, List<&2, P.Line>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case ["-"]:
      Some{Nil{}}
    case Con{w, t}:
      cons(P.Line, read_wall(String.split(w, ':')), read_walls(t))

def finish(at: Maybe<&2, P.Line>, ramp: Bool) -> Maybe<&2, P.Finish>:
  match at:
    case Some{at}:
      Some{P.Finish{at, ramp}}
    case None{}:
      None{}

def read_finish(words: List<&2, String>) -> Maybe<&2, P.Finish>:
  match words:
    case [x, z, side, "R"]:
      finish(read_line(x, z, side), True{})
    case [x, z, side, "S"]:
      finish(read_line(x, z, side), False{})
    case _:
      None{}

def read_finishes(words: List<&2, String>) -> Maybe<&2, List<&2, P.Finish>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case ["-"]:
      Some{Nil{}}
    case Con{w, t}:
      cons(P.Finish, read_finish(String.split(w, ':')), read_finishes(t))

def read_nats(words: List<&2, String>) -> Maybe<&2, List<&2, Nat>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(Nat, Nat.read(w), read_nats(t))

type Way is Data:
  Way{spot: P.Spot, ahead: P.Side, gone: List<&2, Nat>}

def read_way(words: List<&2, String>) -> Maybe<&2, Way>:
  match words:
    case Con{x, Con{z, Con{ahead, gone}}}:
      do Maybe<&2, Way>:
        x : Nat <- Nat.read(x)
        z : Nat <- Nat.read(z)
        ahead : P.Side <- side(ahead)
        gone : List<&2, Nat> <- read_nats(gone)
        return Way{P.Spot{x, z}, ahead, gone}
    case _:
      None{}

def read_ways(words: List<&2, String>) -> Maybe<&2, List<&2, Way>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case Con{w, t}:
      cons(Way, read_way(String.split(w, ':')), read_ways(t))

# ---------------- The answers ----------------

def show(y: Maybe<&2, Nat>) -> String:
  match y:
    case None{}:
      "-"
    case Some{h}:
      Nat.show(h)

def some_or_dash(words: List<&2, String>, sep: String) -> String:
  match words:
    case Nil{}:
      "-"
    case Con{w, t}:
      String.join(w <> t, sep)

def ramps(rs: List<&2, M.Ramp>) -> List<&2, String>:
  match rs:
    case Nil{}:
      Nil{}
    case Con{M.Ramp{P.Spot{x, z}, up}, t}:
      (Nat.show(x) ++ ":" ++ Nat.show(z) ++ ":" ++ show_side(up)) <> ramps(t)

# One run of the model: a map, its ramps and the sizes.
type Run is Data:
  Run{plan: P.Plan, ramps: List<&2, M.Ramp>, half: Nat, body: Nat, tall: Maybe<&2, Nat>}

def mark(yes: Bool, one: String, other: String) -> String:
  match yes:
    case True{}:
      one
    case False{}:
      other

def swept(linked: Bool, open: Bool) -> String:
  match linked:
    case True{}:
      mark(open, "o", "x")
    case False{}:
      "-"

def way(run: Run, +s: P.Spot, +ahead: P.Side) -> String:
  match run:
    case Run{+plan, rs, half, body, Some{tall}}:
      swept(M.link(plan, s, ahead), M.open.on(plan, rs, s, ahead, half, body, tall))
    case Run{plan, _, _, _, None{}}:
      mark(M.link(plan, s, ahead), "j", "-")

def open(+run: Run, +s: P.Spot) -> String:
  way(run, s, P.East{}) ++ way(run, s, P.South{}) ++ way(run, s, P.West{}) ++ way(run, s, P.North{})

def height(run: Run, +s: P.Spot, place: P.Place) -> String:
  Run{+plan, +rs, +half, +body, _} = run
  show(M.player.on(plan, rs, s, place, half, body))

def lifted(lift: Maybe<&2, P.Lift>, level: String) -> String:
  match lift:
    case Some{P.Lift{low, high}}:
      Nat.show(low) ++ "^" ++ Nat.show(high)
    case None{}:
      level

def place(run: Run, +s: P.Spot, +ahead: P.Side, +gone: Nat) -> String:
  Run{+plan, +rs, +half, +body, _} = run
  lifted(M.lift.on(plan, rs, s, ahead, gone, half, body), show(M.player.on(plan, rs, s, P.Walking{ahead, gone}, half, body)))

# The same rows and columns as the painted map.
def grid.cell(ways: Bool, +run: Run, +s: P.Spot) -> String:
  match ways:
    case True{}:
      open(run, s)
    case False{}:
      height(run, s, P.Standing{})

def grid.row(words: List<&2, String>, +run: Run, +ways: Bool, +x: Nat, +z: Nat) -> List<&2, String>:
  match words:
    case Nil{}:
      Nil{}
    case Con{_, t}:
      grid.cell(ways, run, P.Spot{x, z}) <> grid.row(t, run, ways, 1n+x, z)

def grid(rows: List<&2, String>, +run: Run, +ways: Bool, +z: Nat) -> List<&2, String>:
  match rows:
    case Nil{}:
      Nil{}
    case Con{row, t}:
      String.join(grid.row(String.split(row, ','), run, ways, 0n, z), ",") <> grid(t, run, ways, 1n+z)

def places.at(gone: List<&2, Nat>, +run: Run, +s: P.Spot, +ahead: P.Side) -> List<&2, String>:
  match gone:
    case Nil{}:
      Nil{}
    case Con{g, t}:
      place(run, s, ahead, g) <> places.at(t, run, s, ahead)

def places(ways: List<&2, Way>, +run: Run) -> List<&2, String>:
  match ways:
    case Nil{}:
      Nil{}
    case Con{Way{+s, +ahead, gone}, t}:
      String.join(places.at(gone, run, s, ahead), ":") <> places(t, run)

def answer(+run: Run, +rows: List<&2, String>, ways: List<&2, Way>) -> String:
  Run{_, rs, _, _, _} = run
  some_or_dash(ramps(rs), ",") ++ " " ++ String.join(grid(rows, run, False{}, 0n), "/")
    ++ " " ++ String.join(grid(rows, run, True{}, 0n), "/") ++ " " ++ String.join(places(ways, run), ",")

def read_tall(word: String) -> Maybe<&2, Maybe<&2, Nat>>:
  match word:
    case "-":
      Some{None{}}
    case w:
      do Maybe<&2, Maybe<&2, Nat>>:
        tall : Nat <- Nat.read(w)
        return Some{tall}

def run_of(+plan: P.Plan, half: Nat, body: Nat, tall: Maybe<&2, Nat>) -> Run:
  Run{plan, M.ramps(plan), half, body, tall}

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case [half, body, tall, reach, steep, tiles, walls, finishes, ways]:
      +rows = String.split(tiles, '/')
      do Maybe<&2, String>:
        half : Nat <- Nat.read(half)
        body : Nat <- Nat.read(body)
        tall : Maybe<&2, Nat> <- read_tall(tall)
        reach : Nat <- Nat.read(reach)
        steep : Nat <- Nat.read(steep)
        tiles : List<&2, P.Tile> <- read_rows(rows, 0n)
        walls : List<&2, P.Line> <- read_walls(String.split(walls, ','))
        finishes : List<&2, P.Finish> <- read_finishes(String.split(finishes, ','))
        ways : List<&2, Way> <- read_ways(String.split(ways, ','))
        return answer(run_of(P.Plan{tiles, walls, finishes, reach, steep}, half, body, tall), rows, ways)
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
