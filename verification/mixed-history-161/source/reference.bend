import Base
import ./port.bend as K

# Independent specification: one chronological retained timeline per map.
# This module never imports the subject or uses its outputs.
type Timeline is Data:
  Indexed{frames: List<&2, K.Frame>, cursor: Nat}

type World is Data:
  ExpectedWorld{opened: K.MapKey, a: Timeline, b: Timeline}

type Plan is Data:
  Preserve{reason: K.Outcome}
  ToIndex{position: Nat}
  Rewrite{proposed: K.Authored}

type Local is Data:
  ExpectedLocal{timeline: Timeline, outcome: K.Outcome}

type Advance is Data:
  ExpectedAdvance{after: World, receipt: K.Receipt}

def at(frames: List<&2, K.Frame>, position: Nat) -> Maybe<&2, K.Frame>:
  match frames position:
    case frame <> _ 0n:
      Some{frame}
    case _ <> rest 1n+i:
      at(rest, i)
    case Nil{} _:
      None{}

def side_ordinal(facing: K.Facing) -> Nat:
  match facing:
    case K.North{}:
      0n
    case K.East{}:
      1n
    case K.South{}:
      2n
    case K.West{}:
      3n

# A rewrite always carries the immutable payload through. Compare the three
# editable fields to decide whether a proposed authored state is new.
def authored_equal(x: K.Authored, y: K.Authored) -> Bool:
  K.Fields{_, h0, s0, d0} = x
  K.Fields{_, h1, s1, d1} = y
  Bool.and(U32.is_eq(h0, h1),
    Bool.and(U32.is_eq(s0, s1), Nat.is_eq(side_ordinal(d0), side_ordinal(d1))))

def retreat(position: Nat) -> Plan:
  match position:
    case 0n:
      Preserve{K.Exhausted{}}
    case 1n+i:
      ToIndex{i}

def advance_if(next: Maybe<&2, K.Frame>, position: Nat) -> Plan:
  match next:
    case None{}:
      Preserve{K.Exhausted{}}
    case Some{_}:
      ToIndex{position}

def height_projection(too_tall: Bool, proposed: K.Authored) -> Plan:
  match too_tall:
    case True{}:
      Preserve{K.OutOfRange{}}
    case False{}:
      Rewrite{proposed}

def direction_after_assignment(same: Bool, old_facing: K.Facing) -> K.Facing:
  match same:
    case True{}:
      old_facing
    case False{}:
      K.North{}

def heading_projection(current_start: Bool, tile: U32, proposed: K.Authored) -> Plan:
  match current_start:
    case False{}:
      Preserve{K.NotStart{tile}}
    case True{}:
      Rewrite{proposed}

# These rules are applicable only to admitted requests; their numeric tile
# membership and height alphabet have already been established from the tape.
def prescribe(before: K.Authored, line: Timeline, op: K.Operation) -> Plan:
  match before line op:
    case K.Fields{payload, _, start, facing} _ K.Height{+mm}:
      height_projection(U32.is_eq(mm, 100001), K.Fields{payload, mm, start, facing})
    case K.Fields{payload, height, start, facing} _ K.SetStart{+tile}:
      Rewrite{K.Fields{payload, height, tile,
        direction_after_assignment(U32.is_eq(start, tile), facing)}}
    case K.Fields{payload, height, +start, _} _ K.SetFacing{+tile, wanted}:
      heading_projection(U32.is_eq(start, tile), tile, K.Fields{payload, height, start, wanted})
    case _ Indexed{_, position} K.Undo{}:
      retreat(position)
    case _ Indexed{frames, position} K.Redo{}:
      +next = {1n+position : Nat}
      advance_if(at(frames, next), next)

def authored_branch(same: Bool, line: Timeline, data: K.Authored,
    +target: K.MapKey, +ordinal: Nat) -> Local:
  match same:
    case True{}:
      ExpectedLocal{line, K.Unchanged{}}
    case False{}:
      Indexed{frames, position} = line
      +next = {1n+position : Nat}
      prefix = {List.take(&2, K.Frame, frames, next) : List<&2, K.Frame>}
      frame = {K.StoredFrame{K.FrameName{target, ordinal},
        K.RevisionName{target, ordinal}, data} : K.Frame}
      ExpectedLocal{Indexed{List.append(&2, K.Frame, prefix, frame <> Nil{}), next}, K.Changed{}}

def enact(plan: Plan, line: Timeline, old: K.Authored, target: K.MapKey, ordinal: Nat) -> Local:
  match plan:
    case Preserve{why}:
      ExpectedLocal{line, why}
    case ToIndex{next}:
      Indexed{frames, _} = line
      ExpectedLocal{Indexed{frames, next}, K.Moved{}}
    case Rewrite{+data}:
      authored_branch(authored_equal(old, data), line, data, target, ordinal)

def with_current(current: Maybe<&2, K.Frame>, +line: Timeline, op: K.Operation,
    target: K.MapKey, ordinal: Nat) -> Maybe<&2, Local>:
  match current:
    case None{}:
      None{}
    case Some{K.StoredFrame{_, _, +before}}:
      Some{enact(prescribe(before, line, op), line, before, target, ordinal)}

def expected_local(+line: Timeline, op: K.Operation, target: K.MapKey, ordinal: Nat) ->
    Maybe<&2, Local>:
  Indexed{frames, position} = line
  with_current(at(frames, position), line, op, target, ordinal)

def set_a(result: Maybe<&2, Local>, opened: K.MapKey, b: Timeline,
    op: K.Operation) -> Maybe<&2, Advance>:
  match result:
    case None{}:
      None{}
    case Some{ExpectedLocal{a, outcome}}:
      Some{ExpectedAdvance{ExpectedWorld{opened, a, b}, K.Said{K.UsedOn{K.A{}, op}, outcome}}}

def set_b(result: Maybe<&2, Local>, opened: K.MapKey, a: Timeline,
    op: K.Operation) -> Maybe<&2, Advance>:
  match result:
    case None{}:
      None{}
    case Some{ExpectedLocal{b, outcome}}:
      Some{ExpectedAdvance{ExpectedWorld{opened, a, b}, K.Said{K.UsedOn{K.B{}, op}, outcome}}}

# Admission independently checks each intent against the preceding Open.
# The reference uses that annotation, never the subject's selected context.
def expected_step(world: World, request: K.Request, ordinal: Nat) -> Maybe<&2, Advance>:
  match world request:
    case ExpectedWorld{_, a, b} K.Open{+destination}:
      Some{ExpectedAdvance{ExpectedWorld{destination, a, b},
        K.Said{K.UsedOpen{destination}, K.Opened{}}}}
    case ExpectedWorld{opened, a, b} K.Intended{K.A{}, +op}:
      set_a(expected_local(a, op, K.A{}, ordinal), opened, b, op)
    case ExpectedWorld{opened, a, b} K.Intended{K.B{}, +op}:
      set_b(expected_local(b, op, K.B{}, ordinal), opened, a, op)

def map_readback(current: Maybe<&2, K.Frame>, +frames: List<&2, K.Frame>, +position: Nat) ->
    Maybe<&2, K.MapView>:
  match current:
    case None{}:
      None{}
    case Some{frame}:
      +future = {List.drop(&2, K.Frame, frames, 1n+position) : List<&2, K.Frame>}
      Some{K.MapReadback{List.take(&2, K.Frame, frames, position), frame, future,
        Nat.is_gt(position, 0n), Bool.not(List.is_empty(&2, K.Frame, future))}}

def observe_line(line: Timeline) -> Maybe<&2, K.MapView>:
  Indexed{+frames, +position} = line
  map_readback(at(frames, position), frames, position)

def snapshot(world: World) -> Maybe<&2, K.Snapshot>:
  ExpectedWorld{opened, a, b} = world
  do Maybe<&2, K.Snapshot>:
    seen_a : K.MapView <- observe_line(a)
    seen_b : K.MapView <- observe_line(b)
    return K.Readback{opened, seen_a, seen_b}

def recorded(before: World, advanced: Maybe<&2, Advance>, request: K.Request) ->
    Maybe<&2, K.Row>:
  match advanced:
    case None{}:
      None{}
    case Some{ExpectedAdvance{next, receipt}}:
      do Maybe<&2, K.Row>:
        earlier : K.Snapshot <- snapshot(before)
        later : K.Snapshot <- snapshot(next)
        return K.StepRow{request, earlier, receipt, later}

def continued(step: Maybe<&2, Advance>) -> Maybe<&2, World>:
  match step:
    case None{}:
      None{}
    case Some{ExpectedAdvance{world, _}}:
      Some{world}

def prepend(head: Maybe<&2, K.Row>, tail: Maybe<&2, List<&2, K.Row>>) ->
    Maybe<&2, List<&2, K.Row>>:
  match head tail:
    case Some{row} Some{rows}:
      Some{row <> rows}
    case _ _:
      None{}

def expected_rows(inputs: List<&2, K.Request>, before: Maybe<&2, World>, +ordinal: Nat) ->
    Maybe<&2, List<&2, K.Row>>:
  match inputs before:
    case _ None{}:
      None{}
    case Nil{} Some{_}:
      Some{Nil{}}
    case Con{+request, tail} Some{+world}:
      +advanced = {expected_step(world, request, ordinal) : Maybe<&2, Advance>}
      prepend(recorded(world, advanced, request), expected_rows(tail, continued(advanced), 1n+ordinal))

def expected_episode(profile: K.Profile, opened: K.MapKey, inputs: List<&2, K.Request>) ->
    Maybe<&2, K.Episode>:
  +world = {ExpectedWorld{opened, Indexed{K.initial_a(profile) <> Nil{}, 0n},
    Indexed{K.initial_b() <> Nil{}, 0n}} : World}
  do Maybe<&2, K.Episode>:
    first : K.Snapshot <- snapshot(world)
    rows : List<&2, K.Row> <- expected_rows(inputs, Some{world}, 1n)
    return K.OrderedEpisode{first, rows}
