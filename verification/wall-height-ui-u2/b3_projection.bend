import Base
import ./ui_port.bend as P
import ./signed_b3/approved/apply_port.bend as B

# Structural encodings only. No call to either evaluator or policy.
def mm(h: P.Height) -> Nat:
  P.Millimetres{n} = h
  n

def to_offer(r: P.Request) -> B.Offer:
  P.Apply{binding, h} = r
  P.Bound{address, prompt_id, epoch} = binding
  B.HeldOffer{address, prompt_id, epoch, mm(h)}

def from_offer(o: B.Offer) -> P.Request:
  B.HeldOffer{address, prompt_id, epoch, n} = o
  P.Apply{P.Bound{address, prompt_id, epoch}, P.Millimetres{n}}

def initial(d: P.Decision) -> P.Frame:
  P.AtDecision{_, _, _, _, _, before, _, _} = d
  before

def dungeon(frame: P.Frame) -> P.Dungeon:
  P.InProject{target, _, _} = frame
  P.TargetMap{d, _, _, _, _, _, _, _} = target
  d

def wall(d: P.Dungeon) -> P.Height:
  P.FullDungeon{h, _, _} = d
  h

def bit(b: Bool) -> Nat:
  match b:
    case False{}:
      0n
    case True{}:
      1n

# Length-delimited exact sequences. Tuples retain address, height and status.
def pack(+words: List<&2, Nat>) -> List<&2, Nat>:
  List.length(&2, Nat, words) <> words

def peer_words(peers: List<&2, P.Peer>) -> List<&2, Nat>:
  match peers:
    case Nil{}:
      Nil{}
    case item <> rest:
      P.PeerMap{address, h, words, dirty} = item
      B.MapAddress{project, map_id} = address
      remaining = List.append(&2, Nat, pack(words), peer_words(rest))
      project <> map_id <> mm(h) <> bit(dirty) <> remaining

def protected(d: P.Dungeon, other: List<&2, Nat>, peers: List<&2, P.Peer>,
    name_flag: Bool) -> B.Remainder:
  P.FullDungeon{_, fields, allocations} = d
  local = List.append(&2, Nat, pack(fields), List.append(&2, Nat, pack(allocations), pack(other)))
  B.Protected{local, bit(name_flag) <> peer_words(peers)}

def snapshot(frame: P.Frame, abstract_unsaved: Bool) -> B.Snapshot:
  P.InProject{target, peers, name_flag} = frame
  P.TargetMap{+d, other, rev, issued, undo, redo, _, _} = target
  B.Book{mm(wall(d)), rev, issued, undo, redo, abstract_unsaved, protected(d, other, peers, name_flag)}

def logical_lifetime(visible: P.OfferContext, held_height: P.Height) -> List<&2, B.Context>:
  match visible:
    case P.NoLiveOffer{}:
      [B.Expired{}]
    case P.LiveBinding{binding}:
      [B.LiveOffer{to_offer(P.Apply{binding, held_height})}]

# Shown and its stable context come from independent inputs. Delivered is
# encoded from the supplied command, never copied from the shown offer.
def command_episode(d: P.Decision, +held_height: P.Height, actual: P.Request) -> B.Episode:
  P.AtDecision{bound, context, _, permitted, _, before, cap_pred, abstract_unsaved} = d
  P.Stable{_, _, visible, editable} = context
  B.OneOffer{to_offer(P.Apply{bound, held_height}), snapshot(before, abstract_unsaved),
    editable, permitted, B.Delivered{to_offer(actual)}, logical_lifetime(visible, held_height), cap_pred}
