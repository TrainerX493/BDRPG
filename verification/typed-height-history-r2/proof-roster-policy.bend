import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ./common.bend as O
import ./admission.bend as D
import ./proof-step-invariants.bend as I
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-typed-step.bend as T
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-view.bend as V
import ./proof-roster-site.bend as Z

def catalogue(rows: List<&2,G.PairedMap>) -> List<&2,Y.StaticCell>:
  K.map_data(G.PairedMap,Y.StaticCell,Y.static_of,rows)

def fixed_allow(cell: Y.StaticCell) -> O.AllowedMap:
  Y.FixedCell{k,_,values} = cell
  O.Allowed{k,values}

def policies(catalog: List<&2,Y.StaticCell>) -> List<&2,O.AllowedMap>:
  K.map_data(Y.StaticCell,O.AllowedMap,fixed_allow,catalog)

def policies_of(rows: List<&2,G.PairedMap>) -> List<&2,O.AllowedMap>:
  policies(catalogue(rows))

def heights_ok(rows: List<&2,G.PairedMap>) -> Bool:
  match rows:
    case Nil{}:
      True{}
    case +head <> tail:
      Bool.and(D.valid_values(T.allowed_of(head),C.cursor_door(G.cursor_of(head))),heights_ok(tail))

def static_known(cells: List<&2,Y.StaticCell>, +k:Nat) -> Bool:
  match cells:
    case Nil{}:
      False{}
    case head <> tail:
      Bool.or(Nat.is_eq(Y.fixed_key(head),k),static_known(tail,k))

def static_unique(cells: List<&2,Y.StaticCell>) -> Bool:
  match cells:
    case Nil{}:
      True{}
    case head <> +tail:
      Bool.and(Bool.not(static_known(tail,Y.fixed_key(head))),static_unique(tail))

def static_height_bounds(cells: List<&2,Y.StaticCell>) -> Bool:
  match cells:
    case Nil{}:
      True{}
    case Y.FixedCell{_,d,a} <> tail:
      Bool.and(D.valid_values(a,d),static_height_bounds(tail))

def or_cong(-a: Bool,-b: Bool,-c: Bool,-d: Bool,l:{a==b:Bool},r:{c==d:Bool}) ->
    {Bool.or(a,c)==Bool.or(b,d) : Bool}:
  %l : {Bool.or(a,c)==Bool.or(_,d) : Bool}
  %r : {Bool.or(a,c)==Bool.or(a,_) : Bool}
  {==}

def and_cong(-a: Bool,-b: Bool,-c: Bool,-d: Bool,l:{a==b:Bool},r:{c==d:Bool}) ->
    {Bool.and(a,c)==Bool.and(b,d) : Bool}:
  %l : {Bool.and(a,c)==Bool.and(_,d) : Bool}
  %r : {Bool.and(a,c)==Bool.and(a,_) : Bool}
  {==}

def and_pair(+a:Bool,-b:Bool,l:{a==True{}:Bool},r:{b==True{}:Bool}) ->
    {Bool.and(a,b)==True{} : Bool}:
  %Equal.sym(Bool,a,True{},l): {Bool.and(_,b)==True{} : Bool}
  r

def known_shape(+rows: List<&2,G.PairedMap>, +key:Nat) ->
    {V.known(rows,key)==static_known(catalogue(rows),key) : Bool}:
  match rows:
    case Nil{}:
      {==}
    case +head <> +tail:
      -own=G.key_of(head)
      -profile=Y.fixed_key(Y.static_of(head))
      or_cong(Nat.is_eq(own,key),Nat.is_eq(profile,key),V.known(tail,key),static_known(catalogue(tail),key),
        Equal.cong(Nat,Bool,x=>Nat.is_eq(x,key),own,profile,Equal.sym(Nat,profile,own,Y.shape_key(head))),
        known_shape(tail,key))

def unique_shape(+rows: List<&2,G.PairedMap>) -> {V.unique(rows)==static_unique(catalogue(rows)) : Bool}:
  match rows:
    case Nil{}:
      {==}
    case +head <> +tail:
      +own=G.key_of(head)
      +profile=Y.fixed_key(Y.static_of(head))
      -original=V.known(tail,own)
      -middle=static_known(catalogue(tail),own)
      -static=static_known(catalogue(tail),profile)
      k = Equal.trans(Bool,original,middle,static,known_shape(tail,own),
        Equal.cong(Nat,Bool,key=>static_known(catalogue(tail),key),own,profile,
          Equal.sym(Nat,profile,own,Y.shape_key(head))))
      and_cong(Bool.not(original),Bool.not(static),V.unique(tail),static_unique(catalogue(tail)),
        Equal.cong(Bool,Bool,Bool.not,original,static,k),unique_shape(tail))

def current_policy_shape(+head: G.PairedMap) ->
    {D.valid_values(T.allowed_of(head),C.cursor_door(G.cursor_of(head))) ==
      D.valid_values(Y.fixed_values(Y.static_of(head)),Y.fixed_door(Y.static_of(head))) : Bool}:
  match head:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def bounds_shape(+rows: List<&2,G.PairedMap>) ->
    {heights_ok(rows)==static_height_bounds(catalogue(rows)) : Bool}:
  match rows:
    case Nil{}:
      {==}
    case G.PairedCell{+k,+d,+v,+n,+p,+f,+i,+u} <> +tail:
      +head={G.PairedCell{k,d,v,n,p,f,i,u} : G.PairedMap}
      -a=D.valid_values(v,d)
      and_cong(a,a,heights_ok(tail),static_height_bounds(catalogue(tail)),{==},bounds_shape(tail))

def changed_catalogue(+site: Z.RosterSite, +new: G.PairedMap,
    fixed: {Y.static_of(new)==Y.static_of(Z.located(site)) : Y.StaticCell}) ->
    {catalogue(Z.insert_at(site,new))==catalogue(Z.site_rows(site)) : List<&2,Y.StaticCell>}:
  match site:
    case Z.AtFront{+old,+rest}:
      Equal.cong(Y.StaticCell,List<&2,Y.StaticCell>,cell=>cell<>catalogue(rest),Y.static_of(new),Y.static_of(old),fixed)
    case Z.SkipPeer{+peer,+rest}:
      Equal.cong(List<&2,Y.StaticCell>,List<&2,Y.StaticCell>,tail=>Y.static_of(peer)<>tail,
        catalogue(Z.insert_at(rest,new)),catalogue(Z.site_rows(rest)),changed_catalogue(rest,new,fixed))

def allowed_shape_head(+cell:G.PairedMap) ->
    {fixed_allow(Y.static_of(cell)) == O.Allowed{G.key_of(cell),T.allowed_of(cell)} : O.AllowedMap}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def permit_cons(+cell:G.PairedMap,+tail:List<&2,G.PairedMap>,+key:Nat,+h:U32) ->
    {D.permitted(policies_of(cell <> tail),key,h) ==
      Bool.or(Bool.and(Nat.is_eq(G.key_of(cell),key),D.has_height(T.allowed_of(cell),h)),
        D.permitted(policies_of(tail),key,h)) : Bool}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def impossible_policy_key(+rows:List<&2,G.PairedMap>,+key:Nat,+h:U32,
    absent:{V.known(rows,key)==False{}:Bool}) -> {D.permitted(policies_of(rows),key,h)==False{} : Bool}:
  match rows:
    case Nil{}:
      {==}
    case +head <> +tail:
      +local=Nat.is_eq(G.key_of(head),key)
      -next=V.known(tail,key)
      -p=D.has_height(T.allowed_of(head),h)
      -other=D.permitted(policies_of(tail),key,h)
      -out={D.permitted(policies_of(rows),key,h)==False{} : Bool}
      H.use_repeat({Bool.or(local,next)==False{} : Bool},out,for_key=>for_tail=>
        Equal.trans(Bool,D.permitted(policies_of(rows),key,h),Bool.or(Bool.and(local,p),other),
          False{},permit_cons(head,tail,key,h),
          Equal.trans(Bool,Bool.or(Bool.and(local,p),other),other,False{},
            Equal.cong(Bool,Bool,b=>Bool.or(Bool.and(b,p),other),local,False{},F.or_first_false(local,next,for_key)),
            impossible_policy_key(tail,key,h,F.or_last_false(local,next,for_tail)))),
        H.duplicate_bit_equality(Bool.or(local,next),False{},absent))

def only_true_left(+a:Bool, truth:{Bool.or(a,False{})==True{}:Bool}) -> {a==True{}:Bool}:
  match a:
    case True{}:
      {==}
    case False{}:
      I.bool_clash({a==True{}:Bool},truth)

def permit_here(+cell:G.PairedMap,+tail:List<&2,G.PairedMap>,+key:Nat,+height:U32,
    hit:{Nat.is_eq(G.key_of(cell),key)==True{}:Bool}, absent:{V.known(tail,key)==False{}:Bool},
    permit:{D.permitted(policies_of(cell<>tail),key,height)==True{}:Bool}) ->
    {D.has_height(T.allowed_of(cell),height)==True{} : Bool}:
  +matches=Nat.is_eq(G.key_of(cell),key)
  +has=D.has_height(T.allowed_of(cell),height)
  -later=D.permitted(policies_of(tail),key,height)
  -whole=D.permitted(policies_of(cell<>tail),key,height)
  -mid=Bool.or(Bool.and(matches,has),later)
  -after=Bool.or(has,later)
  -no_peer=Bool.or(has,False{})
  a=permit_cons(cell,tail,key,height)
  b=Equal.cong(Bool,Bool,v=>Bool.or(Bool.and(v,has),later),matches,True{},hit)
  c=Equal.cong(Bool,Bool,v=>Bool.or(has,v),later,False{},impossible_policy_key(tail,key,height,absent))
  only_true_left(has,Equal.trans(Bool,no_peer,whole,True{},
    Equal.sym(Bool,whole,no_peer,Equal.trans(Bool,whole,mid,no_peer,a,Equal.trans(Bool,mid,after,no_peer,b,c))),permit))

def permit_skip(+cell:G.PairedMap,+tail:List<&2,G.PairedMap>,+key:Nat,+h:U32,
    miss:{Nat.is_eq(G.key_of(cell),key)==False{}:Bool},
    permit:{D.permitted(policies_of(cell<>tail),key,h)==True{}:Bool}) ->
    {D.permitted(policies_of(tail),key,h)==True{}:Bool}:
  -first=D.permitted(policies_of(cell<>tail),key,h)
  -test=Nat.is_eq(G.key_of(cell),key)
  -has=D.has_height(T.allowed_of(cell),h)
  -rest=D.permitted(policies_of(tail),key,h)
  -mid=Bool.or(Bool.and(test,has),rest)
  Equal.trans(Bool,rest,first,True{},
    Equal.sym(Bool,first,rest,Equal.trans(Bool,first,mid,rest,permit_cons(cell,tail,key,h),
      Equal.cong(Bool,Bool,v=>Bool.or(Bool.and(v,has),rest),test,False{},miss))),permit)

def permitted_site_value(+site:Z.RosterSite,+key:Nat,+h:U32,path:Z.ScopedSite(site,key),
    yes:{D.permitted(policies_of(Z.site_rows(site)),key,h)==True{}:Bool}) ->
    {D.has_height(T.allowed_of(Z.located(site)),h)==True{}:Bool}:
  match site:
    case Z.AtFront{+head,+tail}:
      (hit,absence)=path
      permit_here(head,tail,key,h,hit,absence,yes)
    case Z.SkipPeer{+peer,+rest}:
      (miss,inside)=path
      permitted_site_value(rest,key,h,inside,permit_skip(peer,Z.site_rows(rest),key,h,miss,yes))

def valid_for_site(+site:Z.RosterSite, yes:{heights_ok(Z.site_rows(site))==True{}:Bool}) ->
    {D.valid_values(T.allowed_of(Z.located(site)),C.cursor_door(G.cursor_of(Z.located(site))))==True{}:Bool}:
  match site:
    case Z.AtFront{+head,+tail}:
      F.and_first(D.valid_values(T.allowed_of(head),C.cursor_door(G.cursor_of(head))),heights_ok(tail),yes)
    case Z.SkipPeer{+head,+tail}:
      valid_for_site(tail,F.and_last(D.valid_values(T.allowed_of(head),C.cursor_door(G.cursor_of(head))),
        heights_ok(Z.site_rows(tail)),yes))

# This premise is extracted from the original admitted tape for the current
# row, not inferred from either model's successful result.
def RosterAdmission(rows:List<&2,G.PairedMap>, key:Nat, op:K.Edit) -> Type:
  match op:
    case K.TypedHeight{h}:
      {D.permitted(policies_of(rows),key,h)==True{}:Bool}
    case _:
      Unit

def numeric_site(+site:Z.RosterSite,+key:Nat, op:K.Edit, path:Z.ScopedSite(site,key),
    valid:{heights_ok(Z.site_rows(site))==True{}:Bool},allowed:RosterAdmission(Z.site_rows(site),key,op)) ->
    T.NumericAdmission(Z.located(site),op):
  match op:
    case K.TypedHeight{h}:
      (valid_for_site(site,valid),permitted_site_value(site,key,h,path,allowed))
    case K.TypedUndo{}:
      Unit{}
    case K.TypedRedo{}:
      Unit{}
