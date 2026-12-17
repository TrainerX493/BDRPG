import Base
import ./component_contract.bend as K
import ./ordered_cursor_prefix.bend as Q
import ./bound_cursor_candidate.bend as C

# Translate the independent request and project the unchanged two-list
# reference observation. Do not supply an inspected field on either side.
def seed_map(x: K.SeedMap) -> Q.InitialCursorMap:
  K.InitMap{k, d, h} = x
  Q.InitialMap{k, d, h}

def seed(x: K.Seed) -> Q.EpisodeSeed:
  K.InitSession{a, maps} = x
  Q.SeedEpisode{a, K.map_data(K.SeedMap, Q.InitialCursorMap, seed_map, maps)}

def edit(x: K.Edit) -> Q.ScopedEdit:
  match x:
    case K.TypedHeight{h}:
      Q.TypedWallHeight{h}
    case K.TypedUndo{}:
      Q.TypedUndo{}
    case K.TypedRedo{}:
      Q.TypedRedo{}

def input(x: K.Input) -> Q.EpisodeInput:
  match x:
    case K.SettledOpen{k}:
      Q.SettledListOpen{k}
    case K.AlreadyActive{k, action}:
      Q.AlreadyBound{k, edit(action)}

def observed_edit(x: Q.ScopedEdit) -> K.Edit:
  match x:
    case Q.TypedWallHeight{h}:
      K.TypedHeight{h}
    case Q.TypedUndo{}:
      K.TypedUndo{}
    case Q.TypedRedo{}:
      K.TypedRedo{}

def observed_input(x: Q.EpisodeInput) -> Maybe<&2, K.Input>:
  match x:
    case Q.SettledListOpen{k}:
      Some{K.SettledOpen{k}}
    case Q.AlreadyBound{k, action}:
      Some{K.AlreadyActive{k, observed_edit(action)}}
    case Q.SettledInspect{_}:
      None{}

def status(x: C.CursorStatus) -> K.Status:
  match x:
    case C.HeightChanged{}:
      K.Changed{}
    case C.SameHeight{}:
      K.UnchangedHeight{}
    case C.InvalidHeight{}:
      K.InvalidHeight{}
    case C.UndoMoved{}:
      K.Undone{}
    case C.RedoMoved{}:
      K.Redone{}
    case C.NoUndoEntry{}:
      K.NoUndo{}
    case C.NoRedoEntry{}:
      K.NoRedo{}

def feedback(x: Q.ObservedDecision) -> Maybe<&2, K.Decision>:
  match x:
    case Q.OpenObserved{k}:
      Some{K.Receipt{K.UsedOpen{k}, K.Opened{}}}
    case Q.BoundEffectObserved{k, used, s}:
      Some{K.Receipt{K.UsedEdit{k, observed_edit(used)}, status(s)}}
    case Q.InspectObserved{_}:
      None{}

def frame(x: C.CursorFrame) -> K.Frame:
  C.HeightFrame{id, revision, h} = x
  K.HeightFrame{K.LogicalFrame{id}, K.DisplayedRevision{revision}, h}

def map_view(x: C.MapCursorReadback) -> K.MapView:
  C.MapReadback{C.MapCursor{k, d, past, now, future}, u, r} = x
  K.MapSnapshot{k, d, K.map_data(C.CursorFrame, K.Frame, frame, past), frame(now),
    K.map_data(C.CursorFrame, K.Frame, frame, future), u, r}

def snapshot(x: Q.CursorSnapshot) -> K.Snapshot:
  Q.Snapshot{a, _, maps} = x
  K.ActiveSnapshot{a, K.map_data(C.MapCursorReadback, K.MapView, map_view, maps)}

def row(x: Q.OrderedObservation) -> Maybe<&2, K.Row>:
  Q.ObserveStep{request, before, decision, after} = x
  do Maybe<&2, K.Row>:
    requested : K.Input <- observed_input(request)
    result : K.Decision <- feedback(decision)
    return K.OrderedRow{requested, snapshot(before), result, snapshot(after)}

def observed_episode(x: Maybe<&2, Q.ObservedEpisode>) -> Maybe<&2, K.Episode>:
  match x:
    case None{}:
      None{}
    case Some{Q.ObserveEpisode{first, rows}}:
      do Maybe<&2, K.Episode>:
        steps : List<&2, K.Row> <- K.traverse(Q.OrderedObservation, K.Row, row, rows)
        return K.OrderedEpisode{snapshot(first), steps}

def expected_episode(initial: K.Seed, inputs: List<&2, K.Input>) -> Maybe<&2, K.Episode>:
  observed_episode(Q.reference_episode(seed(initial), K.map_data(K.Input, Q.EpisodeInput, input, inputs)))
