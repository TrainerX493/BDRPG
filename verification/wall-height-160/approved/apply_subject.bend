import Base
import ./apply_port.bend as P

# A total Boolean dispatcher and a transaction constructor; no reference imports.
def same_address(a: P.Address, b: P.Address) -> Bool:
  P.MapAddress{ap, am} = a
  P.MapAddress{bp, bm} = b
  Bool.and(Nat.is_eq(ap, bp), Nat.is_eq(am, bm))

def same_offer(a: P.Offer, b: P.Offer) -> Bool:
  P.HeldOffer{ao, ap, ae, av} = a
  P.HeldOffer{bo, bp, be, bv} = b
  Bool.and(same_address(ao, bo),
    Bool.and(Nat.is_eq(ap, bp), Bool.and(Nat.is_eq(ae, be), Nat.is_eq(av, bv))))

def all_live(+shown: P.Offer, lifetime: List<&2, P.Context>) -> Bool:
  match lifetime:
    case Nil{}:
      True{}
    case P.LiveOffer{visible} <> rest:
      Bool.and(same_offer(shown, visible), all_live(shown, rest))
    case _ <> _:
      False{}

def in_values(+value: Nat, values: List<&2, Nat>) -> Bool:
  match values:
    case Nil{}:
      False{}
    case head <> tail:
      Bool.or(Nat.is_eq(value, head), in_values(value, tail))

def offer_height(offer: P.Offer) -> Nat:
  P.HeldOffer{_, _, _, height} = offer
  height

def prior_height(snapshot: P.Snapshot) -> Nat:
  P.Book{height, _, _, _, _, _, _} = snapshot
  height

def upper_bound(issued: List<&2, Nat>, current: Nat) -> Nat:
  match issued:
    case Nil{}:
      current
    case next <> rest:
      upper_bound(rest, Nat.max(next, current))

def committed(before: P.Snapshot, +value: Nat, cap_pred: Nat) -> P.Snapshot:
  P.Book{old_height, +old_revision, +issued, old_undo, _, _, protected} = before
  +fresh: Nat = Nat.add(1n, upper_bound(issued, old_revision))
  entry = {P.HeightEntry{old_height, value, old_revision, fresh} : P.UndoEntry}
  retained = {List.take(&2, P.UndoEntry, entry <> old_undo, Nat.add(1n, cap_pred)) : List<&2, P.UndoEntry>}
  P.Book{value, fresh, fresh <> issued, retained, Nil{}, True{}, protected}

def eligible_result(same: Bool, +asked: P.Offer, before: P.Snapshot,
    cap_pred: Nat) -> P.Observation:
  match same:
    case True{}:
      P.Readback{True{}, [asked], [P.Report{asked, P.NoChange{}}]}
    case False{}:
      after = committed(before, offer_height(asked), cap_pred)
      P.Readback{True{}, [asked], [P.Write{asked, P.Commit{}, after}, P.Report{asked, P.Changed{}}]}

def resolve_current(legal: Bool, +asked: P.Offer, +before: P.Snapshot,
    cap_pred: Nat) -> P.Observation:
  match legal:
    case False{}:
      P.Readback{False{}, Nil{}, [P.Report{asked, P.NotApplied{}}]}
    case True{}:
      eligible_result(Nat.is_eq(offer_height(asked), prior_height(before)), asked, before, cap_pred)

def resolve(owned: Bool, legal: Bool, asked: P.Offer, before: P.Snapshot,
    cap_pred: Nat) -> P.Observation:
  match owned:
    case False{}:
      P.Readback{legal, Nil{}, Nil{}}
    case True{}:
      resolve_current(legal, asked, before, cap_pred)

def evaluate_confirmation(confirmation: P.Confirmation, legal: Bool, +shown: P.Offer,
    before: P.Snapshot, lifetime: List<&2, P.Context>, cap_pred: Nat) -> P.Observation:
  match confirmation:
    case P.NoAttempt{}:
      P.Readback{legal, Nil{}, Nil{}}
    case P.Delivered{+asked}:
      resolve(Bool.and(same_offer(shown, asked), all_live(shown, lifetime)),
        legal, asked, before, cap_pred)

def evaluate(episode: P.Episode) -> P.Observation:
  P.OneOffer{+shown, before, editable, permitted, confirmation, lifetime, cap_pred} = episode
  evaluate_confirmation(confirmation, Bool.and(editable, in_values(offer_height(shown), permitted)),
    shown, before, lifetime, cap_pred)
