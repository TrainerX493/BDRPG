import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as Q183
import ./composition.bend as L
import ./proof-roster-ghost.bend as E
import ./common.bend as O
import ./admission.bend as D
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-reachable-invariants.bend as Y
import ./proof-issuance-bound.bend as F
import ./proof-roster-view.bend as V
import ./proof-roster-site.bend as Z
import ./proof-roster-policy.bend as P
import ./proof-roster-reachable.bend as U
import ./proof-seed-roster.bend as S
import ./proof-seed-bootstrap.bend as B
import ./proof-world-step.bend as W
import ./proof-trace-domain.bend as A
import ./proof-trace-rows.bend as R

def StableCatalogue(-rows:List<&2,G.PairedMap>,-seeds:List<&2,K.SeedMap>,-sets:List<&2,O.AllowedMap>) -> Type:
  A.CataloguePair(rows,S.paired_seeds(seeds,sets))

def SeedValid(-seeds:List<&2,K.SeedMap>) -> Type:
  {K.valid_roster(seeds)==True{}:Bool}

def SetsValid(-seeds:List<&2,K.SeedMap>,-sets:List<&2,O.AllowedMap>) -> Type:
  {D.valid_sets(seeds,sets)==True{}:Bool}

def AllowedActions(-tape:List<&2,K.Input>,-seeds:List<&2,K.SeedMap>,-active:Nat) -> Type:
  {K.admits_actions(tape,seeds,active)==True{}:Bool}

def AllowedValues(-tape:List<&2,K.Input>,-sets:List<&2,O.AllowedMap>) -> Type:
  {D.admits_values(tape,sets)==True{}:Bool}

def SeedKnown(-seeds:List<&2,K.SeedMap>,-key:Nat) -> Type:
  {K.known(seeds,key)==True{}:Bool}

def unique_current(+rows:List<&2,G.PairedMap>,+seeds:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    valid:SeedValid(seeds),given:SetsValid(seeds,sets),stable:StableCatalogue(rows,seeds,sets)) ->
    {V.unique(rows)==True{}:Bool}:
  +initial=S.paired_seeds(seeds,sets)
  Equal.trans(Bool,V.unique(rows),V.unique(initial),True{},A.same_catalogue_unique(rows,initial,stable),
    B.unique_from_valid_seeds(seeds,sets,given,valid))

def known_current(+rows:List<&2,G.PairedMap>,+seeds:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    +key:Nat,given:SetsValid(seeds,sets),stable:StableCatalogue(rows,seeds,sets),known:SeedKnown(seeds,key)) ->
    {V.known(rows,key)==True{}:Bool}:
  +initial=S.paired_seeds(seeds,sets)
  -before=V.known(rows,key)
  -home=V.known(initial,key)
  -seed=K.known(seeds,key)
  Equal.trans(Bool,before,home,True{},A.same_catalogue_unknown_key(rows,initial,key,stable),
    Equal.trans(Bool,home,seed,True{},B.known_from_valid_seeds(seeds,sets,key,given),known))

def current_bounds(+rows:List<&2,G.PairedMap>,+seeds:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    given:SetsValid(seeds,sets),stable:StableCatalogue(rows,seeds,sets)) ->
    {P.heights_ok(rows)==True{}:Bool}:
  +initial=S.paired_seeds(seeds,sets)
  Equal.trans(Bool,P.heights_ok(rows),P.heights_ok(initial),True{},A.same_catalogue_bounds(rows,initial,stable),
    B.bounds_from_valid_seeds(seeds,sets,given))

def current_policies(+rows:List<&2,G.PairedMap>,+seeds:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    given:SetsValid(seeds,sets),stable:StableCatalogue(rows,seeds,sets)) ->
    {P.policies_of(rows)==sets:List<&2,O.AllowedMap>}:
  -initial=S.paired_seeds(seeds,sets)
  Equal.trans(List<&2,O.AllowedMap>,P.policies_of(rows),P.policies_of(initial),sets,
    A.same_catalogue_policies(rows,initial,stable),B.policies_from_valid_seeds(seeds,sets,given))

def Four(-T:Type) -> Type:
  Pair(Pair(T,T),Pair(T,T))

def Eight(-T:Type) -> Type:
  Pair(Four(T),Four(T))

def four_equal(-T:Type,-left:T,-right:T,seen:{left==right:T}) -> Four({left==right:T}):
  %seen : Four({left==_:T})
  (({==},{==}),({==},{==}))

def eight_equal(-T:Type,-left:T,-right:T,seen:{left==right:T}) -> Eight({left==right:T}):
  %seen : Eight({left==_:T})
  ((({==},{==}),({==},{==})),(({==},{==}),({==},{==})))

def ReadyViews(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>) -> Type:
  Pair(V.RosterViews(active,clock,rows),U.AllFacts(rows,clock))

def keep_ready(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,
    unique:{V.unique(rows)==True{}:Bool},split:U.SplitFacts(rows,clock)) -> ReadyViews(active,clock,rows):
  (names,still)=split
  (V.roster_views(active,clock,rows,names,unique),still)

def before_views(+a:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,unique:{V.unique(rows)==True{}:Bool},
    facts:U.AllFacts(rows,clock)) -> ReadyViews(a,clock,rows):
  keep_ready(a,clock,rows,unique,U.names_and_facts(rows,clock,facts))

def SuffixGuard(-inputs:List<&2,K.Input>,-seed:List<&2,K.SeedMap>,-active:Nat) -> Type:
  Pair(SeedKnown(seed,active),AllowedActions(inputs,seed,active))

def transport_guard(-inputs:List<&2,K.Input>,-seed:List<&2,K.SeedMap>,-actual:Nat,-expected:Nat,matching:{actual==expected:Nat},
    seen:SuffixGuard(inputs,seed,expected)) -> SuffixGuard(inputs,seed,actual):
  %Equal.sym(Nat,actual,expected,matching) : SuffixGuard(inputs,seed,_)
  seen

def split_seed_guards(+inputs:List<&2,K.Input>,+gen:List<&2,K.SeedMap>,+to:Nat,
    both:Pair({Bool.and(K.known(gen,to),K.admits_actions(inputs,gen,to))==True{}:Bool},
      {Bool.and(K.known(gen,to),K.admits_actions(inputs,gen,to))==True{}:Bool})) ->
    SuffixGuard(inputs,gen,to):
  (one,more)=both
  (F.and_first(K.known(gen,to),K.admits_actions(inputs,gen,to),one),
    F.and_last(K.known(gen,to),K.admits_actions(inputs,gen,to),more))

def unpack_open(+to:Nat,+gen:List<&2,K.SeedMap>,+inputs:List<&2,K.Input>,-active:Nat,all:AllowedActions(K.SettledOpen{to}<>inputs,gen,active)) ->
    SuffixGuard(inputs,gen,to):
  -one=K.known(gen,to)
  -more=K.admits_actions(inputs,gen,to)
  split_seed_guards(inputs,gen,to,W.copy_equals(Bool,Bool.and(one,more),True{},all))

def EqAdmittedTarget(-ask:Nat,-active:Nat,-inputs:List<&2,K.Input>,-seed:List<&2,K.SeedMap>) -> Type:
  Pair({ask==active:Nat},AllowedActions(inputs,seed,active))

def split_typed_guards(+ask:Nat,+active:Nat,+inputs:List<&2,K.Input>,+gen:List<&2,K.SeedMap>,
    both:Pair({Bool.and(Nat.is_eq(ask,active),K.admits_actions(inputs,gen,active))==True{}:Bool},
      {Bool.and(Nat.is_eq(ask,active),K.admits_actions(inputs,gen,active))==True{}:Bool})) ->
    EqAdmittedTarget(ask,active,inputs,gen):
  (one,more)=both
  (F.natEqSound(ask,active,F.and_first(Nat.is_eq(ask,active),K.admits_actions(inputs,gen,active),one)),
    F.and_last(Nat.is_eq(ask,active),K.admits_actions(inputs,gen,active),more))

def unpack_typed(+ask:Nat,-edit:K.Edit,+active:Nat,+inputs:List<&2,K.Input>,+gen:List<&2,K.SeedMap>,
    all:AllowedActions(K.AlreadyActive{ask,edit}<>inputs,gen,active)) ->
    EqAdmittedTarget(ask,active,inputs,gen):
  split_typed_guards(ask,active,inputs,gen,
    W.copy_equals(Bool,Bool.and(Nat.is_eq(ask,active),K.admits_actions(inputs,gen,active)),True{},all))

def Tail(+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>) -> Type:
  @a:Nat -> @clock:Nat -> @rows:List<&2,G.PairedMap> ->
    SeedValid(gen) -> SetsValid(gen,sets) -> StableCatalogue(rows,gen,sets) ->
    SuffixGuard(inputs,gen,a) -> AllowedValues(inputs,sets) -> U.AllFacts(rows,clock) ->
      R.TracePair(a,clock,rows,inputs)

def use_after_views(+before_active:Nat,+before_clock:Nat,+before_rows:List<&2,G.PairedMap>,+input:K.Input,
    +inputs:List<&2,K.Input>,+out:W.CommonWorldStep,
    left:{L.advance(input,W.left_world(before_active,before_rows))==W.left_expected(out):Maybe<&2,L.Turn>},
    right:{Q.reference_step(E.reference_world(before_active,before_clock,before_rows),
      Q183.input(input))==W.right_expected(out):Maybe<&2,Q.EpisodeAdvance>},
    feedback:W.RefFeedback(input,out), ghost:W.GhostAfter(before_rows,input,out),
    key:{W.after_active(out)==W.input_target(input):Nat},
    before:V.RosterViews(before_active,before_clock,before_rows),
    next:ReadyViews(W.after_active(out),W.after_clock(out),W.after_rows(out)),
    use_tail:U.AllFacts(W.after_rows(out),W.after_clock(out)) ->
      R.TracePair(W.after_active(out),W.after_clock(out),W.after_rows(out),inputs)) ->
    R.TracePair(before_active,before_clock,before_rows,input<>inputs):
  (seen,after_facts)=next
  R.complete_prefix_row(before_active,before_clock,before_rows,input,inputs,out,left,right,feedback,ghost,key,before,seen,
    use_tail(after_facts))

def extend_step(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+input:K.Input,+inputs:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+expect:Nat,
    target:{W.input_target(input)==expect:Nat},
    baseline_roster:SeedValid(gen),baseline_sets:SetsValid(gen,sets),baseline_static:StableCatalogue(rows,gen,sets),
    suffix:SuffixGuard(inputs,gen,expect),values:AllowedValues(inputs,sets),
    before:V.RosterViews(active,clock,rows),step:W.BothWorlds(active,clock,rows,input),
    recurse:Tail(gen,sets,inputs)) -> R.TracePair(active,clock,rows,input<>inputs):
  (+next,(left,(right,(feedback,(ghost,(keys,(fixed,facts)))))))=step
  +a=W.after_active(next)
  +c=W.after_clock(next)
  +r=W.after_rows(next)
  -initial=S.paired_seeds(gen,sets)
  -root_catalogue=P.catalogue(initial)
  -next_catalogue=P.catalogue(r)
  -out=R.TracePair(active,clock,rows,input<>inputs)
  changed=A.keep_catalogue(r,rows,initial,fixed,baseline_static)
  H.use_repeat({a==W.input_target(input):Nat},out,for_row=>for_guard=>
    H.use_repeat(SeedValid(gen),out,for_view_r=>for_tail_r=>
     H.use_repeat(SetsValid(gen,sets),out,for_view_s=>for_tail_s=>
      H.use_repeat(StableCatalogue(r,gen,sets),out,for_view_c=>for_tail_c=>
       use_after_views(active,clock,rows,input,inputs,next,left,right,feedback,ghost,for_row,before,
        before_views(a,c,r,unique_current(r,gen,sets,for_view_r,for_view_s,for_view_c),facts),
        rest_facts=>recurse(a,c,r,for_tail_r,for_tail_s,for_tail_c,
          transport_guard(inputs,gen,a,expect,Equal.trans(Nat,a,W.input_target(input),expect,for_guard,target),suffix),
          values,rest_facts)),
      W.copy_equals(List<&2,Y.StaticCell>,next_catalogue,root_catalogue,changed)),
     W.copy_equals(Bool,D.valid_sets(gen,sets),True{},baseline_sets)),
    W.copy_equals(Bool,K.valid_roster(gen),True{},baseline_roster)),
  W.copy_equals(Nat,a,W.input_target(input),keys))

def finish_open(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+to:Nat,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>, remains:AllowedValues(rest,sets),
    home_roster:SeedValid(gen),home_sets:SetsValid(gen,sets),home_shape:StableCatalogue(rows,gen,sets),
    later:SuffixGuard(rest,gen,to),
    prepared:ReadyViews(active,clock,rows),loc:Z.Location(rows,to), recurse:Tail(gen,sets,rest)) ->
    R.TracePair(active,clock,rows,K.SettledOpen{to}<>rest):
  (views,facts)=prepared
  extend_step(active,clock,rows,K.SettledOpen{to},rest,gen,sets,to,{==},
    home_roster,home_sets,home_shape,later,remains,views,W.lift_open_location(active,to,clock,rows,loc,facts),recurse)

def finish_edit(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+key:Nat,+op:K.Edit,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    remains:AllowedValues(rest,sets),home_roster:SeedValid(gen),home_sets:SetsValid(gen,sets),home_shape:StableCatalogue(rows,gen,sets),
    later:SuffixGuard(rest,gen,active),
    prepared:ReadyViews(active,clock,rows),loc:Z.Location(rows,active), bounds:{P.heights_ok(rows)==True{}:Bool},
    opts:P.RosterAdmission(rows,key,op), intended:{key==active:Nat},recurse:Tail(gen,sets,rest)) ->
    R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest):
  (views,facts)=prepared
  H.use_repeat({key==active:Nat},R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest),for_world=>for_suffix=>
    extend_step(active,clock,rows,K.AlreadyActive{key,op},rest,gen,sets,active,for_suffix,home_roster,home_sets,home_shape,
      later,remains,views,W.explicit_target_builder(key,active,clock,op,rows,for_world,loc,bounds,opts,facts),recurse),
    W.copy_equals(Nat,key,active,intended))

def with_open_pool(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+to:Nat,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,remains:AllowedValues(rest,sets),
    valid_r1:SeedValid(gen),valid_r2:SeedValid(gen),
    sets_pool:Four(SetsValid(gen,sets)),shape_pool:Four(StableCatalogue(rows,gen,sets)),
    knowns:Pair(SeedKnown(gen,to),SeedKnown(gen,to)),acts:AllowedActions(rest,gen,to),facts:U.AllFacts(rows,clock),
    recurse:Tail(gen,sets,rest)) -> R.TracePair(active,clock,rows,K.SettledOpen{to}<>rest):
  ((s_unique,s_known),(s_after,_))=sets_pool
  ((c_unique,c_known),(c_after,_))=shape_pool
  (for_site,for_next)=knowns
  -out=R.TracePair(active,clock,rows,K.SettledOpen{to}<>rest)
  H.use_repeat({V.unique(rows)==True{}:Bool},out,route=>view=>
    finish_open(active,clock,rows,to,rest,gen,sets,remains,valid_r2,s_after,c_after,(for_next,acts),
      before_views(active,clock,rows,view,facts),Z.locate_roster(rows,to,known_current(rows,gen,sets,to,s_known,c_known,for_site),
        route),recurse),
    W.copy_equals(Bool,V.unique(rows),True{},unique_current(rows,gen,sets,valid_r1,s_unique,c_unique)))

def open_case(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+to:Nat,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,remains:AllowedValues(rest,sets),
    roster:SeedValid(gen),valid:SetsValid(gen,sets),stable:StableCatalogue(rows,gen,sets),
    tails:SuffixGuard(rest,gen,to),facts:U.AllFacts(rows,clock),recurse:Tail(gen,sets,rest)) ->
    R.TracePair(active,clock,rows,K.SettledOpen{to}<>rest):
  (target_known,acts)=tails
  -catalogue=P.catalogue(rows)
  -home=P.catalogue(S.paired_seeds(gen,sets))
  -out=R.TracePair(active,clock,rows,K.SettledOpen{to}<>rest)
  H.use_repeat(SeedValid(gen),out,for_unique=>for_tail=>
    with_open_pool(active,clock,rows,to,rest,gen,sets,remains,
      for_unique,for_tail,four_equal(Bool,D.valid_sets(gen,sets),True{},valid),
      four_equal(List<&2,Y.StaticCell>,catalogue,home,stable),
      W.copy_equals(Bool,K.known(gen,to),True{},target_known),acts,facts,recurse),
    W.copy_equals(Bool,K.valid_roster(gen),True{},roster))

def with_edit_pool(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+key:Nat,+op:K.Edit,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,remains:AllowedValues(rest,sets),
    valid_r1:SeedValid(gen),valid_r2:SeedValid(gen), sets_pool:Eight(SetsValid(gen,sets)),
    shape_pool:Eight(StableCatalogue(rows,gen,sets)),knowns:Pair(SeedKnown(gen,active),SeedKnown(gen,active)),
    acts:AllowedActions(rest,gen,active),facts:U.AllFacts(rows,clock),
    allows:A.AdmittedLocalValue(sets,key,op),intended:{key==active:Nat},recurse:Tail(gen,sets,rest)) ->
    R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest):
  (((s_unique,s_known),(s_bounds,s_policy)),((s_future,_),(_,_)))=sets_pool
  (((c_unique,c_known),(c_bounds,c_policy)),((c_future,_),(_,_)))=shape_pool
  (for_site,for_next)=knowns
  -out=R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest)
  H.use_repeat({V.unique(rows)==True{}:Bool},out,route=>view=>
    finish_edit(active,clock,rows,key,op,rest,gen,sets,remains,valid_r2,s_future,c_future,(for_next,acts),
      before_views(active,clock,rows,view,facts),
      Z.locate_roster(rows,active,known_current(rows,gen,sets,active,s_known,c_known,for_site),route),
      current_bounds(rows,gen,sets,s_bounds,c_bounds),
      A.permitted_source_for_typed(rows,sets,key,op,current_policies(rows,gen,sets,s_policy,c_policy),allows),
      intended,recurse),
    W.copy_equals(Bool,V.unique(rows),True{},unique_current(rows,gen,sets,valid_r1,s_unique,c_unique)))

def typed_case(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+key:Nat,+op:K.Edit,+rest:List<&2,K.Input>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admission:Pair(A.AdmittedLocalValue(sets,key,op),AllowedValues(rest,sets)),roster:SeedValid(gen),
    valid:SetsValid(gen,sets),stable:StableCatalogue(rows,gen,sets),here:SeedKnown(gen,active),
    matched:EqAdmittedTarget(key,active,rest,gen),facts:U.AllFacts(rows,clock),recurse:Tail(gen,sets,rest)) ->
    R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest):
  (allowed,remains)=admission
  (intended,acts)=matched
  -catalogue=P.catalogue(rows)
  -home=P.catalogue(S.paired_seeds(gen,sets))
  -out=R.TracePair(active,clock,rows,K.AlreadyActive{key,op}<>rest)
  H.use_repeat(SeedValid(gen),out,for_unique=>for_tail=>
    with_edit_pool(active,clock,rows,key,op,rest,gen,sets,remains,for_unique,for_tail,
      eight_equal(Bool,D.valid_sets(gen,sets),True{},valid),eight_equal(List<&2,Y.StaticCell>,catalogue,home,stable),
      W.copy_equals(Bool,K.known(gen,active),True{},here),acts,facts,allowed,intended,recurse),
    W.copy_equals(Bool,K.valid_roster(gen),True{},roster))

def admitted_prefix(+inputs:List<&2,K.Input>,+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,
    +gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>, seed:SeedValid(gen), valid:SetsValid(gen,sets),
    stable:StableCatalogue(rows,gen,sets),guard:SuffixGuard(inputs,gen,active),
    values:AllowedValues(inputs,sets),facts:U.AllFacts(rows,clock)) ->
    R.TracePair(active,clock,rows,inputs):
  match inputs:
    case Nil{}:
      (Nil{},({==},{==}))
    case K.SettledOpen{+to} <> +rest:
      (_,permitted)=guard
      open_case(active,clock,rows,to,rest,gen,sets,values,seed,valid,stable,
        unpack_open(to,gen,rest,active,permitted),facts,
        a=>c=>r=>sr=>ss=>sc=>suffix=>vs=>st=>admitted_prefix(rest,a,c,r,gen,sets,sr,ss,sc,suffix,vs,st))
    case K.AlreadyActive{+key,+edit} <> +rest:
      (here,permitted)=guard
      typed_case(active,clock,rows,key,edit,rest,gen,sets,A.take_value_for_typed(key,edit,rest,sets,values),seed,valid,stable,here,
        unpack_typed(key,edit,active,rest,gen,permitted),facts,
        a=>c=>r=>sr=>ss=>sc=>suffix=>vs=>st=>admitted_prefix(rest,a,c,r,gen,sets,sr,ss,sc,suffix,vs,st))
