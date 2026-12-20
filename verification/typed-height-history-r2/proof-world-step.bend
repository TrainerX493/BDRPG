import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./admission.bend as D
import ./proof-paired-ledger.bend as A
import ./proof-issuance-bound.bend as F
import ./composition.bend as S
import ./reference.bend as R
import ./proof-ledger.bend as L
import ./proof-step-invariants.bend as I
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-height-math-step.bend as M
import ./proof-typed-step.bend as T
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-site.bend as Z
import ./proof-roster-ghost.bend as E
import ./proof-roster-policy.bend as P
import ./proof-roster-reachable.bend as U
import ./proof-ghost-step.bend as J

type CommonWorldStep is Data:
  PairedWorldStep{active:Nat, previous_ordinal:Nat, roster:List<&2,G.PairedMap>,
    result:K.Status, observed_decision:Q.ObservedDecision}

def left_world(active:Nat,rows:List<&2,G.PairedMap>) -> S.World:
  S.Current{active,Z.sheets(rows)}

def after_active(x:CommonWorldStep) -> Nat:
  PairedWorldStep{a,_,_,_,_}=x
  a

def after_clock(x:CommonWorldStep) -> Nat:
  PairedWorldStep{_,c,_,_,_}=x
  c

def after_rows(x:CommonWorldStep) -> List<&2,G.PairedMap>:
  PairedWorldStep{_,_,r,_,_}=x
  r

def after_status(x:CommonWorldStep) -> K.Status:
  PairedWorldStep{_,_,_,status,_}=x
  status

def ref_observed(x:CommonWorldStep) -> Q.ObservedDecision:
  PairedWorldStep{_,_,_,_,ref}=x
  ref

def left_expected(out:CommonWorldStep) -> Maybe<&2,S.Turn>:
  PairedWorldStep{+active,_,rows,result,_}=out
  Some{S.Advanced{left_world(active,rows),O.AtMap{active,result}}}

def right_expected(out:CommonWorldStep) -> Maybe<&2,Q.EpisodeAdvance>:
  PairedWorldStep{active,clock,cells,_,observed}=out
  Some{Q.NextEpisode{E.reference_world(active,clock,cells),observed}}

def input_target(input:K.Input) -> Nat:
  match input:
    case K.SettledOpen{k}:
      k
    case K.AlreadyActive{k,_}:
      k

def reply_for_input(input:K.Input,result:K.Status) -> K.Decision:
  match input:
    case K.SettledOpen{k}:
      K.Receipt{K.UsedOpen{k},result}
    case K.AlreadyActive{k,e}:
      K.Receipt{K.UsedEdit{k,e},result}

def opened(+key:Nat,clock:Nat,rows:List<&2,G.PairedMap>) -> CommonWorldStep:
  PairedWorldStep{key,clock,rows,K.Opened{},Q.OpenObserved{key}}

def edited(+key:Nat,clock:Nat,site:Z.RosterSite,op:K.Edit,+motion:G.PairedMotion) -> CommonWorldStep:
  +status=T.move_status(motion)
  PairedWorldStep{key,T.next_clock(status,clock),Z.insert_at(site,G.moved_map(motion)),R183.status(status),
    Q.BoundEffectObserved{key,R183.edit(op),status}}

def edited_keeps_active(-key:Nat,-clock:Nat,-site:Z.RosterSite,-op:K.Edit,motion:G.PairedMotion) ->
    {after_active(edited(key,clock,site,op,motion))==key:Nat}:
  match motion:
    case G.BothMoved{_,_}:
      {==}

def view_before(active:Nat,clock:Nat,rows:List<&2,G.PairedMap>) -> K.Snapshot:
  R183.snapshot(Q.snapshot(E.reference_world(active,clock,rows)))

def view_after(out:CommonWorldStep) -> K.Snapshot:
  PairedWorldStep{active,clock,rows,_,_}=out
  view_before(active,clock,rows)

def RefFeedback(-in0:K.Input,-out:CommonWorldStep) -> Type:
  {R183.feedback(ref_observed(out))==Some{reply_for_input(in0,after_status(out))}:Maybe<&2,K.Decision>}

def GhostAfter(-before:List<&2,G.PairedMap>,-in0:K.Input,-out:CommonWorldStep) -> Type:
  {R.update(reply_for_input(in0,after_status(out)),view_after(out),Z.ghosts(before))==
    Some{Z.ghosts(after_rows(out))}:Maybe<&2,List<&2,R.Ghost>>}

def WorldStepFacts(-active:Nat,-clock:Nat,-before:List<&2,G.PairedMap>,-input:K.Input,+next:CommonWorldStep) -> Type:
  {S.advance(input,left_world(active,before))==left_expected(next):Maybe<&2,S.Turn>} &
  {Q.reference_step(E.reference_world(active,clock,before),R183.input(input))==right_expected(next):Maybe<&2,Q.EpisodeAdvance>} &
  RefFeedback(input,next) &
  GhostAfter(before,input,next) &
  {after_active(next)==input_target(input):Nat} &
  {P.catalogue(after_rows(next))==P.catalogue(before):List<&2,Y.StaticCell>} &
  U.AllFacts(after_rows(next),after_clock(next))

def BothWorlds(-active:Nat,-clock:Nat,-before:List<&2,G.PairedMap>,-input:K.Input) -> Type:
  &out:CommonWorldStep -> WorldStepFacts(active,clock,before,input,out)

def encoded_edit_agrees(+operation:K.Edit) -> {R183.observed_edit(R183.edit(operation))==operation:K.Edit}:
  match operation:
    case K.TypedHeight{_}:
      {==}
    case K.TypedUndo{}:
      {==}
    case K.TypedRedo{}:
      {==}

def edit_feedback(+key:Nat,-clock:Nat,-site:Z.RosterSite,+op:K.Edit,+motion:G.PairedMotion) ->
    RefFeedback(K.AlreadyActive{key,op},edited(key,clock,site,op,motion)):
  match motion:
    case G.BothMoved{status,_}:
      Equal.cong(K.Edit,Maybe<&2,K.Decision>,action=>Some{K.Receipt{K.UsedEdit{key,action},R183.status(status)}},
        R183.observed_edit(R183.edit(op)),op,encoded_edit_agrees(op))

def retie_original_cell(+site:Z.RosterSite) -> {Z.insert_at(site,Z.located(site))==Z.site_rows(site):List<&2,G.PairedMap>}:
  match site:
    case Z.AtFront{_,_}:
      {==}
    case Z.SkipPeer{+peer,+rest}:
      Equal.cong(List<&2,G.PairedMap>,List<&2,G.PairedMap>,tail=>peer<>tail,
        Z.insert_at(rest,Z.located(rest)),Z.site_rows(rest),retie_original_cell(rest))

def MainNoWrite(-cell:G.PairedMap,motion:G.PairedMotion) -> Type:
  match motion:
    case G.BothMoved{C.SameHeight{},new}:
      {new==cell:G.PairedMap}
    case _:
      Unit

def no_write_height(+same:Bool,+cell:G.PairedMap,-h:U32,-ordinal:Nat) ->
    MainNoWrite(cell,T.go_height(same,cell,h,ordinal)):
  match same:
    case True{}:
      {==}
    case False{}:
      Unit{}

def no_write_move(+back:Bool,+cell:G.PairedMap) -> MainNoWrite(cell,G.logical_move(back,cell)):
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      Unit{}
    case True{} G.PairedCell{_,_,_,_,_<>_,_,_,_}:
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,_<>_,_,_}:
      Unit{}

def same_means_retain(+cell:G.PairedMap, edit:K.Edit,-ordinal:Nat) ->
    MainNoWrite(cell,T.local(cell,edit,ordinal)):
  match edit:
    case K.TypedHeight{+h}:
      no_write_height(T.same_height(cell,h),cell,h,ordinal)
    case K.TypedUndo{}:
      no_write_move(True{},cell)
    case K.TypedRedo{}:
      no_write_move(False{},cell)

def eq_lookup_key(+site:Z.RosterSite,+key:Nat,path:Z.ScopedSite(site,key)) ->
    {S.find_sheet(Z.sheets(Z.site_rows(site)),key)==Some{G.sheet_of(Z.located(site))}:Maybe<&2,S.Sheet>}:
  Z.find_at_site(site,key,path)

def keep_open_key(+sheet:S.Sheet,-key:Nat,-set:List<&2,S.Sheet>,
    exact:{S.key_of(sheet)==key:Nat}) ->
    {S.use_open(Some{sheet},set)==Some{S.Advanced{S.Current{key,set},O.AtMap{key,K.Opened{}}}}:Maybe<&2,S.Turn>}:
  match sheet:
    case S.WithBook{here,_,_}:
      Equal.cong(Nat,Maybe<&2,S.Turn>,+opened_key=>Some{S.Advanced{S.Current{opened_key,set},O.AtMap{opened_key,K.Opened{}}}},
        here,key,exact)

def projection_sheet_key(+cell:G.PairedMap) -> {S.key_of(G.sheet_of(cell))==G.key_of(cell):Nat}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def left_open_at_site(-active:Nat,+site:Z.RosterSite,+key:Nat,+clock:Nat,route:Z.ScopedSite(site,key)) ->
    {S.advance(K.SettledOpen{key},left_world(active,Z.site_rows(site)))==
      left_expected(opened(key,clock,Z.site_rows(site))):Maybe<&2,S.Turn>}:
  +rows=Z.sheets(Z.site_rows(site))
  +cell=Z.located(site)
  -k=G.key_of(cell)
  -sheet=G.sheet_of(cell)
  -mid=S.use_open(Some{sheet},rows)
  -goal=left_expected(opened(key,clock,Z.site_rows(site)))
  H.use_repeat(Z.ScopedSite(site,key),
    {S.advance(K.SettledOpen{key},left_world(active,Z.site_rows(site)))==goal:Maybe<&2,S.Turn>},
    for_find=>for_key=>Equal.trans(Maybe<&2,S.Turn>,S.use_open(S.find_sheet(rows,key),rows),mid,goal,
      Equal.cong(Maybe<&2,S.Sheet>,Maybe<&2,S.Turn>,x=>S.use_open(x,rows),S.find_sheet(rows,key),Some{sheet},
        eq_lookup_key(site,key,for_find)),
      keep_open_key(G.sheet_of(cell),key,rows,
        Equal.trans(Nat,S.key_of(sheet),k,key,
          projection_sheet_key(cell),Z.selected_key(site,key,for_key)))),
    J.copy_route(site,key,route))

def left_shared_rows(+site:Z.RosterSite,+key:Nat,-clock:Nat,-op:K.Edit,+motion:G.PairedMotion,
    replace:{S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(G.moved_map(motion)))==
      Z.sheets(Z.insert_at(site,G.moved_map(motion))):List<&2,S.Sheet>},
    quiet:MainNoWrite(Z.located(site),motion)) ->
    {T.left_turn(key,key,Z.sheets(Z.site_rows(site)),motion)==left_expected(edited(key,clock,site,op,motion)):
      Maybe<&2,S.Turn>}:
  match motion:
    case G.BothMoved{C.SameHeight{},+new}:
      -a=Z.site_rows(site)
      -b=Z.insert_at(site,Z.located(site))
      -c=Z.insert_at(site,new)
      Equal.cong(List<&2,G.PairedMap>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{left_world(key,rows),O.AtMap{key,K.UnchangedHeight{}}}},
        a,c,Equal.trans(List<&2,G.PairedMap>,a,b,c,Equal.sym(List<&2,G.PairedMap>,b,a,retie_original_cell(site)),
          Equal.cong(G.PairedMap,List<&2,G.PairedMap>,cell=>Z.insert_at(site,cell),Z.located(site),new,
            Equal.sym(G.PairedMap,new,Z.located(site),quiet))))
    case G.BothMoved{C.HeightChanged{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.HeightChanged{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)
    case G.BothMoved{C.InvalidHeight{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.InvalidHeight{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)
    case G.BothMoved{C.UndoMoved{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.UndoMoved{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)
    case G.BothMoved{C.RedoMoved{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.RedoMoved{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)
    case G.BothMoved{C.NoUndoEntry{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.NoUndoEntry{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)
    case G.BothMoved{C.NoRedoEntry{},new}:
      Equal.cong(List<&2,S.Sheet>,Maybe<&2,S.Turn>,rows=>Some{S.Advanced{S.Current{key,rows},O.AtMap{key,R183.status(C.NoRedoEntry{})}}},
        S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(new)),Z.sheets(Z.insert_at(site,new)),replace)

def left_as_old_or_new(+site:Z.RosterSite,+key:Nat,-clock:Nat,-op:K.Edit,+motion:G.PairedMotion,
    actual_key:{G.key_of(Z.located(site))==key:Nat},
    replace:{S.replace(Z.sheets(Z.site_rows(site)),key,G.book_of(G.moved_map(motion)))==
      Z.sheets(Z.insert_at(site,G.moved_map(motion))):List<&2,S.Sheet>},
    quiet:MainNoWrite(Z.located(site),motion)) ->
    {T.left_turn(key,G.key_of(Z.located(site)),Z.sheets(Z.site_rows(site)),motion)==
      left_expected(edited(key,clock,site,op,motion)):Maybe<&2,S.Turn>}:
  %Equal.sym(Nat,G.key_of(Z.located(site)),key,actual_key) :
    {T.left_turn(key,_,Z.sheets(Z.site_rows(site)),motion)==left_expected(edited(key,clock,site,op,motion)):Maybe<&2,S.Turn>}
  left_shared_rows(site,key,clock,op,motion,replace,quiet)

def use_left_lookup(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat, route:Z.ScopedSite(site,key)) ->
    {S.advance(K.AlreadyActive{key,op},left_world(key,Z.site_rows(site)))==
      S.use_sheet(Some{G.sheet_of(Z.located(site))},op,left_world(key,Z.site_rows(site))):Maybe<&2,S.Turn>}:
  +rows=Z.site_rows(site)
  -w=left_world(key,rows)
  -found=S.find_sheet(Z.sheets(rows),key)
  -wanted={Some{G.sheet_of(Z.located(site))}:Maybe<&2,S.Sheet>}
  -exact=S.use_sheet(wanted,op,w)
  -test=Nat.is_eq(key,key)
  Equal.trans(Maybe<&2,S.Turn>,S.bound_action(test,op,w),S.use_sheet(found,op,w),exact,
    Equal.cong(Bool,Maybe<&2,S.Turn>,yes=>S.bound_action(yes,op,w),test,True{},L.nat_self(key)),
    Equal.cong(Maybe<&2,S.Sheet>,Maybe<&2,S.Turn>,row=>S.use_sheet(row,op,w),found,wanted,eq_lookup_key(site,key,route)))

def aligned_find_for_local(+site:Z.RosterSite,+key:Nat,route:Z.ScopedSite(site,key),
    same:{G.key_of(Z.located(site))==key:Nat}) -> T.StillFound(Z.sheets(Z.site_rows(site)),Z.located(site)):
  -own=G.key_of(Z.located(site))
  -one={Some{G.sheet_of(Z.located(site))}:Maybe<&2,S.Sheet>}
  %Equal.sym(Nat,own,key,same) : {S.find_sheet(Z.sheets(Z.site_rows(site)),_)==one:Maybe<&2,S.Sheet>}
  eq_lookup_key(site,key,route)

def right_motion_readback(+out:G.PairedMotion) ->
    {G.motion_reference(out)==C.target_reply(T.move_status(out),G.cursor_of(G.moved_map(out))):C.TargetEffect}:
  match out:
    case G.BothMoved{_,_}:
      {==}

def lift_reference_bound(+key:Nat,+clock:Nat,+site:Z.RosterSite,+op:K.Edit,+motion:G.PairedMotion,
    observed:{Q.reference_visit(Z.cursors(Z.site_rows(site)),key,Q.admit_token(R183.edit(op),1n+clock))==
      Some{Q.ChangedRoster{T.move_status(motion),Z.cursors(Z.insert_at(site,G.moved_map(motion)))}}:
       Maybe<&2,Q.RosterEffect>}) ->
    {Q.reference_step(E.reference_world(key,clock,Z.site_rows(site)),R183.input(K.AlreadyActive{key,op}))==
      right_expected(edited(key,clock,site,op,motion)):Maybe<&2,Q.EpisodeAdvance>}:
  match motion:
    case G.BothMoved{+status,+next}:
      +scope=R183.edit(op)
      +rows=Z.cursors(Z.site_rows(site))
      +next_rows=Z.cursors(Z.insert_at(site,next))
      +serial : Nat = 1n+clock
      -active_test=Nat.is_eq(key,key)
      -actual=Q.advance_bound(active_test,key,key,serial,rows,scope)
      -raw=Q.reference_visit(rows,key,Q.admit_token(scope,serial))
      -target={Some{Q.ChangedRoster{status,next_rows}}:Maybe<&2,Q.RosterEffect>}
      -bound=Q.after_bound(raw,key,key,serial,scope)
      -recorded=Q.after_bound(target,key,key,serial,scope)
      -goal=right_expected(edited(key,clock,site,op,motion))
      a=Equal.cong(Bool,Maybe<&2,Q.EpisodeAdvance>,match_key=>Q.advance_bound(match_key,key,key,serial,rows,scope),
        active_test,True{},L.nat_self(key))
      b=Equal.cong(Maybe<&2,Q.RosterEffect>,Maybe<&2,Q.EpisodeAdvance>,r=>Q.after_bound(r,key,key,serial,scope),
        raw,target,observed)
      c=Equal.cong(Nat,Maybe<&2,Q.EpisodeAdvance>,
        n=>Some{Q.NextEpisode{Q.RunningEpisode{key,key,n,next_rows},Q.BoundEffectObserved{key,scope,status}}},
        Q.ordinal_after(status,serial),1n+T.next_clock(status,clock),T.ordinal_matches(status,clock))
      Equal.trans(Maybe<&2,Q.EpisodeAdvance>,actual,bound,goal,a,Equal.trans(Maybe<&2,Q.EpisodeAdvance>,bound,recorded,goal,b,c))

def copy_equals(-A:Type,-a:A,-b:A,same:{a==b:A}) -> Pair({a==b:A},{a==b:A}):
  %same : Pair({a==_:A},{a==_:A})
  ({==},{==})

def DualAdmission(+cell:G.PairedMap,+op:K.Edit) -> Type:
  Pair(T.NumericAdmission(cell,op),T.NumericAdmission(cell,op))

def duplicate_valid_admissions(+cell:G.PairedMap,+h:U32,
    maps_valid:Pair({D.valid_values(T.allowed_of(cell),C.cursor_door(G.cursor_of(cell)))==True{}:Bool},
      {D.valid_values(T.allowed_of(cell),C.cursor_door(G.cursor_of(cell)))==True{}:Bool}),
    set_members:Pair({D.has_height(T.allowed_of(cell),h)==True{}:Bool},
      {D.has_height(T.allowed_of(cell),h)==True{}:Bool})) ->
    DualAdmission(cell,K.TypedHeight{h}):
  (a,b)=maps_valid
  (c,d)=set_members
  ((a,c),(b,d))

def twice_admission(+cell:G.PairedMap,+op:K.Edit,law0:T.NumericAdmission(cell,op)) -> DualAdmission(cell,op):
  match op:
    case K.TypedHeight{+h}:
      (all,member)=law0
      duplicate_valid_admissions(cell,h,H.duplicate_bit_equality(D.valid_values(T.allowed_of(cell),
        C.cursor_door(G.cursor_of(cell))),True{},all),H.duplicate_bit_equality(D.has_height(T.allowed_of(cell),h),True{},member))
    case K.TypedUndo{}:
      (Unit{},Unit{})
    case K.TypedRedo{}:
      (Unit{},Unit{})

def FourRoute(+site:Z.RosterSite,+key:Nat) -> Type:
  Pair(J.TwiceRoute(site,key),J.TwiceRoute(site,key))

def four_from_two(+site:Z.RosterSite,+key:Nat,two:J.TwiceRoute(site,key)) -> FourRoute(site,key):
  (one,two0)=two
  (J.copy_route(site,key,one),J.copy_route(site,key,two0))

def EightRoute(+site:Z.RosterSite,+key:Nat) -> Type:
  Pair(FourRoute(site,key),FourRoute(site,key))

def eight_routes(+site:Z.RosterSite,+key:Nat, first:J.TwiceRoute(site,key)) -> EightRoute(site,key):
  (a,b)=first
  (four_from_two(site,key,J.copy_route(site,key,a)),four_from_two(site,key,J.copy_route(site,key,b)))

def step_ghost_projection(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat,+motion:G.PairedMotion,
    claim:J.GhostClaim(key,site,key,op,motion)) ->
    GhostAfter(Z.site_rows(site),K.AlreadyActive{key,op},edited(key,clock,site,op,motion)):
  match motion:
    case G.BothMoved{+status,+new}:
      +next=T.next_clock(status,clock)
      +rows=Z.insert_at(site,new)
      -before=Z.ghosts(Z.site_rows(site))
      -d={K.Receipt{K.UsedEdit{key,op},R183.status(status)}:K.Decision}
      -a=view_after(edited(key,clock,site,op,motion))
      -b={K.ActiveSnapshot{key,E.map_views(rows)}:K.Snapshot}
      -result={Some{Z.ghosts(rows)}:Maybe<&2,List<&2,R.Ghost>>}
      Equal.trans(Maybe<&2,List<&2,R.Ghost>>,R.update(d,a,before),R.update(d,b,before),result,
        Equal.cong(K.Snapshot,Maybe<&2,List<&2,R.Ghost>>,ss=>R.update(d,ss,before),a,b,
          E.snapshot_is_projected(key,next,rows)),claim)

def open_ref_after(-active:Nat,-site:Z.RosterSite,-key:Nat,-clock:Nat) ->
    {Q.reference_step(E.reference_world(active,clock,Z.site_rows(site)),R183.input(K.SettledOpen{key}))==
      right_expected(opened(key,clock,Z.site_rows(site))):Maybe<&2,Q.EpisodeAdvance>}:
  {==}

def open_ghost_after(-site:Z.RosterSite,-key:Nat,-clock:Nat) ->
    GhostAfter(Z.site_rows(site),K.SettledOpen{key},opened(key,clock,Z.site_rows(site))):
  {==}

def on_open_site(-active:Nat,+site:Z.RosterSite,+key:Nat,+clock:Nat,route:Z.ScopedSite(site,key),
    facts:U.AllFacts(Z.site_rows(site),clock)) -> BothWorlds(active,clock,Z.site_rows(site),K.SettledOpen{key}):
  +next=opened(key,clock,Z.site_rows(site))
  (next,(left_open_at_site(active,site,key,clock,route),
    (open_ref_after(active,site,key,clock),({==},(open_ghost_after(site,key,clock),({==},({==},facts)))))))

def finish_left_side(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat,
    selected:{G.key_of(Z.located(site))==key:Nat},
    in_original:Z.ScopedSite(site,key), for_domain:Z.ScopedSite(site,key), replace:Z.ScopedSite(site,key),
    admits:T.NumericAdmission(Z.located(site),op),
    fixed:{Y.static_of(G.moved_map(T.local(Z.located(site),op,1n+clock)))==Y.static_of(Z.located(site)):Y.StaticCell}) ->
    {S.advance(K.AlreadyActive{key,op},left_world(key,Z.site_rows(site)))==
      left_expected(edited(key,clock,site,op,T.local(Z.located(site),op,1n+clock))):Maybe<&2,S.Turn>}:
  +cell=Z.located(site)
  +ordinal:Nat=1n+clock
  +motion=T.local(cell,op,ordinal)
  +new=G.moved_map(motion)
  +rows=Z.site_rows(site)
  -sheets=Z.sheets(rows)
  -old=left_world(key,rows)
  -request={K.AlreadyActive{key,op}:K.Input}
  -a=S.advance(request,old)
  -b=S.use_sheet(Some{G.sheet_of(cell)},op,old)
  -c=T.left_turn(key,G.key_of(cell),sheets,motion)
  -goal=left_expected(edited(key,clock,site,op,motion))
  a_to_b=use_left_lookup(site,key,op,clock,in_original)
  H.use_repeat({G.key_of(cell)==key:Nat},{a==goal:Maybe<&2,S.Turn>},for_find=>for_reply=>
    Equal.trans(Maybe<&2,S.Turn>,a,b,goal,a_to_b,
      Equal.trans(Maybe<&2,S.Turn>,b,c,goal,
        T.actual_left(key,Z.sheets(rows),cell,op,ordinal,aligned_find_for_local(site,key,for_domain,for_find),admits),
        left_as_old_or_new(site,key,clock,op,motion,for_reply,Z.replace_at_site(site,key,new,replace,fixed),
          same_means_retain(cell,op,ordinal)))),
    copy_equals(Nat,G.key_of(cell),key,selected))

def finish_right_side(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat,
    admits:T.NumericAdmission(Z.located(site),op), route:Z.ScopedSite(site,key)) ->
    {Q.reference_step(E.reference_world(key,clock,Z.site_rows(site)),R183.input(K.AlreadyActive{key,op}))==
      right_expected(edited(key,clock,site,op,T.local(Z.located(site),op,1n+clock))):Maybe<&2,Q.EpisodeAdvance>}:
  +cell=Z.located(site)
  +ordinal:Nat=1n+clock
  +motion=T.local(cell,op,ordinal)
  +new=G.moved_map(motion)
  +operation=Q.admit_token(R183.edit(op),ordinal)
  +status=T.move_status(motion)
  -local=C.expected_target(G.cursor_of(cell),operation)
  -motion_expect=G.motion_reference(motion)
  -expected=C.target_reply(status,G.cursor_of(new))
  lift_reference_bound(key,clock,site,op,motion,
    Z.visit_at_site(site,key,operation,status,new,route,
      Equal.trans(C.TargetEffect,local,motion_expect,expected,T.actual_right(cell,op,ordinal,admits),
        right_motion_readback(motion))))

def finish_local_context(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat,
    routes:EightRoute(site,key), numbers:DualAdmission(Z.located(site),op),
    facts:U.HitFacts(site,clock)) ->
    BothWorlds(key,clock,Z.site_rows(site),K.AlreadyActive{key,op}):
  (((left_find,left_scope),(left_replace,left_key)),((right_path,ghost_path),(_,_)))=routes
  (valid_left,valid_right)=numbers
  ((names,bound),other)=facts
  +cell=Z.located(site)
  +ordinal:Nat=1n+clock
  +motion=T.local(cell,op,ordinal)
  +next=G.moved_map(motion)
  -static_old=Y.static_of(cell)
  -static_new=Y.static_of(next)
  -out=BothWorlds(key,clock,Z.site_rows(site),K.AlreadyActive{key,op})
  H.use_repeat({static_new==static_old:Y.StaticCell},out,for_replace=>for_shape=>
    H.use_repeat(Y.ClockAt(cell,clock),out,for_record=>for_future=>
      (edited(key,clock,site,op,motion),
        (finish_left_side(site,key,op,clock,Z.selected_key(site,key,left_key),left_find,left_scope,left_replace,valid_left,for_replace),
          (finish_right_side(site,key,op,clock,valid_right,right_path),
            (edit_feedback(key,clock,site,op,motion),
              (step_ghost_projection(site,key,op,clock,motion,J.ghost_typed_local(key,site,key,op,clock,ghost_path,for_record)),
                (edited_keeps_active(key,clock,site,op,motion),(P.changed_catalogue(site,next,for_shape),
                  U.finish_facts(site,op,clock,((names,for_future),other))))))))),
      Y.repeat_bound_rec(M.paired_issued(cell),clock,bound)),
    copy_equals(Y.StaticCell,static_new,static_old,Y.preserves_static(cell,op,ordinal)))

def edit_at_site(+site:Z.RosterSite,+key:Nat,+op:K.Edit,+clock:Nat,route:Z.ScopedSite(site,key),
    nums:{P.heights_ok(Z.site_rows(site))==True{}:Bool}, allowed:P.RosterAdmission(Z.site_rows(site),key,op),
    facts:U.AllFacts(Z.site_rows(site),clock)) -> BothWorlds(key,clock,Z.site_rows(site),K.AlreadyActive{key,op}):
  H.use_repeat(Z.ScopedSite(site,key),BothWorlds(key,clock,Z.site_rows(site),K.AlreadyActive{key,op}),
    for_parts=>for_policy=>finish_local_context(site,key,op,clock,eight_routes(site,key,J.copy_route(site,key,for_parts)),
      twice_admission(Z.located(site),op,P.numeric_site(site,key,op,for_policy,nums,allowed)),
      U.split_site_facts(site,clock,facts)),J.copy_route(site,key,route))

def OpenBuilder(+active:Nat,+key:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>) -> Type:
  U.AllFacts(rows,clock) -> BothWorlds(active,clock,rows,K.SettledOpen{key})

def lift_open_location(+active:Nat,+key:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,
    here:Z.Location(rows,key)) -> OpenBuilder(active,key,clock,rows):
  (+site,(same,route))=here
  %same : OpenBuilder(active,key,clock,_)
  facts=>on_open_site(active,site,key,clock,route,facts)

def EditBuilder(+key:Nat,+clock:Nat,+op:K.Edit,+rows:List<&2,G.PairedMap>) -> Type:
  {P.heights_ok(rows)==True{}:Bool} -> P.RosterAdmission(rows,key,op) -> U.AllFacts(rows,clock) ->
    BothWorlds(key,clock,rows,K.AlreadyActive{key,op})

def lift_edit_location(+key:Nat,+clock:Nat,+op:K.Edit,+rows:List<&2,G.PairedMap>,here:Z.Location(rows,key)) ->
    EditBuilder(key,clock,op,rows):
  (+site,(same,route))=here
  %same : EditBuilder(key,clock,op,_)
  valid=>numbers=>facts=>edit_at_site(site,key,op,clock,route,valid,numbers,facts)

def ExplicitBuilder(+key:Nat,-active:Nat,+clock:Nat,+op:K.Edit,+rows:List<&2,G.PairedMap>) -> Type:
  {P.heights_ok(rows)==True{}:Bool} -> P.RosterAdmission(rows,key,op) -> U.AllFacts(rows,clock) ->
    BothWorlds(active,clock,rows,K.AlreadyActive{key,op})

def explicit_target_builder(+key:Nat,+active:Nat,+clock:Nat,+op:K.Edit,+rows:List<&2,G.PairedMap>,
    actual:{key==active:Nat}, here:Z.Location(rows,active)) ->
    ExplicitBuilder(key,active,clock,op,rows):
  %Equal.sym(Nat,key,active,actual) : ExplicitBuilder(_,active,clock,op,rows)
  lift_edit_location(active,clock,op,rows,here)
