import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../wall-height-160/approved/apply_port.bend as P
import ./composition.bend as S
import ./reference.bend as R
import ./proof-step-invariants.bend as I
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-view.bend as V

# A proof witness of one location in each common-order roster. This is not
# one model operating on the other model's state and never replaces a lookup.
type RosterSite is Data:
  AtFront{selected: G.PairedMap, following: List<&2,G.PairedMap>}
  SkipPeer{before: G.PairedMap, deeper: RosterSite}

def located(site: RosterSite) -> G.PairedMap:
  match site:
    case AtFront{m,_}:
      m
    case SkipPeer{_,rest}:
      located(rest)

def site_rows(site: RosterSite) -> List<&2,G.PairedMap>:
  match site:
    case AtFront{m,xs}:
      m <> xs
    case SkipPeer{peer,xs}:
      peer <> site_rows(xs)

def revise_site(site: RosterSite, new: G.PairedMap) -> RosterSite:
  match site:
    case AtFront{_,xs}:
      AtFront{new,xs}
    case SkipPeer{peer,xs}:
      SkipPeer{peer,revise_site(xs,new)}

def insert_at(site: RosterSite,new: G.PairedMap) -> List<&2,G.PairedMap>:
  site_rows(revise_site(site,new))

def sheets(rows: List<&2,G.PairedMap>) -> List<&2,S.Sheet>:
  V.sheets(rows)

def cursors(rows: List<&2,G.PairedMap>) -> List<&2,C.CursorMap>:
  V.cursors(rows)

def ghosts(rows: List<&2,G.PairedMap>) -> List<&2,R.Ghost>:
  V.ghosts(rows)

def ScopedSite(site: RosterSite, +key: Nat) -> Type:
  match site:
    case AtFront{+cell,tail}:
      Pair({Nat.is_eq(G.key_of(cell),key) == True{} : Bool}, {V.known(tail,key) == False{} : Bool})
    case SkipPeer{peer,rest}:
      Pair({Nat.is_eq(G.key_of(peer),key) == False{} : Bool}, ScopedSite(rest,key))

def Location(-rows: List<&2,G.PairedMap>, key: Nat) -> Type:
  &pos: RosterSite -> Pair({site_rows(pos) == rows : List<&2,G.PairedMap>}, ScopedSite(pos,key))

def no_matching_peer(+head: G.PairedMap, +tail: List<&2,G.PairedMap>, +key: Nat,
    match_key: {Nat.is_eq(G.key_of(head),key) == True{} : Bool},
    unique: {V.unique(head <> tail) == True{} : Bool}) ->
    {V.known(tail,key) == False{} : Bool}:
  +own = G.key_of(head)
  +here = V.known(tail,own)
  -later = V.unique(tail)
  Equal.trans(Bool,V.known(tail,key),here,False{},
    Equal.cong(Nat,Bool,k=>V.known(tail,k),key,own,Equal.sym(Nat,own,key,F.natEqSound(own,key,match_key))),
    F.not_true_is_false(here,F.and_first(Bool.not(here),later,unique)))

def prepend_location(+head: G.PairedMap, -tail: List<&2,G.PairedMap>, -key: Nat,
    miss: {Nat.is_eq(G.key_of(head),key) == False{} : Bool}, rest: Location(tail,key)) ->
    Location(head <> tail,key):
  (+pos,(same,path)) = rest
  (SkipPeer{head,pos},
    (Equal.cong(List<&2,G.PairedMap>,List<&2,G.PairedMap>,rows=>head <> rows,site_rows(pos),tail,same),
      (miss,path)))

def choose_location(+hit: Bool, +head: G.PairedMap, +tail: List<&2,G.PairedMap>, +key: Nat,
    cmp: {Nat.is_eq(G.key_of(head),key) == hit : Bool},
    found: {Bool.or(hit,V.known(tail,key)) == True{} : Bool},
    unique: {V.unique(head <> tail) == True{} : Bool},
    later: {V.known(tail,key) == True{} : Bool} -> {V.unique(tail) == True{} : Bool} -> Location(tail,key)) ->
    Location(head <> tail,key):
  match hit:
    case True{}:
      -test = Nat.is_eq(G.key_of(head),key)
      H.use_repeat({test == True{} : Bool},Location(head <> tail,key),
        first=>other=>(AtFront{head,tail},({==},(first,no_matching_peer(head,tail,key,other,unique)))),
        H.duplicate_bit_equality(test,True{},cmp))
    case False{}:
      prepend_location(head,tail,key,cmp,later(found,F.and_last(Bool.not(V.known(tail,G.key_of(head))),
        V.unique(tail),unique)))

def locate_roster(+rows: List<&2,G.PairedMap>, +key: Nat,
    found: {V.known(rows,key) == True{} : Bool}, unique: {V.unique(rows) == True{} : Bool}) -> Location(rows,key):
  match rows:
    case Nil{}:
      I.bool_clash(Location(rows,key),found)
    case +head <> +tail:
      choose_location(Nat.is_eq(G.key_of(head),key),head,tail,key,{==},found,unique,
        some=>no_dups=>locate_roster(tail,key,some,no_dups))

def selected_key(+site: RosterSite, +key: Nat, proof: ScopedSite(site,key)) ->
    {G.key_of(located(site)) == key : Nat}:
  match site:
    case AtFront{+m,_}:
      (hit,_) = proof
      F.natEqSound(G.key_of(m),key,hit)
    case SkipPeer{_,+rest}:
      (_,path) = proof
      selected_key(rest,key,path)

def sheet_test(+cell: G.PairedMap, -key: Nat, -bit: Bool,
    exact: {Nat.is_eq(G.key_of(cell),key) == bit : Bool}) ->
    {Nat.is_eq(S.key_of(G.sheet_of(cell)),key) == bit : Bool}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      exact

def cursor_test(+cell: G.PairedMap, +key: Nat, -bit: Bool,
    exact: {Nat.is_eq(G.key_of(cell),key) == bit : Bool}) ->
    {Nat.is_eq(key,C.map_key(G.cursor_of(cell))) == bit : Bool}:
  match cell:
    case G.PairedCell{k,_,_,_,_,_,_,_}:
      Equal.trans(Bool,Nat.is_eq(key,k),Nat.is_eq(k,key),bit,F.natEqComm(key,k),exact)

def find_at_site(+site: RosterSite, +key: Nat, proof: ScopedSite(site,key)) ->
    {S.find_sheet(sheets(site_rows(site)),key) == Some{G.sheet_of(located(site))} : Maybe<&2,S.Sheet>}:
  match site:
    case AtFront{+cell,+tail}:
      (hit,_) = proof
      -one = G.sheet_of(cell)
      -test = Nat.is_eq(S.key_of(one),key)
      Equal.cong(Bool,Maybe<&2,S.Sheet>,pre=>S.pick(pre,one,S.find_sheet(sheets(tail),key)),
        test,True{},sheet_test(cell,key,True{},hit))
    case SkipPeer{+peer,+rest}:
      (miss,inner) = proof
      -one = G.sheet_of(peer)
      -test = Nat.is_eq(S.key_of(one),key)
      -later = S.find_sheet(sheets(site_rows(rest)),key)
      -goal = {Some{G.sheet_of(located(rest))} : Maybe<&2,S.Sheet>}
      Equal.trans(Maybe<&2,S.Sheet>,S.pick(test,one,later),later,goal,
        Equal.cong(Bool,Maybe<&2,S.Sheet>,pre=>S.pick(pre,one,later),test,False{},sheet_test(peer,key,False{},miss)),
        find_at_site(rest,key,inner))

def seq_cong(-T: Data, -u: T, -v: T, -before: List<&2,T>,-after: List<&2,T>,
    ith: {u == v : T}, remainder: {before == after : List<&2,T>}) -> {u <> before == v <> after : List<&2,T>}:
  %ith : {u <> before == _ <> after : List<&2,T>}
  %remainder : {u <> before == u <> _ : List<&2,T>}
  {==}

def no_replace_at_peers(+rows: List<&2,G.PairedMap>, +key: Nat, +new: P.Snapshot,
    no: {V.known(rows,key)==False{} : Bool}) ->
    {S.replace(sheets(rows),key,new)==sheets(rows) : List<&2,S.Sheet>}:
  match rows:
    case Nil{}:
      {==}
    case +peer <> +tail:
      +test = Nat.is_eq(G.key_of(peer),key)
      -others = V.known(tail,key)
      -s = G.sheet_of(peer)
      -hit = Nat.is_eq(S.key_of(s),key)
      -out = {S.replace(sheets(rows),key,new)==sheets(rows) : List<&2,S.Sheet>}
      H.use_repeat({Bool.or(test,others)==False{} : Bool},out,
        for_head=>for_tail=>seq_cong(S.Sheet,S.keep_or_set(hit,s,new),s,S.replace(sheets(tail),key,new),sheets(tail),
          Equal.cong(Bool,S.Sheet,cmp=>S.keep_or_set(cmp,s,new),hit,False{},
            sheet_test(peer,key,False{},F.or_first_false(test,others,for_head))),
          no_replace_at_peers(tail,key,new,F.or_last_false(test,others,for_tail))),
        H.duplicate_bit_equality(Bool.or(test,others),False{},no))

def replace_same_static(+old: G.PairedMap, +new: G.PairedMap,
    exact: {Y.static_of(new)==Y.static_of(old) : Y.StaticCell}) ->
    {S.keep_or_set(True{},G.sheet_of(old),G.book_of(new)) == G.sheet_of(new) : S.Sheet}:
  match old new:
    case G.PairedCell{_,_,_,_,_,_,_,_} G.PairedCell{_,_,_,_,_,_,_,_}:
      -book = G.book_of(new)
      -first = Y.static_of(old)
      -second = Y.static_of(new)
      Equal.cong(Y.StaticCell,S.Sheet,info=>S.WithBook{Y.fixed_key(info),S.heights(Y.fixed_values(info)),book},
        first,second,Equal.sym(Y.StaticCell,second,first,exact))

def replace_at_site(+site: RosterSite, +key: Nat, +new: G.PairedMap, path: ScopedSite(site,key),
    fixed: {Y.static_of(new)==Y.static_of(located(site)) : Y.StaticCell}) ->
    {S.replace(sheets(site_rows(site)),key,G.book_of(new))==sheets(insert_at(site,new)) : List<&2,S.Sheet>}:
  match site:
    case AtFront{+before,+rest}:
      (hit,absent)=path
      -head = G.sheet_of(before)
      -b = G.book_of(new)
      -x = Nat.is_eq(S.key_of(head),key)
      seq_cong(S.Sheet,S.keep_or_set(x,head,b),G.sheet_of(new),S.replace(sheets(rest),key,b),sheets(rest),
        Equal.trans(S.Sheet,S.keep_or_set(x,head,b),S.keep_or_set(True{},head,b),G.sheet_of(new),
          Equal.cong(Bool,S.Sheet,actual=>S.keep_or_set(actual,head,b),x,True{},sheet_test(before,key,True{},hit)),
          replace_same_static(before,new,fixed)),
        no_replace_at_peers(rest,key,G.book_of(new),absent))
    case SkipPeer{+peer,+rest}:
      (miss,inner)=path
      -head = G.sheet_of(peer)
      -b = G.book_of(new)
      -x = Nat.is_eq(S.key_of(head),key)
      seq_cong(S.Sheet,S.keep_or_set(x,head,b),head,S.replace(sheets(site_rows(rest)),key,b),
        sheets(insert_at(rest,new)),
        Equal.cong(Bool,S.Sheet,actual=>S.keep_or_set(actual,head,b),x,False{},sheet_test(peer,key,False{},miss)),
        replace_at_site(rest,key,new,inner,fixed))

def plug_actual(+next: G.PairedMap, -status: C.CursorStatus, -peers: List<&2,C.CursorMap>) ->
    {Q.plug_target(C.target_reply(status,G.cursor_of(next)),peers) ==
      Some{Q.ChangedRoster{status,G.cursor_of(next) <> peers}} : Maybe<&2,Q.RosterEffect>}:
  match next:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def visit_at_site(+site: RosterSite, +key: Nat, +op: C.BoundCursorAction, +status: C.CursorStatus,
    +new: G.PairedMap, path: ScopedSite(site,key),
    effect: {C.expected_target(G.cursor_of(located(site)),op)==C.target_reply(status,G.cursor_of(new)) : C.TargetEffect}) ->
    {Q.reference_visit(cursors(site_rows(site)),key,op) ==
      Some{Q.ChangedRoster{status,cursors(insert_at(site,new))}} : Maybe<&2,Q.RosterEffect>}:
  match site:
    case AtFront{+before,+rest}:
      (hit,_)=path
      -head=G.cursor_of(before)
      -tail=cursors(rest)
      -x=Nat.is_eq(key,C.map_key(head))
      -other=Q.reference_visit(tail,key,op)
      -next=C.target_reply(status,G.cursor_of(new))
      -got=C.expected_target(head,op)
      -a=Q.visit_branch(x,head,op,tail,other)
      -b=Q.plug_target(got,tail)
      -c=Q.plug_target(next,tail)
      -d={Some{Q.ChangedRoster{status,cursors(insert_at(site,new))}} : Maybe<&2,Q.RosterEffect>}
      Equal.trans(Maybe<&2,Q.RosterEffect>,a,b,d,
        Equal.cong(Bool,Maybe<&2,Q.RosterEffect>,flag=>Q.visit_branch(flag,head,op,tail,other),x,True{},
          cursor_test(before,key,True{},hit)),
        Equal.trans(Maybe<&2,Q.RosterEffect>,b,c,d,
          Equal.cong(C.TargetEffect,Maybe<&2,Q.RosterEffect>,e=>Q.plug_target(e,tail),got,next,effect),
          plug_actual(new,status,tail)))
    case SkipPeer{+peer,+rest}:
      (miss,inner)=path
      -head=G.cursor_of(peer)
      -tail=cursors(site_rows(rest))
      -x=Nat.is_eq(key,C.map_key(head))
      -other=Q.reference_visit(tail,key,op)
      -next={Some{Q.ChangedRoster{status,cursors(insert_at(rest,new))}} : Maybe<&2,Q.RosterEffect>}
      -a=Q.visit_branch(x,head,op,tail,other)
      -b=Q.keep_left(other,head)
      -c=Q.keep_left(next,head)
      Equal.trans(Maybe<&2,Q.RosterEffect>,a,b,c,
        Equal.cong(Bool,Maybe<&2,Q.RosterEffect>,flag=>Q.visit_branch(flag,head,op,tail,other),
          x,False{},cursor_test(peer,key,False{},miss)),
        Equal.cong(Maybe<&2,Q.RosterEffect>,Maybe<&2,Q.RosterEffect>,result=>Q.keep_left(result,head),
          other,next,visit_at_site(rest,key,op,status,new,inner,effect)))
