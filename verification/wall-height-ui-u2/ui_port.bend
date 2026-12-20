import Base
import ./signed_b3/approved/apply_port.bend as B

# Shared symbolic data only. The Address is the signed ordered pair.
type Height is Data:
  Millimetres{amount: Nat}

type Binding is Data:
  Bound{address: B.Address, prompt_id: Nat, epoch: Nat}

type Request is Data:
  Apply{binding: Binding, height: Height}

type Draft is Data:
  NoHeight{}
  Interpreted{height: Height}

type Choice is Data:
  NoSelection{}
  ChooseApply{}

type OfferContext is Data:
  NoLiveOffer{}
  LiveBinding{binding: Binding}

type Context is Data:
  Stable{project_instance: Nat, active: B.Address, visible: OfferContext, editable: Bool}

# The two symbol lists are exact equality carriers, not hashes. The first
# contains every non-height dungeon field except the separately listed allocations.
type Dungeon is Data:
  FullDungeon{height: Height, other_fields: List<&2, Nat>, allocations: List<&2, Nat>}

type Baseline is Data:
  NoBaseline{}
  SavedDungeon{dungeon: Dungeon}

type Target is Data:
  TargetMap{dungeon: Dungeon, outside_dungeon: List<&2, Nat>,
    revision: Nat, issued: List<&2, Nat>,
    undo: List<&2, B.UndoEntry>, redo: List<&2, B.UndoEntry>,
    baseline: Baseline, dirty: Bool}

# Remaining peer projection includes its authored data, baseline, revision
# and histories, without interpreting their internals in this slice.
type Peer is Data:
  PeerMap{address: B.Address, height: Height, remainder: List<&2, Nat>, dirty: Bool}

type Frame is Data:
  InProject{target: Target, peers: List<&2, Peer>, map_list_changed: Bool}

# One fixed context and pre-state. No timing, native event, or output is input.
# The last flag is B3's separate abstract pre-state coordinate, not the badge.
type Decision is Data:
  AtDecision{bound: Binding, context: Context, draft: Draft,
    permitted_mm: List<&2, Nat>, choice: Choice, initial: Frame,
    cap_pred: Nat, b3_abstract_unsaved: Bool}

type Widget is Data:
  Absent{}
  Disabled{}
  Enabled{}

type Badge is Data:
  SavedBadge{}
  UnsavedBadge{}

# The tape is not restricted to good order, count, address, outcome or state.
type Effect is Data:
  Handoff{request: Request}
  Publication{request: Request, kind: B.WriteKind, after: Frame}
  Terminal{request: Request, result: B.ApplyResult}

type CommandRead is Data:
  NoCommandRead{}
  SignedRead{observed: B.Observation}

type View is Data:
  Observed{widget: Widget, tape: List<&2, Effect>,
    command: CommandRead, final_frame: Frame, badge: Badge}
