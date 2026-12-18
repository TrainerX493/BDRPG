import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./reference.bend as R
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-height-math-step.bend as M
import ./proof-typed-step.bend as T
import ./proof-reachable-invariants.bend as Y
import ./proof-roster-site.bend as Z
import ./proof-roster-ghost.bend as E
import ./proof-roster-view.bend as V

def TwiceRoute(+site:Z.RosterSite,+key:Nat) -> Type:
  Pair(Z.ScopedSite(site,key),Z.ScopedSite(site,key))

def clone_hit(-row:G.PairedMap,-tail:List<&2,G.PairedMap>,-key:Nat,
    first:Pair({Nat.is_eq(G.key_of(row),key)==True{}:Bool},{Nat.is_eq(G.key_of(row),key)==True{}:Bool}),
    further:Pair({V.known(tail,key)==False{}:Bool},{V.known(tail,key)==False{}:Bool})) ->
    TwiceRoute(Z.AtFront{row,tail},key):
  (h1,h2)=first
  (t1,t2)=further
  ((h1,t1),(h2,t2))

def clone_skip(-row:G.PairedMap,-rest:Z.RosterSite,-key:Nat,
    first:Pair({Nat.is_eq(G.key_of(row),key)==False{}:Bool},{Nat.is_eq(G.key_of(row),key)==False{}:Bool}),
    deeper:TwiceRoute(rest,key)) -> TwiceRoute(Z.SkipPeer{row,rest},key):
  (h1,h2)=first
  (t1,t2)=deeper
  ((h1,t1),(h2,t2))

def copy_route(+site:Z.RosterSite,+key:Nat,proof:Z.ScopedSite(site,key)) -> TwiceRoute(site,key):
  match site:
    case Z.AtFront{+row,+tail}:
      (here,other)=proof
      clone_hit(row,tail,key,H.duplicate_bit_equality(Nat.is_eq(G.key_of(row),key),True{},here),
        H.duplicate_bit_equality(V.known(tail,key),False{},other))
    case Z.SkipPeer{+row,+rest}:
      (miss,later)=proof
      clone_skip(row,rest,key,H.duplicate_bit_equality(Nat.is_eq(G.key_of(row),key),False{},miss),
        copy_route(rest,key,later))

def changed_keeps_map_key(+row:G.PairedMap,-h:U32,-clock:Nat) ->
    {G.key_of(M.changed_pair(row,h,1n+clock))==G.key_of(row):Nat}:
  match row:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def changed_has_exact_raw_label(+row:G.PairedMap,-h:U32,-clock:Nat) ->
    {R.raw_revision(H.ReferenceFrame(M.current_pair(M.changed_pair(row,h,1n+clock))))==1n+clock:Nat}:
  match row:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def changed_ghost_is_prefix(+row:G.PairedMap,-h:U32,-clock:Nat) ->
    {G.ghost_of(M.changed_pair(row,h,1n+clock))==R.IssuedAt{G.key_of(row),(1n+clock)<>E.raw_right(row)}:R.Ghost}:
  match row:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def GhostClaim(-active:Nat,-site:Z.RosterSite,-key:Nat,-edit:K.Edit,-motion:G.PairedMotion) -> Type:
  {R.update(K.Receipt{K.UsedEdit{key,edit},R183.status(T.move_status(motion))},
    K.ActiveSnapshot{active,E.map_views(Z.insert_at(site,G.moved_map(motion)))},Z.ghosts(Z.site_rows(site))) ==
    Some{Z.ghosts(Z.insert_at(site,G.moved_map(motion)))} : Maybe<&2,List<&2,R.Ghost>>}

def return_ledger(+x:Maybe<&2,List<&2,R.Ghost>>) ->
    {Maybe.bind(&2,List<&2,R.Ghost>,List<&2,R.Ghost>,x,v=>Some{v})==x:Maybe<&2,List<&2,R.Ghost>>}:
  match x:
    case Some{_}:
      {==}
    case None{}:
      {==}

def read_changed_ghost(-active:Nat,+site:Z.RosterSite,+key:Nat,+h:U32,+clock:Nat,
    observed:Z.ScopedSite(site,key), recorded:Z.ScopedSite(site,key), bound:Y.ClockAt(Z.located(site),clock)) ->
    GhostClaim(active,site,key,K.TypedHeight{h},T.go_height(False{},Z.located(site),h,1n+clock)):
  +row=Z.located(site)
  +new=M.changed_pair(row,h,1n+clock)
  +later=E.map_views(Z.insert_at(site,new))
  +prior=Z.ghosts(Z.site_rows(site))
  +frame=H.ReferenceFrame(M.current_pair(new))
  +current=R.raw_revision(frame)
  +ordinal : Nat = 1n+clock
  -observed_raw=R.on_changed(key,later,prior)
  -read_frame=R.current_for(later,key)
  -on_frame=Maybe.bind(&2,K.Frame,List<&2,R.Ghost>,Some{frame},
    x=>Maybe.bind(&2,List<&2,R.Ghost>,List<&2,R.Ghost>,R.record(prior,key,R.raw_revision(x)),v=>Some{v}))
  -rec=R.record(prior,key,current)
  -expected=R.record(prior,key,ordinal)
  -goal={Some{Z.ghosts(Z.insert_at(site,new))} : Maybe<&2,List<&2,R.Ghost>>}
  a=Equal.cong(Maybe<&2,K.Frame>,Maybe<&2,List<&2,R.Ghost>>,
    obs=>Maybe.bind(&2,K.Frame,List<&2,R.Ghost>,obs,
      f=>Maybe.bind(&2,List<&2,R.Ghost>,List<&2,R.Ghost>,R.record(prior,key,R.raw_revision(f)),v=>Some{v})),
    read_frame,Some{frame},E.current_after_replacement(site,key,new,observed,changed_keeps_map_key(row,h,clock)))
  c=Equal.cong(Nat,Maybe<&2,List<&2,R.Ghost>>,r=>R.record(prior,key,r),current,ordinal,
    changed_has_exact_raw_label(row,h,clock))
  d=E.record_at_site(site,key,ordinal,new,recorded,F.reference_clock_is_fresh(M.paired_issued(row),clock,bound),
    changed_ghost_is_prefix(row,h,clock))
  Equal.trans(Maybe<&2,List<&2,R.Ghost>>,observed_raw,on_frame,goal,a,
    Equal.trans(Maybe<&2,List<&2,R.Ghost>>,on_frame,rec,goal,return_ledger(R.record(prior,key,current)),
      Equal.trans(Maybe<&2,List<&2,R.Ghost>>,rec,expected,goal,c,d)))

def ghost_equal_case(+active:Nat,+site:Z.RosterSite,-key:Nat,-h:U32,-clock:Nat) ->
    GhostClaim(active,site,key,K.TypedHeight{h},T.go_height(True{},Z.located(site),h,1n+clock)):
  -new=Z.located(site)
  Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},Z.ghosts(Z.site_rows(site)),
    Z.ghosts(Z.insert_at(site,new)),Equal.sym(List<&2,R.Ghost>,Z.ghosts(Z.insert_at(site,new)),Z.ghosts(Z.site_rows(site)),
      E.copy_ghosts_among_unchanged(site,Z.located(site),{==})))

def ghost_for_height(+same:Bool,+active:Nat,+site:Z.RosterSite,+key:Nat,+h:U32,+clock:Nat, path:Z.ScopedSite(site,key),
    bound:Y.ClockAt(Z.located(site),clock)) ->
    GhostClaim(active,site,key,K.TypedHeight{h},T.go_height(same,Z.located(site),h,1n+clock)):
  match same:
    case True{}:
      ghost_equal_case(active,site,key,h,clock)
    case False{}:
      H.use_repeat(Z.ScopedSite(site,key),GhostClaim(active,site,key,K.TypedHeight{h},T.go_height(same,Z.located(site),h,1n+clock)),
        observed=>record=>read_changed_ghost(active,site,key,h,clock,observed,record,bound),copy_route(site,key,path))

def ghost_motion_keeps_ledger(+back:Bool,+cell:G.PairedMap) ->
    {G.ghost_of(G.moved_map(G.logical_move(back,cell)))==G.ghost_of(cell):R.Ghost}:
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      {==}
    case True{} G.PairedCell{_,_,_,_,_<>_,_,_,_}:
      {==}
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      {==}
    case False{} G.PairedCell{_,_,_,_,_,_<>_,_,_}:
      {==}

def leave_unissued(+which:C.CursorStatus,-active:Nat,-site:Z.RosterSite,-key:Nat,+edit:K.Edit,-new:G.PairedMap,
    not_changed:{R183.status(which)==K.Changed{}:K.Status} -> Empty,
    retained:{Z.ghosts(Z.site_rows(site))==Z.ghosts(Z.insert_at(site,new)):List<&2,R.Ghost>}) ->
    GhostClaim(active,site,key,edit,G.BothMoved{which,new}):
  match which edit:
    case C.HeightChanged{} _:
      Empty.absurd(GhostClaim(active,site,key,edit,G.BothMoved{which,new}),not_changed({==}))
    case C.SameHeight{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.SameHeight{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.SameHeight{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.InvalidHeight{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.InvalidHeight{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.InvalidHeight{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.UndoMoved{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.UndoMoved{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.UndoMoved{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.RedoMoved{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.RedoMoved{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.RedoMoved{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoUndoEntry{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoUndoEntry{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoUndoEntry{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoRedoEntry{} K.TypedHeight{_}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoRedoEntry{} K.TypedUndo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)
    case C.NoRedoEntry{} K.TypedRedo{}:
      Equal.cong(List<&2,R.Ghost>,Maybe<&2,List<&2,R.Ghost>>,v=>Some{v},
        Z.ghosts(Z.site_rows(site)),Z.ghosts(Z.insert_at(site,new)),retained)

def other_clock_status(s:K.Status) -> Type:
  match s:
    case K.Changed{}:
      Empty
    case _:
      Unit

def move_is_not_issuing(+back:Bool,+cell:G.PairedMap,
    not_expected:{R183.status(T.move_status(G.logical_move(back,cell)))==K.Changed{}:K.Status}) -> Empty:
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      %not_expected : other_clock_status(_)
      Unit{}
    case True{} G.PairedCell{_,_,_,_,_<>_,_,_,_}:
      %not_expected : other_clock_status(_)
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      %not_expected : other_clock_status(_)
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,_<>_,_,_}:
      %not_expected : other_clock_status(_)
      Unit{}

def ghost_non_height_motion(-active:Nat,+site:Z.RosterSite,-key:Nat,+edit:K.Edit,+back:Bool,
    +motion:G.PairedMotion, same:{G.logical_move(back,Z.located(site))==motion:G.PairedMotion},
    not_changed:{R183.status(T.move_status(motion))==K.Changed{}:K.Status}->Empty) ->
    GhostClaim(active,site,key,edit,motion):
  match motion:
    case G.BothMoved{+status,+new}:
      -prev = Z.ghosts(Z.site_rows(site))
      -nxt = Z.ghosts(Z.insert_at(site,new))
      exact = Equal.trans(R.Ghost,G.ghost_of(new),G.ghost_of(G.moved_map(G.logical_move(back,Z.located(site)))),
        G.ghost_of(Z.located(site)),Equal.cong(G.PairedMotion,R.Ghost,value=>G.ghost_of(G.moved_map(value)),motion,
          G.logical_move(back,Z.located(site)),Equal.sym(G.PairedMotion,G.logical_move(back,Z.located(site)),motion,same)),
        ghost_motion_keeps_ledger(back,Z.located(site)))
      leave_unissued(status,active,site,key,edit,new,not_changed,
        Equal.sym(List<&2,R.Ghost>,nxt,prev,E.copy_ghosts_among_unchanged(site,new,exact)))

def ghost_typed_local(+active:Nat,+site:Z.RosterSite,+key:Nat,edit:K.Edit,+clock:Nat,
    path:Z.ScopedSite(site,key), bound:Y.ClockAt(Z.located(site),clock)) ->
    GhostClaim(active,site,key,edit,T.local(Z.located(site),edit,1n+clock)):
  match edit:
    case K.TypedHeight{+h}:
      ghost_for_height(T.same_height(Z.located(site),h),active,site,key,h,clock,path,bound)
    case K.TypedUndo{}:
      ghost_non_height_motion(active,site,key,K.TypedUndo{},True{},G.logical_move(True{},Z.located(site)),{==},
        rare=>move_is_not_issuing(True{},Z.located(site),rare))
    case K.TypedRedo{}:
      ghost_non_height_motion(active,site,key,K.TypedRedo{},False{},G.logical_move(False{},Z.located(site)),{==},
        rare=>move_is_not_issuing(False{},Z.located(site),rare))
