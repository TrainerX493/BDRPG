import Base
import ./component_contract.bend as K
import ./tape_subject.bend as T
import ./tape_observe.bend as A

# Translate the independent request, invoke the named candidate, then copy
# fields only from the candidate observer. No reference import.
def seed_map(x: K.SeedMap) -> T.SeedMap:
  K.InitMap{k, d, h} = x
  T.StartingMap{k, d, h}

def seed(x: K.Seed) -> T.Seed:
  K.InitSession{a, maps} = x
  T.StartingSession{a, K.map_data(K.SeedMap, T.SeedMap, seed_map, maps)}

def edit(x: K.Edit) -> T.Edit:
  match x:
    case K.TypedHeight{h}:
      T.Height{h}
    case K.TypedUndo{}:
      T.Undo{}
    case K.TypedRedo{}:
      T.Redo{}

def input(x: K.Input) -> T.Input:
  match x:
    case K.SettledOpen{k}:
      T.OpenMap{k}
    case K.AlreadyActive{k, action}:
      T.BoundToActive{k, edit(action)}

def actual_edit(x: T.Edit) -> K.Edit:
  match x:
    case T.Height{h}:
      K.TypedHeight{h}
    case T.Undo{}:
      K.TypedUndo{}
    case T.Redo{}:
      K.TypedRedo{}

def actual_input(x: T.Input) -> K.Input:
  match x:
    case T.OpenMap{k}:
      K.SettledOpen{k}
    case T.BoundToActive{k, action}:
      K.AlreadyActive{k, actual_edit(action)}

def status(x: T.Status) -> K.Status:
  match x:
    case T.HeightRecorded{}:
      K.Changed{}
    case T.SameHeight{}:
      K.UnchangedHeight{}
    case T.InvalidHeight{}:
      K.InvalidHeight{}
    case T.UndoRestored{}:
      K.Undone{}
    case T.RedoRestored{}:
      K.Redone{}
    case T.UndoUnavailable{}:
      K.NoUndo{}
    case T.RedoUnavailable{}:
      K.NoRedo{}

def ineligible(x: T.Ineligible) -> K.Ineligible:
  match x:
    case T.NoSuchMap{}:
      K.MissingMap{}
    case T.WrongActiveMap{}:
      K.OffActive{}
    case T.InvalidTapeState{}:
      K.BrokenTape{}

def feedback(x: T.Feedback) -> K.Decision:
  match x:
    case T.Opened{k}:
      K.Receipt{K.UsedOpen{k}, K.Opened{}}
    case T.Completed{k, used, s}:
      K.Receipt{K.UsedEdit{k, actual_edit(used)}, status(s)}
    case T.NotEligible{why}:
      K.Receipt{K.NoInvocation{}, K.NotEligible{ineligible(why)}}

def frame(x: T.Frame) -> K.Frame:
  T.AuthoredHeight{T.FrameToken{id}, T.RevisionTag{revision}, h} = x
  K.HeightFrame{K.LogicalFrame{id}, K.DisplayedRevision{revision}, h}

def map_view(x: A.MapView) -> K.MapView:
  A.ViewMap{k, d, A.SplitTape{past, now, future}, u, r} = x
  K.MapSnapshot{k, d, K.map_data(T.Frame, K.Frame, frame, past), frame(now),
    K.map_data(T.Frame, K.Frame, frame, future), u, r}

def snapshot(x: A.Snapshot) -> K.Snapshot:
  A.ViewSession{a, maps} = x
  K.ActiveSnapshot{a, K.map_data(A.MapView, K.MapView, map_view, maps)}

def row(x: A.Row) -> K.Row:
  A.TapeObservation{request, before, decision, after} = x
  K.OrderedRow{actual_input(request), snapshot(before), feedback(decision), snapshot(after)}

def observed_episode(x: Maybe<&2, A.Episode>) -> Maybe<&2, K.Episode>:
  match x:
    case None{}:
      None{}
    case Some{A.TapeEpisode{first, rows}}:
      Some{K.OrderedEpisode{snapshot(first), K.map_data(A.Row, K.Row, row, rows)}}

def candidate_episode(initial: K.Seed, inputs: List<&2, K.Input>) -> Maybe<&2, K.Episode>:
  observed_episode(A.observe_candidate(seed(initial), K.map_data(K.Input, T.Input, input, inputs)))
