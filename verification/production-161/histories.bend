import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/tape_boundary.bend as HT
import ../ordinary-history-161/approved/sources/reference_boundary.bend as HL
import ../typed-height-history-r2/common.bend as O
import ../typed-height-history-r2/admission.bend as RD
import ../typed-height-history-r2/composition.bend as RC
import ../typed-height-history-r2/reference.bend as RR
import ../mixed-history-161/source/port.bend as M
import ../mixed-history-161/source/admission.bend as MD
import ../mixed-history-161/source/subject.bend as MS
import ../mixed-history-161/source/reference.bend as MR

# Runs the signed history models (#161) on the histories in a file, for the Rust test
# crates/editor-model/src/bend_histories.rs. Every line starts with a LABEL and prints
# `LABEL STEPS MAPS`.
#
#   LABEL H OPEN SEEDS INPUTS          Wall Height, Undo and Redo (#183)
#   LABEL R OPEN SEEDS SETS INPUTS     the same with a fixed list of heights for each map (R2)
#   LABEL M PROFILE OPEN INPUTS        Start and its facing too, on two fixed projects (#196)
#
# OPEN is the map that is open first. A seed is `MAP:DOOR:HEIGHT` and a set `MAP:HEIGHT:HEIGHT`.
# PROFILE is D for separate Tile Space numbers and S for a shared one. An input names a map:
# `O:2` opens it, and while it is open `H:2:3375` applies a height, `S:B:18` sets the Start,
# `F:B:18:N` its facing, `U:2` is Undo and `Z:2` Redo. Lists have commas, and `-` is an empty one.
#
# A step is what happened, the map that it happened on, and then each map that it changed, as
# `;MAP=NOW/UNDO/REDO`: the revision and what it holds, and how many steps Undo and Redo have,
# with + if they can be used and - if not. What happened: O opened, C changed, = already so,
# X no such height, N not the Start, U undone, Z redone, M moved by either, E nothing to move to.
# MAPS has every map at the end, with every revision that it keeps.
#
# A malformed line stops with exit 2. So does a history that the law doesn't cover, one after
# which another map is open than the one it happened on, and one that the two models that the
# law compares don't answer alike.

def cons(-A: Data, h: Maybe<&2, A>, t: Maybe<&2, List<&2, A>>) -> Maybe<&2, List<&2, A>>:
  match h t:
    case Some{x} Some{xs}:
      Some{x <> xs}
    case _ _:
      None{}

def only_if(-A: Data, yes: Bool, value: Maybe<&2, A>) -> Maybe<&2, A>:
  match yes:
    case True{}:
      value
    case False{}:
      None{}

def items.go(+s: String, empty: Bool) -> List<&2, String>:
  match empty:
    case True{}:
      Nil{}
    case False{}:
      String.split(s, ',')

def items(+s: String) -> List<&2, String>:
  items.go(s, String.eq(s, "-"))

def listed(out: List<&2, String>) -> String:
  match out:
    case Nil{}:
      "-"
    case Con{h, t}:
      String.join(h <> t, ",")

# A map as text: its name, then the short form for a step and the full one for the end.
type Seen is Data:
  Seen{map: String, short: String, full: String}

# One step as text: what happened, on which map, the open map and all maps before and after.
type Step is Data:
  Step{what: String, on: String, opened: String, before: List<&2, Seen>, after: List<&2, Seen>}

type Story is Data:
  Story{first: List<&2, Seen>, steps: List<&2, Step>}

def usable(yes: Bool) -> String:
  match yes:
    case True{}:
      "+"
    case False{}:
      "-"

def seen(map: String, +now: String, +past: List<&2, String>, can_undo: Bool,
    +future: List<&2, String>, can_redo: Bool) -> Seen:
  Seen{map,
    now ++ "/" ++ Nat.show(List.length(&2, String, past)) ++ usable(can_undo)
      ++ "/" ++ Nat.show(List.length(&2, String, future)) ++ usable(can_redo),
    listed(past) ++ "|" ++ now ++ "|" ++ listed(future)}

def news.one(same: Bool, map: String, short: String) -> String:
  match same:
    case True{}:
      ""
    case False{}:
      ";" ++ map ++ "=" ++ short

# The maps that a step changed. None if a map came, went or moved in the list.
def news(before: List<&2, Seen>, after: List<&2, Seen>) -> Maybe<&2, String>:
  match before after:
    case Nil{} Nil{}:
      Some{""}
    case Con{Seen{a, _, x}, old} Con{Seen{+b, y, z}, new}:
      do Maybe<&2, String>:
        rest : String <- only_if(String, String.eq(a, b), news(old, new))
        return news.one(String.eq(x, z), b, y) ++ rest
    case _ _:
      None{}

def ends(maps: List<&2, Seen>) -> List<&2, String>:
  match maps:
    case Nil{}:
      Nil{}
    case Con{Seen{map, _, full}, rest}:
      Con{map ++ "=" ++ full, ends(rest)}

def step(it: Step) -> Maybe<&2, String>:
  match it:
    case Step{what, +on, opened, before, after}:
      do Maybe<&2, String>:
        changes : String <- only_if(String, String.eq(on, opened), news(before, after))
        return what ++ on ++ changes

def steps(its: List<&2, Step>) -> Maybe<&2, List<&2, String>>:
  match its:
    case Nil{}:
      Some{Nil{}}
    case Con{it, rest}:
      cons(String, step(it), steps(rest))

def last(its: List<&2, Step>, maps: List<&2, Seen>) -> List<&2, Seen>:
  match its:
    case Nil{}:
      maps
    case Con{Step{_, _, _, _, after}, rest}:
      last(rest, after)

def story(it: Maybe<&2, Story>) -> Maybe<&2, String>:
  match it:
    case None{}:
      None{}
    case Some{Story{first, +its}}:
      do Maybe<&2, String>:
        told : List<&2, String> <- steps(its)
        return listed(told) ++ " " ++ String.join(ends(last(its, first)), ";")

# What the two sides of a law print, if that is the same and the law covers the history.
def agreed(covered: Bool, a: Maybe<&2, String>, b: Maybe<&2, String>) -> Maybe<&2, String>:
  match covered a b:
    case True{} Some{+x} Some{y}:
      only_if(String, String.eq(x, y), Some{x})
    case _ _ _:
      None{}

# #183

def h.frame(x: K.Frame) -> String:
  match x:
    case K.HeightFrame{_, K.DisplayedRevision{revision}, mm}:
      Nat.show(revision) ++ ":" ++ U32.show(mm)

def h.map(x: K.MapView) -> Seen:
  match x:
    case K.MapSnapshot{key, _, past, now, future, can_undo, can_redo}:
      seen(Nat.show(key), h.frame(now), K.map_data(K.Frame, String, h.frame, past), can_undo,
        K.map_data(K.Frame, String, h.frame, future), can_redo)

def h.maps(x: K.Snapshot) -> List<&2, Seen>:
  match x:
    case K.ActiveSnapshot{_, maps}:
      K.map_data(K.MapView, Seen, h.map, maps)

def h.opened(x: K.Snapshot) -> String:
  match x:
    case K.ActiveSnapshot{opened, _}:
      Nat.show(opened)

def h.status(x: K.Status) -> Maybe<&2, String>:
  match x:
    case K.Opened{}:
      Some{"O"}
    case K.Changed{}:
      Some{"C"}
    case K.UnchangedHeight{}:
      Some{"="}
    case K.InvalidHeight{}:
      Some{"X"}
    case K.Undone{}:
      Some{"U"}
    case K.Redone{}:
      Some{"Z"}
    case K.NoUndo{}:
      Some{"E"}
    case K.NoRedo{}:
      Some{"E"}
    case K.NotEligible{_}:
      None{}

def h.used(x: K.Invocation) -> Maybe<&2, String>:
  match x:
    case K.UsedOpen{key}:
      Some{Nat.show(key)}
    case K.UsedEdit{key, _}:
      Some{Nat.show(key)}
    case K.NoInvocation{}:
      None{}

def h.row(x: K.Row) -> Maybe<&2, Step>:
  match x:
    case K.OrderedRow{_, before, K.Receipt{used, status}, +after}:
      do Maybe<&2, Step>:
        what : String <- h.status(status)
        on : String <- h.used(used)
        return Step{what, on, h.opened(after), h.maps(before), h.maps(after)}

def h.story(x: Maybe<&2, K.Episode>) -> Maybe<&2, Story>:
  match x:
    case None{}:
      None{}
    case Some{K.OrderedEpisode{first, rows}}:
      do Maybe<&2, Story>:
        its : List<&2, Step> <- K.traverse(K.Row, Step, h.row, rows)
        return Story{h.maps(first), its}

def h.answer(+seed: K.Seed, +inputs: List<&2, K.Input>) -> Maybe<&2, String>:
  agreed(K.admitted(seed, inputs), story(h.story(HT.candidate_episode(seed, inputs))),
    story(h.story(HL.expected_episode(seed, inputs))))

# R2

def r.point(x: O.Point) -> String:
  match x:
    case O.AtHeight{mm, O.AtCommit{map, issued}}:
      Nat.show(map) ++ "." ++ Nat.show(issued) ++ ":" ++ Nat.show(mm)

def r.edge(x: O.Edge) -> String:
  match x:
    case O.FromTo{older, newer}:
      r.point(older) ++ ">" ++ r.point(newer)

# How many revisions the map ever had goes after the current one.
def r.map(x: O.MapView) -> Seen:
  match x:
    case O.ObservedMap{key, now, past, future, can_undo, can_redo, issued}:
      seen(Nat.show(key), r.point(now) ++ "#" ++ Nat.show(List.length(&2, O.Label, issued)),
        K.map_data(O.Edge, String, r.edge, past), can_undo,
        K.map_data(O.Edge, String, r.edge, future), can_redo)

def r.maps(x: O.View) -> List<&2, Seen>:
  match x:
    case O.Viewed{_, maps}:
      K.map_data(O.MapView, Seen, r.map, maps)

def r.opened(x: O.View) -> String:
  match x:
    case O.Viewed{opened, _}:
      Nat.show(opened)

def r.row(x: O.Row) -> Maybe<&2, Step>:
  match x:
    case O.ObservedRow{_, before, O.AtMap{on, status}, +after}:
      do Maybe<&2, Step>:
        what : String <- h.status(status)
        return Step{what, Nat.show(on), r.opened(after), r.maps(before), r.maps(after)}

def r.story(x: Maybe<&2, O.Episode>) -> Maybe<&2, Story>:
  match x:
    case None{}:
      None{}
    case Some{O.ObservedEpisode{first, rows}}:
      do Maybe<&2, Story>:
        its : List<&2, Step> <- K.traverse(O.Row, Step, r.row, rows)
        return Story{r.maps(first), its}

def r.answer(+seed: K.Seed, +sets: List<&2, O.AllowedMap>, +inputs: List<&2, K.Input>) ->
    Maybe<&2, String>:
  agreed(RD.admitted(seed, sets, inputs), story(r.story(RC.episode(seed, sets, inputs))),
    story(r.story(RR.episode(seed, inputs))))

# #196

def m.key(x: M.MapKey) -> String:
  match x:
    case M.A{}:
      "A"
    case M.B{}:
      "B"

def m.facing(x: M.Facing) -> String:
  match x:
    case M.North{}:
      "N"
    case M.East{}:
      "E"
    case M.South{}:
      "S"
    case M.West{}:
      "W"

# Which of the fixed maps the rest is from.
def m.payload(x: M.Payload) -> String:
  match x:
    case M.DisjointA{}:
      "d"
    case M.SharedA{}:
      "s"
    case M.SeedB{}:
      "b"

def m.frame(x: M.Frame) -> String:
  match x:
    case M.StoredFrame{_, M.RevisionName{map, input}, M.Fields{payload, mm, start, facing}}:
      m.key(map) ++ "." ++ Nat.show(input) ++ ":" ++ m.payload(payload) ++ ":" ++ U32.show(mm)
        ++ ":" ++ U32.show(start) ++ ":" ++ m.facing(facing)

def m.map(key: M.MapKey, x: M.MapView) -> Seen:
  match x:
    case M.MapReadback{past, now, future, can_undo, can_redo}:
      seen(m.key(key), m.frame(now),
        K.map_data(M.Frame, String, m.frame, List.reverse(&2, M.Frame, past)), can_undo,
        K.map_data(M.Frame, String, m.frame, future), can_redo)

def m.maps(x: M.Snapshot) -> List<&2, Seen>:
  match x:
    case M.Readback{_, a, b}:
      [m.map(M.A{}, a), m.map(M.B{}, b)]

def m.opened(x: M.Snapshot) -> String:
  match x:
    case M.Readback{opened, _, _}:
      m.key(opened)

def m.outcome(x: M.Outcome) -> Maybe<&2, String>:
  match x:
    case M.Opened{}:
      Some{"O"}
    case M.Changed{}:
      Some{"C"}
    case M.Unchanged{}:
      Some{"="}
    case M.OutOfRange{}:
      Some{"X"}
    case M.NotStart{_}:
      Some{"N"}
    case M.Moved{}:
      Some{"M"}
    case M.Exhausted{}:
      Some{"E"}
    case M.NoLocalTile{_}:
      None{}

def m.used(x: M.Used) -> String:
  match x:
    case M.UsedOpen{map}:
      m.key(map)
    case M.UsedOn{map, _}:
      m.key(map)

def m.row(x: M.Row) -> Maybe<&2, Step>:
  match x:
    case M.StepRow{_, before, M.Said{used, outcome}, +after}:
      do Maybe<&2, Step>:
        what : String <- m.outcome(outcome)
        return Step{what, m.used(used), m.opened(after), m.maps(before), m.maps(after)}

def m.story(x: Maybe<&2, M.Episode>) -> Maybe<&2, Story>:
  match x:
    case None{}:
      None{}
    case Some{M.OrderedEpisode{first, rows}}:
      do Maybe<&2, Story>:
        its : List<&2, Step> <- K.traverse(M.Row, Step, m.row, rows)
        return Story{m.maps(first), its}

def m.answer(+profile: M.Profile, +opened: M.MapKey, +inputs: List<&2, M.Request>) ->
    Maybe<&2, String>:
  agreed(MD.admitted(profile, opened, inputs),
    story(m.story(Some{MS.actual_episode(profile, opened, inputs)})),
    story(m.story(MR.expected_episode(profile, opened, inputs))))

# Reading

def h.seed.go(words: List<&2, String>) -> Maybe<&2, K.SeedMap>:
  match words:
    case [map, door, height]:
      do Maybe<&2, K.SeedMap>:
        key : Nat <- Nat.read(map)
        door_mm : U32 <- U32.read(door)
        mm : U32 <- U32.read(height)
        return K.InitMap{key, door_mm, mm}
    case _:
      None{}

def h.seed(it: String) -> Maybe<&2, K.SeedMap>:
  h.seed.go(String.split(it, ':'))

def h.input.go(words: List<&2, String>) -> Maybe<&2, K.Input>:
  match words:
    case ["O", map]:
      do Maybe<&2, K.Input>:
        key : Nat <- Nat.read(map)
        return K.SettledOpen{key}
    case ["H", map, height]:
      do Maybe<&2, K.Input>:
        key : Nat <- Nat.read(map)
        mm : U32 <- U32.read(height)
        return K.AlreadyActive{key, K.TypedHeight{mm}}
    case ["U", map]:
      do Maybe<&2, K.Input>:
        key : Nat <- Nat.read(map)
        return K.AlreadyActive{key, K.TypedUndo{}}
    case ["Z", map]:
      do Maybe<&2, K.Input>:
        key : Nat <- Nat.read(map)
        return K.AlreadyActive{key, K.TypedRedo{}}
    case _:
      None{}

def h.input(it: String) -> Maybe<&2, K.Input>:
  h.input.go(String.split(it, ':'))

def h.seeds(opened: String, +seeds: String) -> Maybe<&2, K.Seed>:
  do Maybe<&2, K.Seed>:
    key : Nat <- Nat.read(opened)
    maps : List<&2, K.SeedMap> <- K.traverse(String, K.SeedMap, h.seed, items(seeds))
    return K.InitSession{key, maps}

def h.inputs(+inputs: String) -> Maybe<&2, List<&2, K.Input>>:
  K.traverse(String, K.Input, h.input, items(inputs))

def r.set.go(words: List<&2, String>) -> Maybe<&2, O.AllowedMap>:
  match words:
    case Con{map, heights}:
      do Maybe<&2, O.AllowedMap>:
        key : Nat <- Nat.read(map)
        mms : List<&2, U32> <- K.traverse(String, U32, U32.read, heights)
        return O.Allowed{key, mms}
    case Nil{}:
      None{}

def r.set(it: String) -> Maybe<&2, O.AllowedMap>:
  r.set.go(String.split(it, ':'))

def m.read_key(word: String) -> Maybe<&2, M.MapKey>:
  match word:
    case "A":
      Some{M.A{}}
    case "B":
      Some{M.B{}}
    case _:
      None{}

def m.read_profile(word: String) -> Maybe<&2, M.Profile>:
  match word:
    case "D":
      Some{M.Disjoint{}}
    case "S":
      Some{M.Shared18{}}
    case _:
      None{}

def m.read_facing(word: String) -> Maybe<&2, M.Facing>:
  match word:
    case "N":
      Some{M.North{}}
    case "E":
      Some{M.East{}}
    case "S":
      Some{M.South{}}
    case "W":
      Some{M.West{}}
    case _:
      None{}

def m.input.go(words: List<&2, String>) -> Maybe<&2, M.Request>:
  match words:
    case ["O", map]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        return M.Open{key}
    case ["H", map, height]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        mm : U32 <- U32.read(height)
        return M.Intended{key, M.Height{mm}}
    case ["S", map, tile]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        id : U32 <- U32.read(tile)
        return M.Intended{key, M.SetStart{id}}
    case ["F", map, tile, facing]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        id : U32 <- U32.read(tile)
        side : M.Facing <- m.read_facing(facing)
        return M.Intended{key, M.SetFacing{id, side}}
    case ["U", map]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        return M.Intended{key, M.Undo{}}
    case ["Z", map]:
      do Maybe<&2, M.Request>:
        key : M.MapKey <- m.read_key(map)
        return M.Intended{key, M.Redo{}}
    case _:
      None{}

def m.input(it: String) -> Maybe<&2, M.Request>:
  m.input.go(String.split(it, ':'))

def answer(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case ["H", opened, +seeds, +inputs]:
      do Maybe<&2, String>:
        seed : K.Seed <- h.seeds(opened, seeds)
        its : List<&2, K.Input> <- h.inputs(inputs)
        told : String <- h.answer(seed, its)
        return told
    case ["R", opened, +seeds, +sets, +inputs]:
      do Maybe<&2, String>:
        seed : K.Seed <- h.seeds(opened, seeds)
        allowed : List<&2, O.AllowedMap> <- K.traverse(String, O.AllowedMap, r.set, items(sets))
        its : List<&2, K.Input> <- h.inputs(inputs)
        told : String <- r.answer(seed, allowed, its)
        return told
    case ["M", profile, opened, +inputs]:
      do Maybe<&2, String>:
        which : M.Profile <- m.read_profile(profile)
        key : M.MapKey <- m.read_key(opened)
        its : List<&2, M.Request> <- K.traverse(String, M.Request, m.input, items(inputs))
        told : String <- m.answer(which, key, its)
        return told
    case _:
      None{}

def line(words: List<&2, String>) -> Maybe<&2, String>:
  match words:
    case Con{label, rest}:
      do Maybe<&2, String>:
        told : String <- answer(rest)
        return label ++ " " ++ told
    case Nil{}:
      None{}

# One line at a time, so that the first wrong one is named after the answers before it.
def tell(text: String, told: Maybe<&2, String>, rest: IO(Unit)) -> IO(Unit):
  match told:
    case Some{out}:
      do IO<Unit>:
        IO.write(out ++ "\n")
        rest
    case None{}:
      IO.die(Unit, 2, "no answer: " ++ text)

def next(text: String, blank: Bool, rest: IO(Unit)) -> IO(Unit):
  match blank:
    case True{}:
      rest
    case False{}:
      +text = text
      tell(text, line(String.split(text, ' ')), rest)

def run_lines(lines: List<&2, String>) -> IO(Unit):
  match lines:
    case Nil{}:
      IO.pure(Unit, Unit{})
    case Con{+text, rest}:
      next(text, String.is_empty(text), run_lines(rest))

def respond(read: File & Result<&1, &1, U32 & String, String>) -> IO(Unit):
  (file, got) = read
  do IO<Unit>:
    File.close(file)
    text : String <- IO.pass(String, got)
    run_lines(String.lines(text))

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
      IO.die(Unit, 2, "usage: bend histories.bend INPUT [INPUT ...]")

def main() -> IO(Unit):
  do IO<Unit>:
    args : List<String> <- IO.args()
    run_args(args)
