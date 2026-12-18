import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ./common.bend as O
import ./admission.bend as D
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-height-math-step.bend as M
import ./proof-issuance-bound.bend as F
import ./proof-typed-step.bend as T
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-view.bend as V
import ./proof-roster-site.bend as Z
import ./proof-seed-roster.bend as Seed

def AllFacts(rows:List<&2,G.PairedMap>, +clock:Nat) -> Type:
  match rows:
    case Nil{}:
      Unit
    case head <> tail:
      Pair(Y.CellFacts(head,clock),AllFacts(tail,clock))

def NamesPair(+row:G.PairedMap) -> Type:
  Pair(G.NamedFrames(row),G.NamedFrames(row))

def combine_name_copies(-now:H.FramePair,-past:List<&2,H.FramePair>,-future:List<&2,H.FramePair>,
    -issued:List<&2,A.IssuedPair>,
    current:Pair(H.FrameNames(now,issued),H.FrameNames(now,issued)),
    early:Pair(H.ListNames(past,issued),H.ListNames(past,issued)),
    later:Pair(H.ListNames(future,issued),H.ListNames(future,issued))) ->
    Pair(Pair(H.FrameNames(now,issued),Pair(H.ListNames(past,issued),H.ListNames(future,issued))),
      Pair(H.FrameNames(now,issued),Pair(H.ListNames(past,issued),H.ListNames(future,issued)))):
  (n0,n1)=current
  (p0,p1)=early
  (f0,f1)=later
  ((n0,(p0,f0)),(n1,(p1,f1)))

def repeat_cell_names(+row:G.PairedMap, p:G.NamedFrames(row)) -> NamesPair(row):
  match row:
    case G.PairedCell{_,_,_,+now,+past,+future,+issued,_}:
      (current,(earlier,later))=p
      combine_name_copies(now,past,future,issued,H.repeat_frame_names(now,issued,current),
        V.duplicate_list_names(past,issued,earlier),V.duplicate_list_names(future,issued,later))

def SplitFacts(+rows:List<&2,G.PairedMap>,clock:Nat) -> Type:
  Pair(V.RosterNames(rows),AllFacts(rows,clock))

def attach_copied_facts(-head:G.PairedMap,-tail:List<&2,G.PairedMap>,-clock:Nat,
    h:NamesPair(head), current_bound:Y.ClockAt(head,clock), rest:SplitFacts(tail,clock)) ->
    SplitFacts(head<>tail,clock):
  (for_view,for_future)=h
  (names,facts)=rest
  ((for_view,names),((for_future,current_bound),facts))

def names_and_facts(+rows:List<&2,G.PairedMap>,+clock:Nat,invariant:AllFacts(rows,clock)) ->
    SplitFacts(rows,clock):
  match rows:
    case Nil{}:
      (Unit{},Unit{})
    case +head <> +tail:
      ((here,above),there)=invariant
      attach_copied_facts(head,tail,clock,repeat_cell_names(head,here),above,names_and_facts(tail,clock,there))

def start_facts(+seeds:List<&2,K.SeedMap>, +sets:List<&2,O.AllowedMap>) ->
    AllFacts(Seed.paired_seeds(seeds,sets),0n):
  match seeds sets:
    case K.InitMap{_,_,_} <> tail O.Allowed{_,_} <> rest:
      (( (A.added_names(0n,0n,Nil{}),(Unit{},Unit{})),({==}, Unit{}) ),start_facts(tail,rest))
    case Nil{} Nil{}:
      Unit{}
    case Nil{} O.Allowed{_,_} <> _:
      Unit{}
    case K.InitMap{_,_,_} <> _ Nil{}:
      Unit{}

def OtherFacts(site:Z.RosterSite,+clock:Nat) -> Type:
  match site:
    case Z.AtFront{_,others}:
      AllFacts(others,clock)
    case Z.SkipPeer{peer,inside}:
      Pair(Y.CellFacts(peer,clock),OtherFacts(inside,clock))

def HitFacts(+site:Z.RosterSite,+clock:Nat) -> Type:
  Pair(Y.CellFacts(Z.located(site),clock),OtherFacts(site,clock))

def on_path_rest(-peer:G.PairedMap,-site:Z.RosterSite,-clock:Nat, earlier:Y.CellFacts(peer,clock),
    tail:HitFacts(site,clock)) -> HitFacts(Z.SkipPeer{peer,site},clock):
  (chosen,other)=tail
  (chosen,(earlier,other))

def split_site_facts(+site:Z.RosterSite,+clock:Nat,facts:AllFacts(Z.site_rows(site),clock)) ->
    HitFacts(site,clock):
  match site:
    case Z.AtFront{_,_}:
      facts
    case Z.SkipPeer{+peer,+inside}:
      (before,rest)=facts
      on_path_rest(peer,inside,clock,before,split_site_facts(inside,clock,rest))

def raise_peers(+s:C.CursorStatus,+rows:List<&2,G.PairedMap>,+clock:Nat,facts:AllFacts(rows,clock)) ->
    AllFacts(rows,T.next_clock(s,clock)):
  match rows:
    case Nil{}:
      Unit{}
    case +peer <> +rest:
      (first,others)=facts
      (Y.passive_peer(s,peer,clock,first),raise_peers(s,rest,clock,others))

def join_updated_site(+site:Z.RosterSite,+new:G.PairedMap,+s:C.CursorStatus,+clock:Nat,
    chosen:Y.CellFacts(new,T.next_clock(s,clock)), other:OtherFacts(site,clock)) ->
    AllFacts(Z.insert_at(site,new),T.next_clock(s,clock)):
  match site:
    case Z.AtFront{_,+tail}:
      (chosen,raise_peers(s,tail,clock,other))
    case Z.SkipPeer{+peer,+steps}:
      (before,later)=other
      (Y.passive_peer(s,peer,clock,before),join_updated_site(steps,new,s,clock,chosen,later))

def finish_facts(+site:Z.RosterSite,+edit:K.Edit,+clock:Nat,facts:HitFacts(site,clock)) ->
    AllFacts(Z.insert_at(site,G.moved_map(T.local(Z.located(site),edit,1n+clock))),
      T.next_clock(T.move_status(T.local(Z.located(site),edit,1n+clock)),clock)):
  (chosen,others)=facts
  +cell=Z.located(site)
  +motion=T.local(cell,edit,1n+clock)
  join_updated_site(site,G.moved_map(motion),T.move_status(motion),clock,Y.local_reachable(cell,edit,clock,chosen),others)
