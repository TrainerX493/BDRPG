import Base
import ./map.bend as P
import ./subject.bend as M
import ./statements.bend as L
import ./proof.bend as Q
import ./parts/facts.bend as F
import ./parts/sides.bend as D

# What follows from the law of open ways: no finish and no Smooth uphill ever closes a way.
# This isn't a law of its own. It uses the second law and `joined`, and doesn't look inside the
# model.

# The same map with no finish painted, and Smooth uphill off on every tile. It has no ramps.
def bare_tiles(tiles: List<&2, P.Tile>) -> List<&2, P.Tile>:
  match tiles:
    case Nil{}:
      Nil{}
    case Con{P.Tile{s, h, _}, rest}:
      P.Tile{s, h, False{}} <> bare_tiles(rest)

def bare(plan: P.Plan) -> P.Plan:
  P.Plan{tiles, walls, _, reach, steep} = plan
  P.Plan{bare_tiles(tiles), walls, Nil{}, reach, steep}

def Open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat) -> Type:
  {M.open(plan, s, ahead, half, body, tall) == True{} : Bool}

def Joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> Type:
  {L.joined(plan, s, ahead) == True{} : Bool}

# ---------------- The second law, one way and the other ----------------

def to_joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, fits: L.AtMost(1n+body, half),
    open: Open(plan, s, ahead, half, body, tall)) -> Joined(plan, s, ahead):
  Pair.fst(Open(plan, s, ahead, half, body, tall) -> Joined(plan, s, ahead), Joined(plan, s, ahead) -> Open(plan, s, ahead, half, body, tall),
    L.joined_ways_are_open(plan, s, ahead, half, body, fits, tall))(open)

def to_open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, fits: L.AtMost(1n+body, half),
    joined: Joined(plan, s, ahead)) -> Open(plan, s, ahead, half, body, tall):
  Pair.snd(Open(plan, s, ahead, half, body, tall) -> Joined(plan, s, ahead), Joined(plan, s, ahead) -> Open(plan, s, ahead, half, body, tall),
    L.joined_ways_are_open(plan, s, ahead, half, body, fits, tall))(joined)

# ---------------- The bare map joins the same tiles ----------------

def one_height(c: Bool, +at: P.Spot, +h: Nat, +m: Bool, +a: Maybe<&2, P.Tile>, +b: Maybe<&2, P.Tile>, same: {P.height.of(a) == P.height.of(b) : Nat}) ->
    {P.height.of(Bool.pick(Maybe<&2, P.Tile>, c, Some{P.Tile{at, h, m}}, a)) == P.height.of(Bool.pick(Maybe<&2, P.Tile>, c, Some{P.Tile{at, h, False{}}}, b)) : Nat}:
  match c:
    case True{}:
      {==}
    case False{}:
      same

def one_painted(c: Bool, +at: P.Spot, +h: Nat, +m: Bool, +a: Maybe<&2, P.Tile>, +b: Maybe<&2, P.Tile>, same: {P.painted.of(a) == P.painted.of(b) : Bool}) ->
    {P.painted.of(Bool.pick(Maybe<&2, P.Tile>, c, Some{P.Tile{at, h, m}}, a)) == P.painted.of(Bool.pick(Maybe<&2, P.Tile>, c, Some{P.Tile{at, h, False{}}}, b)) : Bool}:
  match c:
    case True{}:
      {==}
    case False{}:
      same

def same_height(+tiles: List<&2, P.Tile>, +s: P.Spot) -> {P.height.of(P.find(tiles, s)) == P.height.of(P.find(bare_tiles(tiles), s)) : Nat}:
  match tiles:
    case Nil{}:
      {==}
    case Con{P.Tile{+at, +h, +m}, +rest}:
      one_height(P.same_spot(at, s), at, h, m, P.find(rest, s), P.find(bare_tiles(rest), s), same_height(rest, s))

def same_painted(+tiles: List<&2, P.Tile>, +s: P.Spot) -> {P.painted.of(P.find(tiles, s)) == P.painted.of(P.find(bare_tiles(tiles), s)) : Bool}:
  match tiles:
    case Nil{}:
      {==}
    case Con{P.Tile{+at, +h, +m}, +rest}:
      one_painted(P.same_spot(at, s), at, h, m, P.find(rest, s), P.find(bare_tiles(rest), s), same_painted(rest, s))

# `joined`, from what it asks about the two tiles.
def joins(inside: Bool, here: Bool, there: Bool, wall: Bool, +h: Nat, +k: Nat, +reach: Nat) -> Bool:
  inside && here && there && Bool.not(wall) && (h <= k + reach : Nat) && (k <= h + reach : Nat)

def same_joined.on(+tiles: List<&2, P.Tile>, +walls: List<&2, P.Line>, +finishes: List<&2, P.Finish>, +reach: Nat, +steep: Nat, +s: P.Spot, +ahead: P.Side) ->
    {L.joined(P.Plan{tiles, walls, finishes, reach, steep}, s, ahead) == L.joined(P.Plan{bare_tiles(tiles), walls, Nil{}, reach, steep}, s, ahead) : Bool}:
  +n = P.next(s, ahead)
  +i = P.inside(s, ahead)
  +w = P.has_wall(walls, P.line(s, ahead))
  +t = bare_tiles(tiles)
  %same_height(tiles, n) : {L.joined(P.Plan{tiles, walls, finishes, reach, steep}, s, ahead) ==
    joins(i, P.painted.of(P.find(t, s)), P.painted.of(P.find(t, n)), w, P.height.of(P.find(t, s)), _, reach) : Bool}
  %same_height(tiles, s) : {L.joined(P.Plan{tiles, walls, finishes, reach, steep}, s, ahead) ==
    joins(i, P.painted.of(P.find(t, s)), P.painted.of(P.find(t, n)), w, _, P.height.of(P.find(tiles, n)), reach) : Bool}
  %same_painted(tiles, n) : {L.joined(P.Plan{tiles, walls, finishes, reach, steep}, s, ahead) ==
    joins(i, P.painted.of(P.find(t, s)), _, w, P.height.of(P.find(tiles, s)), P.height.of(P.find(tiles, n)), reach) : Bool}
  %same_painted(tiles, s) : {L.joined(P.Plan{tiles, walls, finishes, reach, steep}, s, ahead) ==
    joins(i, _, P.painted.of(P.find(tiles, n)), w, P.height.of(P.find(tiles, s)), P.height.of(P.find(tiles, n)), reach) : Bool}
  {==}

def same_joined(plan: P.Plan, +s: P.Spot, +ahead: P.Side) -> {L.joined(plan, s, ahead) == L.joined(bare(plan), s, ahead) : Bool}:
  match plan:
    case P.Plan{+tiles, +walls, +finishes, +reach, +steep}:
      same_joined.on(tiles, walls, finishes, reach, steep, s, ahead)

# ---------------- So every way stays open ----------------

def stays_joined(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, joined: Joined(bare(plan), s, ahead)) -> Joined(plan, s, ahead):
  %Equal.sym(Bool, L.joined(plan, s, ahead), L.joined(bare(plan), s, ahead), same_joined(plan, s, ahead)) : {_ == True{} : Bool}
    joined

def stays_open.on(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), +joined: F.Yes(L.joined(plan, s, ahead))) ->
    Pair(Open(plan, s, ahead, half, body, tall), Open(plan, P.next(s, ahead), P.opposite(ahead), half, body, tall)):
  +narrow = Nat.is_le(1n+body, half)
  (to_open(plan, s, ahead, half, body, tall, F.true(narrow, fits), F.true(L.joined(plan, s, ahead), joined)),
    to_open(plan, P.next(s, ahead), P.opposite(ahead), half, body, tall, F.true(narrow, fits), D.joined_back(plan, s, ahead, F.true(L.joined(plan, s, ahead), joined))))

# If a way is open on the bare map, it's open on the map as it is painted, there and back.
def stays_open(+plan: P.Plan, +s: P.Spot, +ahead: P.Side, +half: Nat, +body: Nat, +tall: Nat, +fits: F.Le(1n+body, half), open: Open(bare(plan), s, ahead, half, body, tall)) ->
    Pair(Open(plan, s, ahead, half, body, tall), Open(plan, P.next(s, ahead), P.opposite(ahead), half, body, tall)):
  stays_open.on(plan, s, ahead, half, body, tall, fits,
    F.yes(L.joined(plan, s, ahead), stays_joined(plan, s, ahead, to_joined(bare(plan), s, ahead, half, body, tall, F.true(Nat.is_le(1n+body, half), fits), open))))
