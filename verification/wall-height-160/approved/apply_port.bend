import Base

# Pure shared input/observation port. No authorization or outcome logic.
type Address is Data:
  MapAddress{project_instance: Nat, map_id: Nat}

type Offer is Data:
  HeldOffer{origin: Address, prompt_id: Nat, epoch: Nat, value: Nat}

type Confirmation is Data:
  NoAttempt{}
  Delivered{addressed: Offer}

type Context is Data:
  LiveOffer{visible: Offer}
  Expired{}
  Cancelled{}

type UndoEntry is Data:
  PriorEntry{payload: List<&2, Nat>}
  HeightEntry{old_height: Nat, new_height: Nat, old_revision: Nat, new_revision: Nat}

type Remainder is Data:
  Protected{other_authored: List<&2, Nat>, unrelated_state: List<&2, Nat>}

# The wall and revision are the offered origin's; journal/Unsaved are its edit scope's.
# Issued is the model's newest-first allocation record, not a product data format.
type Snapshot is Data:
  Book{wall: Nat, revision: Nat, issued: List<&2, Nat>,
    undo_newest: List<&2, UndoEntry>, redo_next: List<&2, UndoEntry>,
    unsaved: Bool, remainder: Remainder}

# Initial is the authoritative pre-request projection, not a prompt-side cached height.
# The structural port does not certify reachability or completeness of that history.
type Episode is Data:
  OneOffer{shown: Offer, initial: Snapshot, editable: Bool, permitted: List<&2, Nat>,
    confirmation: Confirmation, lifetime: List<&2, Context>, cap_pred: Nat}

type ApplyResult is Data:
  Changed{}
  NoChange{}
  NotApplied{}

type WriteKind is Data:
  Commit{}
  OtherWrite{}

# Every attributable projected change is recorded, even a transient or noncommit write.
type ApplyEffect is Data:
  Write{destination: Offer, kind: WriteKind, after: Snapshot}
  Report{belongs_to: Offer, result: ApplyResult}

# Destinations are actual uses as an Apply target at settlement, including those
# without a write. Validation or bookkeeping reads of a binding are not such uses.
type Observation is Data:
  Readback{available: Bool, destinations: List<&2, Offer>, effects: List<&2, ApplyEffect>}
