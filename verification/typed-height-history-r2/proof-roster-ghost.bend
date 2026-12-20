import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./reference.bend as R
import ./common.bend as O
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-height-math-step.bend as M
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-site.bend as Z
import ./proof-roster-view.bend as V

def reference_row_view(cell: G.PairedMap) -> K.MapView:
  V.right_map(cell)

def map_views(rows: List<&2,G.PairedMap>) -> List<&2,K.MapView>:
  V.right_maps(rows)

def reference_world(+active: Nat, clock: Nat, rows: List<&2,G.PairedMap>) -> Q.EpisodeState:
  Q.RunningEpisode{active,active,1n+clock,Z.cursors(rows)}

def snapshot_is_projected(-active: Nat, -clock: Nat, +rows: List<&2,G.PairedMap>) ->
    {R183.snapshot(Q.snapshot(reference_world(active,clock,rows))) ==
      K.ActiveSnapshot{active,map_views(rows)} : K.Snapshot}:
  Equal.cong(List<&2,K.MapView>,K.Snapshot,views=>K.ActiveSnapshot{active,views},
    K.map_data(C.MapCursorReadback,K.MapView,R183.map_view,C.readback_peers(Z.cursors(rows))),
    map_views(rows),V.snapshot_maps_agree(rows))

def raw_right(cell: G.PairedMap) -> List<&2,Nat>:
  A.raw_ledgers(M.paired_issued(cell),False{})

def map_view_key(+cell: G.PairedMap) -> {R.map_key(reference_row_view(cell)) == G.key_of(cell) : Nat}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def current_selector(+cell: G.PairedMap, +tail: List<&2,K.MapView>, +key: Nat) ->
    {R.current_for(reference_row_view(cell) <> tail,key) ==
      R.prefer_frame(Nat.is_eq(key,G.key_of(cell)),H.ReferenceFrame(M.current_pair(cell)),R.current_for(tail,key)) :
      Maybe<&2,K.Frame>}:
  match cell:
    case G.PairedCell{_,_,_,H.AlignedFrame{_,_,_,_},_,_,_,_}:
      {==}

def current_pref(+cell: G.PairedMap,+tail: List<&2,K.MapView>,+key:Nat,+flag:Bool,
    valid: {Nat.is_eq(G.key_of(cell),key)==flag : Bool}) ->
    {R.current_for(reference_row_view(cell) <> tail,key) ==
      R.prefer_frame(flag,H.ReferenceFrame(M.current_pair(cell)),R.current_for(tail,key)) : Maybe<&2,K.Frame>}:
  -look = R.current_for(tail,key)
  -frame = H.ReferenceFrame(M.current_pair(cell))
  -test = Nat.is_eq(key,G.key_of(cell))
  -flip = Nat.is_eq(G.key_of(cell),key)
  Equal.trans(Maybe<&2,K.Frame>,R.current_for(reference_row_view(cell) <> tail,key),R.prefer_frame(test,frame,look),
    R.prefer_frame(flag,frame,look),current_selector(cell,tail,key),
    Equal.cong(Bool,Maybe<&2,K.Frame>,b=>R.prefer_frame(b,frame,look),test,flag,
      Equal.trans(Bool,test,flip,flag,F.natEqComm(key,G.key_of(cell)),valid)))

def check_current_at_site(+site: Z.RosterSite, +key: Nat, path: Z.ScopedSite(site,key)) ->
    {R.current_for(map_views(Z.site_rows(site)),key) == Some{H.ReferenceFrame(M.current_pair(Z.located(site)))} :
      Maybe<&2,K.Frame>}:
  match site:
    case Z.AtFront{+cell,+tail}:
      (hit,_) = path
      current_pref(cell,map_views(tail),key,True{},hit)
    case Z.SkipPeer{+peer,+rest}:
      (miss,inside) = path
      +tail = map_views(Z.site_rows(rest))
      -first = map_views(Z.site_rows(site))
      -goal = {Some{H.ReferenceFrame(M.current_pair(Z.located(site)))} : Maybe<&2,K.Frame>}
      Equal.trans(Maybe<&2,K.Frame>,R.current_for(first,key),R.current_for(tail,key),goal,
        current_pref(peer,tail,key,False{},miss),check_current_at_site(rest,key,inside))

def replace_respects_route(+site: Z.RosterSite,+key:Nat,+new:G.PairedMap,path:Z.ScopedSite(site,key),
    account: {G.key_of(new)==G.key_of(Z.located(site)) : Nat}) -> Z.ScopedSite(Z.revise_site(site,new),key):
  match site:
    case Z.AtFront{+cell,_}:
      (hit,absent)=path
      -old = G.key_of(cell)
      -k = G.key_of(new)
      (Equal.trans(Bool,Nat.is_eq(k,key),Nat.is_eq(old,key),True{},
        Equal.cong(Nat,Bool,owner=>Nat.is_eq(owner,key),k,old,account),hit),absent)
    case Z.SkipPeer{_,+rest}:
      (miss,inside)=path
      (miss,replace_respects_route(rest,key,new,inside,account))

def new_is_selected(+site: Z.RosterSite,-new:G.PairedMap) -> {Z.located(Z.revise_site(site,new))==new : G.PairedMap}:
  match site:
    case Z.AtFront{_,_}:
      {==}
    case Z.SkipPeer{_,rest}:
      new_is_selected(rest,new)

def current_after_replacement(+site: Z.RosterSite,+key:Nat,+new:G.PairedMap,path:Z.ScopedSite(site,key),
    account: {G.key_of(new)==G.key_of(Z.located(site)) : Nat}) ->
    {R.current_for(map_views(Z.insert_at(site,new)),key) == Some{H.ReferenceFrame(M.current_pair(new))} :
      Maybe<&2,K.Frame>}:
  -revised = Z.revise_site(site,new)
  -found = Z.located(revised)
  -initial = R.current_for(map_views(Z.insert_at(site,new)),key)
  Equal.trans(Maybe<&2,K.Frame>,initial,Some{H.ReferenceFrame(M.current_pair(found))},
    Some{H.ReferenceFrame(M.current_pair(new))},
    check_current_at_site(Z.revise_site(site,new),key,replace_respects_route(site,key,new,path,account)),
    Equal.cong(G.PairedMap,Maybe<&2,K.Frame>,cell=>Some{H.ReferenceFrame(M.current_pair(cell))},
      found,new,new_is_selected(site,new)))

def copy_ghosts_among_unchanged(+site: Z.RosterSite,+new:G.PairedMap,
    same: {G.ghost_of(new)==G.ghost_of(Z.located(site)) : R.Ghost}) ->
    {Z.ghosts(Z.insert_at(site,new)) == Z.ghosts(Z.site_rows(site)) : List<&2,R.Ghost>}:
  match site:
    case Z.AtFront{+old,+rest}:
      Equal.cong(R.Ghost,List<&2,R.Ghost>,head=>head <> Z.ghosts(rest),G.ghost_of(new),G.ghost_of(old),same)
    case Z.SkipPeer{+peer,+rest}:
      Equal.cong(List<&2,R.Ghost>,List<&2,R.Ghost>,tail=>G.ghost_of(peer) <> tail,
        Z.ghosts(Z.insert_at(rest,new)),Z.ghosts(Z.site_rows(rest)),copy_ghosts_among_unchanged(rest,new,same))

def prepend_recorded_ghost(+head: R.Ghost, +earlier: Maybe<&2,List<&2,R.Ghost>>) ->
    Maybe<&2,List<&2,R.Ghost>>:
  do Maybe<&2,List<&2,R.Ghost>>:
    rest : List<&2,R.Ghost> <- earlier
    return head <> rest

def record_selector(+cell:G.PairedMap,+tail:List<&2,R.Ghost>,+key:Nat,+fresh:Nat) ->
    {R.record(G.ghost_of(cell) <> tail,key,fresh) ==
      R.record_or_keep(Nat.is_eq(key,G.key_of(cell)),G.key_of(cell),fresh,raw_right(cell),
        tail,R.record(tail,key,fresh)) : Maybe<&2,List<&2,R.Ghost>>}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def record_preference(+cell:G.PairedMap,+tail:List<&2,R.Ghost>,+key:Nat,+fresh:Nat,+flag:Bool,
    cmp: {Nat.is_eq(G.key_of(cell),key)==flag : Bool}) ->
    {R.record(G.ghost_of(cell) <> tail,key,fresh) ==
      R.record_or_keep(flag,G.key_of(cell),fresh,raw_right(cell),tail,R.record(tail,key,fresh)) :
      Maybe<&2,List<&2,R.Ghost>>}:
  +pos = G.key_of(cell)
  -x = Nat.is_eq(key,pos)
  -y = Nat.is_eq(pos,key)
  -raw = raw_right(cell)
  -prior = R.record(tail,key,fresh)
  -first = R.record(G.ghost_of(cell) <> tail,key,fresh)
  -partial = R.record_or_keep(x,pos,fresh,raw,tail,prior)
  -next = R.record_or_keep(flag,pos,fresh,raw,tail,prior)
  Equal.trans(Maybe<&2,List<&2,R.Ghost>>,first,partial,next,record_selector(cell,tail,key,fresh),
    Equal.cong(Bool,Maybe<&2,List<&2,R.Ghost>>,hit=>R.record_or_keep(hit,pos,fresh,raw,tail,prior),x,flag,
      Equal.trans(Bool,x,y,flag,F.natEqComm(key,pos),cmp)))

def skip_ghost_form(+prior: Maybe<&2,List<&2,R.Ghost>>, -who: Nat,-fresh: Nat,
    +raw: List<&2,Nat>, -tail: List<&2,R.Ghost>) ->
    {R.record_or_keep(False{},who,fresh,raw,tail,prior) ==
      prepend_recorded_ghost(R.IssuedAt{who,raw},prior) : Maybe<&2,List<&2,R.Ghost>>}:
  match prior:
    case Some{_}:
      {==}
    case None{}:
      {==}

def transport_ghost_records(+peer: G.PairedMap, -before: Maybe<&2,List<&2,R.Ghost>>,
    -after: Maybe<&2,List<&2,R.Ghost>>, change: {before==after : Maybe<&2,List<&2,R.Ghost>>}) ->
    {prepend_recorded_ghost(R.IssuedAt{G.key_of(peer),raw_right(peer)},before) ==
      prepend_recorded_ghost(G.ghost_of(peer),after) : Maybe<&2,List<&2,R.Ghost>>}:
  match peer:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      Equal.cong(Maybe<&2,List<&2,R.Ghost>>,Maybe<&2,List<&2,R.Ghost>>,
        step=>prepend_recorded_ghost(G.ghost_of(peer),step),before,after,change)

# The ghost write is derived from the actual reference changed frame and
# recording operation; bookkeeping is never rebuilt from retained history.
def record_at_site(+site: Z.RosterSite,+key:Nat,+fresh:Nat,+new:G.PairedMap,path:Z.ScopedSite(site,key),
    absent: {O.member(raw_right(Z.located(site)),fresh)==False{} : Bool},
    updated: {G.ghost_of(new)==R.IssuedAt{G.key_of(Z.located(site)),fresh <> raw_right(Z.located(site))} : R.Ghost}) ->
    {R.record(Z.ghosts(Z.site_rows(site)),key,fresh) == Some{Z.ghosts(Z.insert_at(site,new))} :
      Maybe<&2,List<&2,R.Ghost>>}:
  match site:
    case Z.AtFront{+cell,+rest}:
      (hit,_)=path
      -old = raw_right(cell)
      -owner = G.key_of(cell)
      +others = Z.ghosts(rest)
      -first = R.record(G.ghost_of(cell) <> others,key,fresh)
      -second = R.finish_fresh(O.member(old,fresh),owner,fresh,old,others)
      -third = {Some{R.IssuedAt{owner,fresh <> old} <> others} : Maybe<&2,List<&2,R.Ghost>>}
      -goal = {Some{G.ghost_of(new) <> others} : Maybe<&2,List<&2,R.Ghost>>}
      Equal.trans(Maybe<&2,List<&2,R.Ghost>>,first,second,goal,record_preference(cell,others,key,fresh,True{},hit),
        Equal.trans(Maybe<&2,List<&2,R.Ghost>>,second,third,goal,
          Equal.cong(Bool,Maybe<&2,List<&2,R.Ghost>>,b=>R.finish_fresh(b,owner,fresh,old,others),
            O.member(old,fresh),False{},absent),
          Equal.cong(R.Ghost,Maybe<&2,List<&2,R.Ghost>>,row=>Some{row <> others},
            R.IssuedAt{owner,fresh <> old},G.ghost_of(new),Equal.sym(R.Ghost,G.ghost_of(new),
              R.IssuedAt{owner,fresh <> old},updated))))
    case Z.SkipPeer{+peer,+rest}:
      (miss,inner)=path
      +raw=raw_right(peer)
      -owner=G.key_of(peer)
      +tail=Z.ghosts(Z.site_rows(rest))
      -later=R.record(tail,key,fresh)
      -first=R.record(G.ghost_of(peer) <> tail,key,fresh)
      -second=R.record_or_keep(False{},owner,fresh,raw,tail,later)
      -third=prepend_recorded_ghost(R.IssuedAt{owner,raw},later)
      -goal={Some{G.ghost_of(peer) <> Z.ghosts(Z.insert_at(rest,new))} : Maybe<&2,List<&2,R.Ghost>>}
      Equal.trans(Maybe<&2,List<&2,R.Ghost>>,first,second,goal,
        record_preference(peer,tail,key,fresh,False{},miss),
        Equal.trans(Maybe<&2,List<&2,R.Ghost>>,second,third,goal,skip_ghost_form(R.record(tail,key,fresh),owner,fresh,raw,tail),
          transport_ghost_records(peer,later,Some{Z.ghosts(Z.insert_at(rest,new))},
            record_at_site(rest,key,fresh,new,inner,absent,updated))))

