import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ./common.bend as O
import ./admission.bend as D
import ./proof-cursor-map.bend as G
import ./proof-reachable-invariants.bend as Y
import ./proof-issuance-bound.bend as F
import ./proof-roster-policy.bend as P
import ./proof-roster-view.bend as V
import ./proof-world-step.bend as W

def CataloguePair(-a:List<&2,G.PairedMap>,-b:List<&2,G.PairedMap>) -> Type:
  {P.catalogue(a)==P.catalogue(b):List<&2,Y.StaticCell>}

def same_catalogue_unknown_key(+rows:List<&2,G.PairedMap>,+home:List<&2,G.PairedMap>,+key:Nat,
    unchanged:CataloguePair(rows,home)) -> {V.known(rows,key)==V.known(home,key):Bool}:
  -at=P.static_known(P.catalogue(rows),key)
  -on=P.static_known(P.catalogue(home),key)
  -left=V.known(rows,key)
  -right=V.known(home,key)
  Equal.trans(Bool,left,at,right,P.known_shape(rows,key),
    Equal.trans(Bool,at,on,right,Equal.cong(List<&2,Y.StaticCell>,Bool,v=>P.static_known(v,key),
      P.catalogue(rows),P.catalogue(home),unchanged),Equal.sym(Bool,right,on,P.known_shape(home,key))))

def same_catalogue_unique(+rows:List<&2,G.PairedMap>,+home:List<&2,G.PairedMap>,unchanged:CataloguePair(rows,home)) ->
    {V.unique(rows)==V.unique(home):Bool}:
  -at=P.static_unique(P.catalogue(rows))
  -on=P.static_unique(P.catalogue(home))
  -left=V.unique(rows)
  -right=V.unique(home)
  Equal.trans(Bool,left,at,right,P.unique_shape(rows),
    Equal.trans(Bool,at,on,right,Equal.cong(List<&2,Y.StaticCell>,Bool,P.static_unique,
      P.catalogue(rows),P.catalogue(home),unchanged),Equal.sym(Bool,right,on,P.unique_shape(home))))

def same_catalogue_bounds(+rows:List<&2,G.PairedMap>,+home:List<&2,G.PairedMap>,unchanged:CataloguePair(rows,home)) ->
    {P.heights_ok(rows)==P.heights_ok(home):Bool}:
  -at=P.static_height_bounds(P.catalogue(rows))
  -on=P.static_height_bounds(P.catalogue(home))
  -left=P.heights_ok(rows)
  -right=P.heights_ok(home)
  Equal.trans(Bool,left,at,right,P.bounds_shape(rows),
    Equal.trans(Bool,at,on,right,Equal.cong(List<&2,Y.StaticCell>,Bool,P.static_height_bounds,
      P.catalogue(rows),P.catalogue(home),unchanged),Equal.sym(Bool,right,on,P.bounds_shape(home))))

def same_catalogue_policies(-rows:List<&2,G.PairedMap>,-home:List<&2,G.PairedMap>,unchanged:CataloguePair(rows,home)) ->
    {P.policies_of(rows)==P.policies_of(home):List<&2,O.AllowedMap>}:
  Equal.cong(List<&2,Y.StaticCell>,List<&2,O.AllowedMap>,P.policies,P.catalogue(rows),P.catalogue(home),unchanged)

def keep_catalogue(-next:List<&2,G.PairedMap>,-current:List<&2,G.PairedMap>,-home:List<&2,G.PairedMap>,
    one:CataloguePair(next,current),two:CataloguePair(current,home)) -> CataloguePair(next,home):
  Equal.trans(List<&2,Y.StaticCell>,P.catalogue(next),P.catalogue(current),P.catalogue(home),one,two)

def AdmittedLocalValue(+allowed:List<&2,O.AllowedMap>,+key:Nat, edit:K.Edit) -> Type:
  match edit:
    case K.TypedHeight{h}:
      {D.permitted(allowed,key,h)==True{}:Bool}
    case _:
      Unit

def split_value_guard(+x:Bool,+y:Bool,p:Pair({Bool.and(x,y)==True{}:Bool},{Bool.and(x,y)==True{}:Bool})) ->
    Pair({x==True{}:Bool},{y==True{}:Bool}):
  (a,b)=p
  (F.and_first(x,y,a),F.and_last(x,y,b))

def take_value_for_typed(+key:Nat,edit:K.Edit,+rest:List<&2,K.Input>,+sets:List<&2,O.AllowedMap>,
    admitted:{D.admits_values(K.AlreadyActive{key,edit}<>rest,sets)==True{}:Bool}) ->
    Pair(AdmittedLocalValue(sets,key,edit),{D.admits_values(rest,sets)==True{}:Bool}):
  match edit:
    case K.TypedHeight{+h}:
      +x=D.permitted(sets,key,h)
      +y=D.admits_values(rest,sets)
      split_value_guard(x,y,W.copy_equals(Bool,Bool.and(x,y),True{},admitted))
    case K.TypedUndo{}:
      (Unit{},admitted)
    case K.TypedRedo{}:
      (Unit{},admitted)

def permitted_source_for_typed(+current:List<&2,G.PairedMap>,+original:List<&2,O.AllowedMap>,+key:Nat,
    +op:K.Edit, same:{P.policies_of(current)==original:List<&2,O.AllowedMap>},
    permitted:AdmittedLocalValue(original,key,op)) -> P.RosterAdmission(current,key,op):
  match op:
    case K.TypedHeight{+h}:
      -a=D.permitted(P.policies_of(current),key,h)
      -b=D.permitted(original,key,h)
      Equal.trans(Bool,a,b,True{},Equal.cong(List<&2,O.AllowedMap>,Bool,sets=>D.permitted(sets,key,h),
        P.policies_of(current),original,same),permitted)
    case K.TypedUndo{}:
      Unit{}
    case K.TypedRedo{}:
      Unit{}
