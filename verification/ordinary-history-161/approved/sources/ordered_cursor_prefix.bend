import Base
import ./bound_cursor_candidate.bend as C

# Private type-only draft. No external events or authorization are modeled here.
type InitialCursorMap is Data:
  InitialMap{key: Nat, door_mm: U32, initial_mm: U32}

type EpisodeSeed is Data:
  SeedEpisode{open: Nat, maps: List<&2, InitialCursorMap>}

type ScopedEdit is Data:
  TypedWallHeight{millimeters: U32}
  TypedUndo{}
  TypedRedo{}

type EpisodeInput is Data:
  SettledListOpen{key: Nat}
  SettledInspect{key: Nat}
  AlreadyBound{target: Nat, edit: ScopedEdit}

type EpisodeState is Data:
  RunningEpisode{open: Nat, inspected: Nat, next_ordinal: Nat, maps: List<&2, C.CursorMap>}

type CursorSnapshot is Data:
  Snapshot{open: Nat, inspected: Nat, maps: List<&2, C.MapCursorReadback>}

type ObservedDecision is Data:
  OpenObserved{key: Nat}
  InspectObserved{key: Nat}
  BoundEffectObserved{target: Nat, used_edit: ScopedEdit, status: C.CursorStatus}

type OrderedObservation is Data:
  ObserveStep{input: EpisodeInput, before: CursorSnapshot, decision: ObservedDecision, after: CursorSnapshot}

type ObservedEpisode is Data:
  ObserveEpisode{initial: CursorSnapshot, steps: List<&2, OrderedObservation>}

type RosterEffect is Data:
  ChangedRoster{status: C.CursorStatus, maps: List<&2, C.CursorMap>}

type EpisodeAdvance is Data:
  NextEpisode{state: EpisodeState, decision: ObservedDecision}

def seed_rows(seeds: List<&2, InitialCursorMap>) -> List<&2, C.CursorMap>:
  match seeds:
    case Nil{}:
      Nil{}
    case Con{InitialMap{key, door, h}, rest}:
      frame = {C.HeightFrame{0n, 0n, h} : C.CursorFrame}
      row = {C.MapCursor{key, door, Nil{}, frame, Nil{}} : C.CursorMap}
      row <> seed_rows(rest)

def seed_state(seed: EpisodeSeed) -> EpisodeState:
  match seed:
    case SeedEpisode{+open, maps}:
      RunningEpisode{open, open, 1n, seed_rows(maps)}

# Grammar is independent of the collision/authoring effects and candidate observations.
# It never excludes a typed height just because the height value will be refused.
def admitted_suffix(inputs: List<&2, EpisodeInput>, +roster: List<&2, C.CursorMap>,
    +active: Nat) -> Bool:
  match inputs:
    case Nil{}:
      True{}
    case Con{SettledListOpen{+key}, rest}:
      Bool.and(C.key_present(key, roster), admitted_suffix(rest, roster, key))
    case Con{SettledInspect{key}, rest}:
      Bool.and(C.key_present(key, roster), admitted_suffix(rest, roster, active))
    case Con{AlreadyBound{key, _}, rest}:
      Bool.and(Nat.is_eq(active, key), admitted_suffix(rest, roster, active))

def admitted_episode(seed: EpisodeSeed, inputs: List<&2, EpisodeInput>) -> Bool:
  match seed:
    case SeedEpisode{+active, maps}:
      +roster = {seed_rows(maps) : List<&2, C.CursorMap>}
      Bool.and(C.peers_admitted(roster),
        Bool.and(C.key_present(active, roster), admitted_suffix(inputs, roster, active)))

def snapshot(state: EpisodeState) -> CursorSnapshot:
  RunningEpisode{a, i, _, maps} = state
  Snapshot{a, i, C.readback_peers(maps)}

def admit_token(edit: ScopedEdit, +ordinal: Nat) -> C.BoundCursorAction:
  match edit:
    case TypedWallHeight{h}:
      C.BoundHeight{h, ordinal, ordinal}
    case TypedUndo{}:
      C.BoundUndo{}
    case TypedRedo{}:
      C.BoundRedo{}

def ordinal_after(status: C.CursorStatus, ordinal: Nat) -> Nat:
  match status:
    case C.HeightChanged{}:
      1n+ordinal
    case _:
      ordinal

def plug_target(effect: C.TargetEffect, rest: List<&2, C.CursorMap>) -> Maybe<&2, RosterEffect>:
  C.TargetReply{status, C.MapReadback{m, _, _}} = effect
  Some{ChangedRoster{status, m <> rest}}

def keep_left(found: Maybe<&2, RosterEffect>, left: C.CursorMap) -> Maybe<&2, RosterEffect>:
  match found:
    case None{}:
      None{}
    case Some{ChangedRoster{status, rows}}:
      Some{ChangedRoster{status, left <> rows}}

def visit_branch(hit: Bool, m: C.CursorMap, op: C.BoundCursorAction, rest: List<&2, C.CursorMap>,
    later: Maybe<&2, RosterEffect>) -> Maybe<&2, RosterEffect>:
  match hit:
    case True{}:
      plug_target(C.expected_target(m, op), rest)
    case False{}:
      keep_left(later, m)

def reference_visit(rows: List<&2, C.CursorMap>, +key: Nat,
    +op: C.BoundCursorAction) -> Maybe<&2, RosterEffect>:
  match rows:
    case Nil{}:
      None{}
    case Con{+m, +rest}:
      visit_branch(Nat.is_eq(key, C.map_key(m)), m, op, rest, reference_visit(rest, key, op))

def after_bound(result: Maybe<&2, RosterEffect>, +a: Nat, i: Nat, ordinal: Nat,
    edit: ScopedEdit) -> Maybe<&2, EpisodeAdvance>:
  match result:
    case None{}:
      None{}
    case Some{ChangedRoster{+status, maps}}:
      state = {RunningEpisode{a, i, ordinal_after(status, ordinal), maps} : EpisodeState}
      Some{NextEpisode{state, BoundEffectObserved{a, edit, status}}}

def advance_bound(hit: Bool, +a: Nat, i: Nat, +ordinal: Nat, maps: List<&2, C.CursorMap>,
    +edit: ScopedEdit) -> Maybe<&2, EpisodeAdvance>:
  match hit:
    case False{}:
      None{}
    case True{}:
      after_bound(reference_visit(maps, a, admit_token(edit, ordinal)), a, i, ordinal, edit)

def reference_step(state: EpisodeState, input: EpisodeInput) -> Maybe<&2, EpisodeAdvance>:
  match state input:
    case RunningEpisode{_, _, n, maps} SettledListOpen{+key}:
      Some{NextEpisode{RunningEpisode{key, key, n, maps}, OpenObserved{key}}}
    case RunningEpisode{a, _, n, maps} SettledInspect{+key}:
      Some{NextEpisode{RunningEpisode{a, key, n, maps}, InspectObserved{key}}}
    case RunningEpisode{+a, i, n, maps} AlreadyBound{key, edit}:
      advance_bound(Nat.is_eq(a, key), a, i, n, maps, edit)

def after_state(result: Maybe<&2, EpisodeAdvance>) -> Maybe<&2, EpisodeState>:
  match result:
    case None{}:
      None{}
    case Some{NextEpisode{after, _}}:
      Some{after}

def ordered_record(result: Maybe<&2, EpisodeAdvance>, before: EpisodeState,
    input: EpisodeInput) -> Maybe<&2, OrderedObservation>:
  match result:
    case None{}:
      None{}
    case Some{NextEpisode{after, decision}}:
      Some{ObserveStep{input, snapshot(before), decision, snapshot(after)}}

def push_observation(row: Maybe<&2, OrderedObservation>,
    rest: Maybe<&2, List<&2, OrderedObservation>>) -> Maybe<&2, List<&2, OrderedObservation>>:
  match row rest:
    case Some{step} Some{rows}:
      Some{step <> rows}
    case _ _:
      None{}

def reference_prefixes(inputs: List<&2, EpisodeInput>,
    current: Maybe<&2, EpisodeState>) -> Maybe<&2, List<&2, OrderedObservation>>:
  match inputs current:
    case _ None{}:
      None{}
    case Nil{} Some{_}:
      Some{Nil{}}
    case Con{+input, rest} Some{+state}:
      +result = {reference_step(state, input) : Maybe<&2, EpisodeAdvance>}
      # Both the receipt and the next state come from this step's outcome.
      push_observation(ordered_record(result, state, input),
        reference_prefixes(rest, after_state(result)))

def add_initial(rest: Maybe<&2, List<&2, OrderedObservation>>,
    before: CursorSnapshot) -> Maybe<&2, ObservedEpisode>:
  match rest:
    case None{}:
      None{}
    case Some{rows}:
      Some{ObserveEpisode{before, rows}}

def reference_episode(seed: EpisodeSeed,
    inputs: List<&2, EpisodeInput>) -> Maybe<&2, ObservedEpisode>:
  +initial = {seed_state(seed) : EpisodeState}
  add_initial(reference_prefixes(inputs, Some{initial}), snapshot(initial))

# This is a condition on a separately furnished candidate observation, not a proof
# or an instruction to populate that operand by evaluating the reference.
def OrderedCursorPrefixObligation(
    -seed: EpisodeSeed, -inputs: List<&2, EpisodeInput>, -actual: ObservedEpisode,
    -domain: {admitted_episode(seed, inputs) == True{} : Bool}) -> Type:
  {Some{actual} == reference_episode(seed, inputs) : Maybe<&2, ObservedEpisode>}
