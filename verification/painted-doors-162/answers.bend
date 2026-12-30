import Base
import ../painted-map-162/map.bend as P
import ../painted-map-162/subject.bend as M
import ../painted-map-162/answers.bend as A
import ./map.bend as D
import ./subject.bend as N

# Runs the model on the painted maps with doors in a file, for tests/ordinary_painted_doors.rs.
# `HALF BODY TALL WIDE THICK ROOM TOP REACH STEEP TILES WALLS FINISHES DOORS WAYS` prints the
# same line with ` = RAMPS HEIGHTS OPEN PLACES` after it. TILES, WALLS, FINISHES, WAYS, RAMPS,
# HEIGHTS and PLACES are as in PM1's answers.bend, and the rest are:
#   WIDE THICK  half the width of a doorway and half the thickness of a frame, in steps
#   ROOM TOP    how high every doorway and every frame is, as in the game
#   DOORS       X:Z:SIDE, a door on that side of that tile
#   OPEN        for each tile's ways east, south, west and north: `o` open, `x` blocked, `-` no
#               way there
# PM1's part of the model looks for floor in the way at every place in the body. That takes long
# with fine steps, so past 8 steps in half a tile this only takes `link`, which by PM1's second
# law is the same. The frames are always looked at.

def read_door(+room: Nat, +top: Nat, words: List<&2, String>) -> Maybe<&2, D.Door>:
  match words:
    case [x, z, side]:
      do Maybe<&2, D.Door>:
        x : Nat <- Nat.read(x)
        z : Nat <- Nat.read(z)
        side : P.Side <- A.side(side)
        return D.Door{P.Spot{x, z}, side, room, top}
    case _:
      None{}

def read_doors(+room: Nat, +top: Nat, words: List<&2, String>) -> Maybe<&2, List<&2, D.Door>>:
  match words:
    case Nil{}:
      Some{Nil{}}
    case ["-"]:
      Some{Nil{}}
    case Con{w, t}:
      A.cons(D.Door, read_door(room, top, String.split(w, ':')), read_doors(room, top, t))

# One run of the model: a map, its ramps, its doors and the sizes.
type Run is Data:
  Run{plan: P.Plan, ramps: List<&2, M.Ramp>, doors: List<&2, D.Door>, size: D.Size}

def clear(coarse: Bool, +plan: P.Plan, +rs: List<&2, M.Ramp>, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Bool:
  match coarse:
    case True{}:
      M.open.on(plan, rs, s, ahead, half, body, tall)
    case False{}:
      M.link(plan, s, ahead)

def way(run: Run, +s: P.Spot, +ahead: P.Side) -> String:
  match run:
    case Run{+plan, +rs, doors, D.Size{+half, +body, +tall, wide, thick}}:
      A.swept(M.link(plan, s, ahead), N.through(clear(Nat.is_le(half, 8n), plan, rs, s, ahead, half, body, tall),
        plan, rs, doors, s, ahead, D.Size{half, body, tall, wide, thick}))

def open(+run: Run, +s: P.Spot) -> String:
  way(run, s, P.East{}) ++ way(run, s, P.South{}) ++ way(run, s, P.West{}) ++ way(run, s, P.North{})

def open.row(words: List<&2, String>, +run: Run, +x: Nat, +z: Nat) -> List<&2, String>:
  match words:
    case Nil{}:
      Nil{}
    case Con{_, t}:
      open(run, P.Spot{x, z}) <> open.row(t, run, 1n+x, z)

def open.rows(rows: List<&2, String>, +run: Run, +z: Nat) -> List<&2, String>:
  match rows:
    case Nil{}:
      Nil{}
    case Con{row, t}:
      String.join(open.row(String.split(row, ','), run, 0n, z), ",") <> open.rows(t, run, 1n+z)

# The ramps, heights and places come from PM1's part of the model.
def answer(+run: Run, +rows: List<&2, String>, ways: List<&2, A.Way>) -> String:
  Run{+plan, +rs, _, D.Size{+half, +body, _, _, _}} = run
  +plain = {A.Run{plan, rs, half, body, None{}} : A.Run}
  A.some_or_dash(A.ramps(rs), ",") ++ " " ++ String.join(A.grid(rows, plain, False{}, 0n), "/")
    ++ " " ++ String.join(open.rows(rows, run, 0n), "/") ++ " " ++ String.join(A.places(ways, plain), ",")

def run_of(+plan: P.Plan, doors: List<&2, D.Door>, size: D.Size) -> Run:
  Run{plan, M.ramps(plan), doors, size}

def size(half: Maybe<&2, Nat>, body: Maybe<&2, Nat>, tall: Maybe<&2, Nat>, wide: Maybe<&2, Nat>, thick: Maybe<&2, Nat>) -> Maybe<&2, D.Size>:
  do Maybe<&2, D.Size>:
    half : Nat <- half
    body : Nat <- body
    tall : Nat <- tall
    wide : Nat <- wide
    thick : Nat <- thick
    return D.Size{half, body, tall, wide, thick}

def doors(room: Maybe<&2, Nat>, top: Maybe<&2, Nat>, words: List<&2, String>) -> Maybe<&2, List<&2, D.Door>>:
  match room top:
    case Some{room} Some{top}:
      read_doors(room, top, words)
    case _ _:
      None{}

def query(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case [half, body, tall, wide, thick, room, top, reach, steep, tiles, walls, finishes, all_doors, ways]:
      +rows = String.split(tiles, '/')
      do Maybe<&2, String>:
        size : D.Size <- size(Nat.read(half), Nat.read(body), Nat.read(tall), Nat.read(wide), Nat.read(thick))
        reach : Nat <- Nat.read(reach)
        steep : Nat <- Nat.read(steep)
        tiles : List<&2, P.Tile> <- A.read_rows(rows, 0n)
        walls : List<&2, P.Line> <- A.read_walls(String.split(walls, ','))
        finishes : List<&2, P.Finish> <- A.read_finishes(String.split(finishes, ','))
        doors : List<&2, D.Door> <- doors(Nat.read(room), Nat.read(top), String.split(all_doors, ','))
        ways : List<&2, A.Way> <- A.read_ways(String.split(ways, ','))
        return answer(run_of(P.Plan{tiles, walls, finishes, reach, steep}, doors, size), rows, ways)
    case _:
      None{}

def answers(lines: List<&2, String>) -> Result<&2, &2, String, String>:
  match lines:
    case Nil{}:
      Done{""}
    case Con{+line, rest}:
      A.answers.line(line, String.is_empty(line), query(String.split(line, ' ')), answers(rest))

def respond(read: File & Result<&1, &1, U32 & String, String>) -> IO(Unit):
  (file, got) = read
  do IO<Unit>:
    File.close(file)
    text : String <- IO.pass(String, got)
    A.report(answers(String.lines(text)))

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
