import Base
import ./apply_port.bend as P

# Independent structural propositions about input facts and complete observations.
# This module does not import the subject or use its Boolean helpers.
def Member(-value: Nat, values: List<&2, Nat>) -> Type:
  match values:
    case Nil{}:
      Empty
    case head <> tail:
      Or({value == head : Nat}, Member(value, tail))

def Addresses(-shown: P.Offer, answer: P.Confirmation) -> Type:
  match answer:
    case P.NoAttempt{}:
      Empty
    case P.Delivered{asked}:
      {asked == shown : P.Offer}

def StillLive(-shown: P.Offer, context: P.Context) -> Type:
  match context:
    case P.LiveOffer{visible}:
      {visible == shown : P.Offer}
    case _:
      Empty

def Continuous(-shown: P.Offer, lifetime: List<&2, P.Context>) -> Type:
  match lifetime:
    case Nil{}:
      {0n == 0n : Nat}
    case context <> rest:
      Pair(StillLive(shown, context), Continuous(shown, rest))

def Current(episode: P.Episode) -> Type:
  P.OneOffer{+shown, _, _, _, confirmation, lifetime, _} = episode
  Pair(Addresses(shown, confirmation), Continuous(shown, lifetime))

def Prerequisites(episode: P.Episode) -> Type:
  P.OneOffer{shown, _, permission, permitted, _, _, _} = episode
  P.HeldOffer{_, _, _, value} = shown
  Pair({permission == True{} : Bool}, Member(value, permitted))

def EqualHeight(episode: P.Episode) -> Type:
  P.OneOffer{shown, initial, _, _, _, _, _} = episode
  P.HeldOffer{_, _, _, value} = shown
  P.Book{old_height, _, _, _, _, _, _} = initial
  {value == old_height : Nat}

def TargetsBound(-shown: P.Offer, chosen: List<&2, P.Offer>) -> Type:
  match chosen:
    case Nil{}:
      {0n == 0n : Nat}
    case target <> rest:
      Pair({target == shown : P.Offer}, TargetsBound(shown, rest))

# Relational history cap: exactly the leading entries up to the capacity.
def KeepsNewest(cap: Nat, raw: List<&2, P.UndoEntry>, kept: List<&2, P.UndoEntry>) -> Type:
  match cap raw:
    case 0n _:
      {kept == Nil{} : List<&2, P.UndoEntry>}
    case 1n+k Nil{}:
      {kept == Nil{} : List<&2, P.UndoEntry>}
    case 1n+k item <> more:
      match kept:
        case Nil{}:
          Empty
        case head <> tail:
          Pair({head == item : P.UndoEntry}, KeepsNewest(k, more, tail))

def FreshLedger(-new_revision: Nat, -old_revision: Nat,
    -old_issued: List<&2, Nat>, -new_issued: List<&2, Nat>) -> Type:
  Pair(({new_revision == old_revision : Nat} -> Empty),
    Pair((Member(new_revision, old_issued) -> Empty),
      {new_issued == (new_revision <> old_issued) : List<&2, Nat>}))

def CommitState(initial: P.Snapshot, after: P.Snapshot, -value: Nat, -cap_pred: Nat) -> Type:
  P.Book{+old_height, +old_revision, old_issued, old_undo, _, _, old_protected} = initial
  P.Book{new_height, +new_revision, new_issued, kept, redo, dirty, new_protected} = after
  Pair({new_height == value : Nat},
    Pair({new_protected == old_protected : P.Remainder},
      Pair(FreshLedger(new_revision, old_revision, old_issued, new_issued),
        Pair(KeepsNewest(Nat.add(1n, cap_pred),
               P.HeightEntry{old_height, value, old_revision, new_revision} <> old_undo, kept),
          Pair({redo == Nil{} : List<&2, P.UndoEntry>}, {dirty == True{} : Bool})))))

# Match the episode and its bound offer in a separate Type-valued helper.
def ChangedCommitState(episode: P.Episode, target: P.Offer, reported: P.Offer,
    after: P.Snapshot) -> Type:
  P.OneOffer{+shown, initial, _, _, _, _, cap_pred} = episode
  P.HeldOffer{_, _, _, value} = shown
  Pair({target == shown : P.Offer},
    Pair({reported == shown : P.Offer}, CommitState(initial, after, value, cap_pred)))

def ChangedTrace(effects: List<&2, P.ApplyEffect>, episode: P.Episode) -> Type:
  match effects:
    case Con{P.Write{target, P.Commit{}, after}, Con{P.Report{reported, P.Changed{}}, Nil{}}}:
      ChangedCommitState(episode, target, reported, after)
    case _:
      Empty

def SingleReport(-shown: P.Offer, -result: P.ApplyResult, -effects: List<&2, P.ApplyEffect>) -> Type:
  {effects == [P.Report{shown, result}] : List<&2, P.ApplyEffect>}

def NoSuccess(-shown: P.Offer, -effects: List<&2, P.ApplyEffect>) -> Type:
  Or({effects == Nil{} : List<&2, P.ApplyEffect>}, SingleReport(shown, P.NotApplied{}, effects))

def EligibleTrace(-ep: P.Episode, -shown: P.Offer, -effects: List<&2, P.ApplyEffect>) -> Type:
  Or(Pair(EqualHeight(ep), SingleReport(shown, P.NoChange{}, effects)),
    Pair((EqualHeight(ep) -> Empty), ChangedTrace(effects, ep)))

def ConfirmedTrace(-ep: P.Episode, -shown: P.Offer, -effects: List<&2, P.ApplyEffect>) -> Type:
  Or(Pair(Prerequisites(ep), EligibleTrace(ep, shown, effects)),
    Pair((Prerequisites(ep) -> Empty), SingleReport(shown, P.NotApplied{}, effects)))

def SettledTrace(-ep: P.Episode, -shown: P.Offer, -destinations: List<&2, P.Offer>,
    -effects: List<&2, P.ApplyEffect>) -> Type:
  Or(Pair(Current(ep), ConfirmedTrace(ep, shown, effects)),
    Pair((Current(ep) -> Empty),
      Pair({destinations == Nil{} : List<&2, P.Offer>}, NoSuccess(shown, effects))))

def A2Conforms(+episode: P.Episode, observed: P.Observation) -> Type:
  P.OneOffer{+shown, _, _, _, _, _, _} = episode
  P.Readback{available, +destinations, effects} = observed
  Pair((Prerequisites(episode) -> {available == True{} : Bool}),
    Pair(TargetsBound(shown, destinations), SettledTrace(episode, shown, destinations, effects)))
