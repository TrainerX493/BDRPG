import Base
import ./ui_port.bend as P
import ./b3_projection.bend as X
import ./signed_b3/approved/apply_port.bend as B
import ./signed_b3/approved/apply_contract.bend as S

# Independent propositions. No import of the Boolean subject.
def Allowed(d: P.Decision) -> Type:
  P.AtDecision{+bound, context, _, _, _, _, _, _} = d
  P.Bound{+address, _, _} = bound
  B.MapAddress{target_project, _} = address
  P.Stable{project, active, visible, editable} = context
  Pair({project == target_project : Nat}, Pair({active == address : B.Address},
    Pair({visible == P.LiveBinding{bound} : P.OfferContext}, {editable == True{} : Bool})))

def DraftIs(d: P.Decision, -draft: P.Draft) -> Type:
  P.AtDecision{_, _, actual, _, _, _, _, _} = d
  {actual == draft : P.Draft}

def InSet(d: P.Decision, -h: P.Height) -> Type:
  P.AtDecision{_, _, _, permitted, _, _, _, _} = d
  S.Member(X.mm(h), permitted)

def SameHeight(d: P.Decision, -h: P.Height) -> Type:
  {X.wall(X.dungeon(X.initial(d))) == h : P.Height}

def UnequalValid(draft: P.Draft, -d: P.Decision) -> Type:
  match draft:
    case P.NoHeight{}:
      Empty
    case P.Interpreted{+h}:
      Pair(InSet(d, h), (SameHeight(d, h) -> Empty))

def Ready(+d: P.Decision) -> Type:
  P.AtDecision{_, _, draft, _, _, _, _, _} = d
  Pair(Allowed(d), UnequalValid(draft, d))

def Chosen(d: P.Decision) -> Type:
  P.AtDecision{_, _, _, _, choice, _, _, _} = d
  {choice == P.ChooseApply{} : P.Choice}

def IdleIntent(d: P.Decision) -> Type:
  P.AtDecision{_, _, _, _, choice, _, _, _} = d
  {choice == P.NoSelection{} : P.Choice}

def MustDispatch(+d: P.Decision) -> Type:
  Pair(Ready(d), Chosen(d))

def Affordance(widget: P.Widget, d: P.Decision) -> Type:
  match widget:
    case P.Enabled{}:
      Ready(d)
    case P.Disabled{}:
      (Ready(d) -> Empty)
    case P.Absent{}:
      Pair((Ready(d) -> Empty), (Allowed(d) -> Empty))

# Complete dungeon equality, never a comparison just of height or revision.
def BaselineEqual(saved: P.Baseline, -dungeon: P.Dungeon) -> Type:
  match saved:
    case P.NoBaseline{}:
      Empty
    case P.SavedDungeon{old}:
      {old == dungeon : P.Dungeon}

def DirtyRule(dirty: Bool, saved: P.Baseline, -dungeon: P.Dungeon) -> Type:
  match dirty:
    case True{}:
      (BaselineEqual(saved, dungeon) -> Empty)
    case False{}:
      BaselineEqual(saved, dungeon)

def PeerDirty(peer: P.Peer) -> Type:
  P.PeerMap{_, _, _, dirty} = peer
  {dirty == True{} : Bool}

def SomePeerDirty(peers: List<&2, P.Peer>) -> Type:
  match peers:
    case Nil{}:
      Empty
    case head <> tail:
      Or(PeerDirty(head), SomePeerDirty(tail))

def ProjectDirty(frame: P.Frame) -> Type:
  P.InProject{target, peers, name_flag} = frame
  P.TargetMap{_, _, _, _, _, _, _, dirty} = target
  Or({name_flag == True{} : Bool}, Or({dirty == True{} : Bool}, SomePeerDirty(peers)))

def BadgeRule(badge: P.Badge, frame: P.Frame) -> Type:
  match badge:
    case P.SavedBadge{}:
      (ProjectDirty(frame) -> Empty)
    case P.UnsavedBadge{}:
      ProjectDirty(frame)

def PeerAddress(peer: P.Peer) -> B.Address:
  P.PeerMap{addr, _, _, _} = peer
  addr

def DistinctFrom(-addr: B.Address, peers: List<&2, P.Peer>) -> Type:
  match peers:
    case Nil{}:
      {0n == 0n : Nat}
    case head <> tail:
      Pair(({addr == PeerAddress(head) : B.Address} -> Empty), DistinctFrom(addr, tail))

def DistinctPeers(peers: List<&2, P.Peer>) -> Type:
  match peers:
    case Nil{}:
      {0n == 0n : Nat}
    case head <> +tail:
      Pair(DistinctFrom(PeerAddress(head), tail), DistinctPeers(tail))

# Input-side shape only. Stability is structural: no second external frame,
# interleaving or state-changing event is an input to this one decision.
def Admitted(d: P.Decision) -> Type:
  P.AtDecision{bound, _, _, _, _, frame, _, _} = d
  P.Bound{addr, _, _} = bound
  P.InProject{target, +peers, _} = frame
  P.TargetMap{dungeon, _, _, _, _, _, saved, dirty} = target
  Pair(DistinctFrom(addr, peers), Pair(DistinctPeers(peers), DirtyRule(dirty, saved, dungeon)))

# Independent D1 from D0. The subject never imports this reference.
def ReferenceDungeon(d0: P.Dungeon, h: P.Height) -> P.Dungeon:
  P.FullDungeon{_, fields, allocations} = d0
  P.FullDungeon{h, fields, allocations}

def FullCommit(before: P.Frame, after: P.Frame, -h: P.Height) -> Type:
  P.InProject{target, peers, name_flag} = before
  P.TargetMap{d0, other, _, _, _, _, +base, _} = target
  P.InProject{after_target, peers_after, flag_after} = after
  P.TargetMap{d1, other_after, _, _, _, _, base_after, new_dirty} = after_target
  -expected = ReferenceDungeon(d0, h)
  Pair({d1 == expected : P.Dungeon}, Pair({other_after == other : List<&2, Nat>},
    Pair({peers_after == peers : List<&2, P.Peer>}, Pair({flag_after == name_flag : Bool},
      Pair({base_after == base : P.Baseline}, DirtyRule(new_dirty, base, expected))))))

def ExactSignedChange(raw: B.Observation, -actual: P.Request, -after: P.Frame) -> Type:
  B.Readback{_, _, effects} = raw
  match effects:
    case Con{B.Write{to, B.Commit{}, book}, Con{B.Report{on, B.Changed{}}, Nil{}}}:
      Pair({to == X.to_offer(actual) : B.Offer}, Pair({on == X.to_offer(actual) : B.Offer},
        {book == X.snapshot(after, True{}) : B.Snapshot}))
    case _:
      Empty

def SignedLink(-d: P.Decision, -h: P.Height, -actual: P.Request, -after: P.Frame,
    +raw: B.Observation) -> Type:
  -episode = X.command_episode(d, h, actual)
  Pair(S.Current(episode), Pair(S.Prerequisites(episode), Pair((S.EqualHeight(episode) -> Empty),
    Pair(S.A2Conforms(episode, raw), ExactSignedChange(raw, actual, after)))))

def SignedObservation(command: P.CommandRead, -d: P.Decision, -h: P.Height,
    -actual: P.Request, -after: P.Frame) -> Type:
  match command:
    case P.NoCommandRead{}:
      Empty
    case P.SignedRead{raw}:
      SignedLink(d, h, actual, after, raw)

def CheckBoundHandOff(+d: P.Decision, -actual: P.Request, -write_at: P.Request,
    -report_at: P.Request, -after: P.Frame, -final_frame: P.Frame, command: P.CommandRead) -> Type:
  P.AtDecision{bound, _, draft, _, _, before, _, _} = d
  match draft:
    case P.NoHeight{}:
      Empty
    case P.Interpreted{+h}:
      Pair({actual == P.Apply{bound, h} : P.Request},
        Pair({write_at == actual : P.Request}, Pair({report_at == actual : P.Request},
          Pair({final_frame == after : P.Frame},
            Pair(FullCommit(before, after, h), SignedObservation(command, d, h, actual, after))))))

def ChangedTape(tape: List<&2, P.Effect>, d: P.Decision,
    -final_frame: P.Frame, command: P.CommandRead) -> Type:
  match tape:
    case Con{P.Handoff{actual}, Con{P.Publication{write_at, B.Commit{}, after},
        Con{P.Terminal{report_at, B.Changed{}}, Nil{}}}}:
      CheckBoundHandOff(d, actual, write_at, report_at, after, final_frame, command)
    case _:
      Empty

def Settled(-d: P.Decision, -tape: List<&2, P.Effect>,
    -command: P.CommandRead, -final_frame: P.Frame) -> Type:
  Or(Pair((MustDispatch(d) -> Empty),
        Pair({tape == Nil{} : List<&2, P.Effect>}, Pair({command == P.NoCommandRead{} : P.CommandRead},
             {final_frame == X.initial(d) : P.Frame}))),
     Pair(MustDispatch(d), ChangedTape(tape, d, final_frame, command)))

def U2Conforms(-d: P.Decision, observed: P.View) -> Type:
  P.Observed{widget, tape, command, +final_frame, badge} = observed
  Pair(Affordance(widget, d),
    Pair(Settled(d, tape, command, final_frame), BadgeRule(badge, final_frame)))
