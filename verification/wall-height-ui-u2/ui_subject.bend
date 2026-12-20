import Base
import ./ui_port.bend as P
import ./b3_projection.bend as X
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_subject.bend as B3

def same_address(a: B.Address, b: B.Address) -> Bool:
  B.MapAddress{ap, am} = a
  B.MapAddress{bp, bm} = b
  Bool.and(Nat.is_eq(ap, bp), Nat.is_eq(am, bm))

def same_binding(a: P.Binding, b: P.Binding) -> Bool:
  P.Bound{aa, ap, ae} = a
  P.Bound{ba, bp, be} = b
  Bool.and(same_address(aa, ba), Bool.and(Nat.is_eq(ap, bp), Nat.is_eq(ae, be)))

def same_live(visible: P.OfferContext, bound: P.Binding) -> Bool:
  match visible:
    case P.NoLiveOffer{}:
      False{}
    case P.LiveBinding{got}:
      same_binding(got, bound)

def allowed(+bound: P.Binding, context: P.Context) -> Bool:
  P.Bound{+address, _, _} = bound
  B.MapAddress{target_project, _} = address
  P.Stable{project, active, visible, editable} = context
  Bool.and(editable, Bool.and(Nat.is_eq(project, target_project),
    Bool.and(same_address(active, address), same_live(visible, bound))))

def permits(+wanted: Nat, set: List<&2, Nat>) -> Bool:
  match set:
    case Nil{}:
      False{}
    case x <> rest:
      Bool.or(Nat.is_eq(wanted, x), permits(wanted, rest))

def same_words(a: List<&2, Nat>, b: List<&2, Nat>) -> Bool:
  match a b:
    case Nil{} Nil{}:
      True{}
    case x <> xs y <> ys:
      Bool.and(Nat.is_eq(x, y), same_words(xs, ys))
    case _ _:
      False{}

def same_dungeon(a: P.Dungeon, b: P.Dungeon) -> Bool:
  P.FullDungeon{ah, af, aa} = a
  P.FullDungeon{bh, bf, ba} = b
  Bool.and(Nat.is_eq(X.mm(ah), X.mm(bh)),
    Bool.and(same_words(af, bf), same_words(aa, ba)))

def is_dirty(saved: P.Baseline, d: P.Dungeon) -> Bool:
  match saved:
    case P.NoBaseline{}:
      True{}
    case P.SavedDungeon{base}:
      Bool.not(same_dungeon(d, base))

def any_peer_dirty(peers: List<&2, P.Peer>) -> Bool:
  match peers:
    case Nil{}:
      False{}
    case peer <> rest:
      P.PeerMap{_, _, _, dirty} = peer
      Bool.or(dirty, any_peer_dirty(rest))

def badge_of_flag(flag: Bool) -> P.Badge:
  match flag:
    case False{}:
      P.SavedBadge{}
    case True{}:
      P.UnsavedBadge{}

def badge(frame: P.Frame) -> P.Badge:
  P.InProject{target, peers, name_flag} = frame
  P.TargetMap{_, _, _, _, _, _, _, target_dirty} = target
  badge_of_flag(Bool.or(name_flag, Bool.or(target_dirty, any_peer_dirty(peers))))

# Reconstitute a model publication using the ACTUAL signed Book height and
# history. The signed tape is also retained unchanged, so differences in
# its protected fields cannot be hidden by this editor-state projection.
def publish(frame: P.Frame, book: B.Snapshot) -> P.Frame:
  P.InProject{target, peers, name_flag} = frame
  P.TargetMap{d0, other, _, _, _, _, +saved, _} = target
  P.FullDungeon{_, fields, allocations} = d0
  B.Book{h, rev, issued, undo, redo, _, _} = book
  +after = {P.FullDungeon{P.Millimetres{h}, fields, allocations} : P.Dungeon}
  P.InProject{P.TargetMap{after, other, rev, issued, undo, redo,
    saved, is_dirty(saved, after)}, peers, name_flag}

type Tail is Data:
  Carried{effects: List<&2, P.Effect>, final_frame: P.Frame}

def prepend(e: P.Effect, tail: Tail) -> Tail:
  Carried{rest, frame} = tail
  Carried{e <> rest, frame}

# Map every signed write and terminal result, retaining order, its own
# offer, and write kind. Do not select only successful or final effects.
def carry(effects: List<&2, B.ApplyEffect>, +frame: P.Frame) -> Tail:
  match effects:
    case Nil{}:
      Carried{Nil{}, frame}
    case Con{B.Write{to, kind, book}, rest}:
      +after = publish(frame, book)
      prepend(P.Publication{X.from_offer(to), kind, after}, carry(rest, after))
    case Con{B.Report{on, result}, rest}:
      prepend(P.Terminal{X.from_offer(on), result}, carry(rest, frame))

def idle(widget: P.Widget, +frame: P.Frame) -> P.View:
  P.Observed{widget, Nil{}, P.NoCommandRead{}, frame, badge(frame)}

def finish_handoff(tail: Tail, actual: P.Request, signed: B.Observation) -> P.View:
  Carried{tape, +final_frame} = tail
  P.Observed{P.Enabled{}, P.Handoff{actual} <> tape, P.SignedRead{signed},
    final_frame, badge(final_frame)}

def handoff_result(actual: P.Request, +signed: B.Observation, before: P.Frame) -> P.View:
  B.Readback{_, _, effects} = signed
  finish_handoff(carry(effects, before), actual, signed)

def selected(+actual: P.Request, +d: P.Decision, entered: P.Height) -> P.View:
  handoff_result(actual, B3.evaluate(X.command_episode(d, entered, actual)), X.initial(d))

def on_valid_change(ready: Bool, choice: P.Choice, +d: P.Decision, +entered: P.Height) -> P.View:
  match ready choice:
    case False{} _:
      idle(P.Disabled{}, X.initial(d))
    case True{} P.NoSelection{}:
      idle(P.Enabled{}, X.initial(d))
    case True{} P.ChooseApply{}:
      P.AtDecision{bound, _, _, _, _, _, _, _} = d
      selected(P.Apply{bound, entered}, d, entered)

def on_allowed(draft: P.Draft, choice: P.Choice, +d: P.Decision) -> P.View:
  match draft:
    case P.NoHeight{}:
      idle(P.Disabled{}, X.initial(d))
    case P.Interpreted{+h}:
      P.AtDecision{_, _, _, permitted, _, before, _, _} = d
      old = X.wall(X.dungeon(before))
      on_valid_change(Bool.and(permits(X.mm(h), permitted), Nat.is_ne(X.mm(h), X.mm(old))),
        choice, d, h)

def decide(can_edit: Bool, draft: P.Draft, choice: P.Choice, d: P.Decision) -> P.View:
  match can_edit:
    case False{}:
      idle(P.Absent{}, X.initial(d))
    case True{}:
      on_allowed(draft, choice, d)

def evaluate(+d: P.Decision) -> P.View:
  P.AtDecision{bound, context, draft, _, choice, _, _, _} = d
  decide(allowed(bound, context), draft, choice, d)
