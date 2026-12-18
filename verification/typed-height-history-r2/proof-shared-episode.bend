import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./admission.bend as D
import ./composition.bend as S
import ./reference.bend as R
import ./declaration.bend as Exact
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-roster-site.bend as Z
import ./proof-roster-view.bend as V
import ./proof-roster-ghost.bend as E
import ./proof-roster-reachable.bend as U
import ./proof-seed-roster.bend as Seed
import ./proof-episode-seed-transport.bend as Initial
import ./proof-seed-bootstrap.bend as Boot
import ./proof-prefix-observer.bend as N
import ./proof-world-step.bend as W
import ./proof-trace-rows.bend as X
import ./proof-trace-induction.bend as T

def build_episode(before:Maybe<&2,O.View>,tape:Maybe<&2,List<&2,O.Row>>) -> Maybe<&2,O.Episode>:
  do Maybe<&2,O.Episode>:
    initial:O.View <- before
    observed:List<&2,O.Row> <- tape
    return O.ObservedEpisode{initial,observed}

def build_episode_empty_tape(before:Maybe<&2,O.View>) ->
    {build_episode(before,None{})==None{}:Maybe<&2,O.Episode>}:
  match before:
    case None{}:
      {==}
    case Some{_}:
      {==}

def assemble_seen(-before:Maybe<&2,O.View>,-tape:Maybe<&2,List<&2,O.Row>>,
    -initial:O.View,-history:List<&2,O.Row>,seen:{before==Some{initial}:Maybe<&2,O.View>},
    rows:{tape==Some{history}:Maybe<&2,List<&2,O.Row>>}) ->
    {build_episode(before,tape)==Some{O.ObservedEpisode{initial,history}}:Maybe<&2,O.Episode>}:
  %Equal.sym(Maybe<&2,O.View>,before,Some{initial},seen) :
    {build_episode(_,tape)==Some{O.ObservedEpisode{initial,history}}:Maybe<&2,O.Episode>}
  %Equal.sym(Maybe<&2,List<&2,O.Row>>,tape,Some{history},rows) :
    {build_episode(Some{initial},_)==Some{O.ObservedEpisode{initial,history}}:Maybe<&2,O.Episode>}
  {==}

def composed_seed_exact(+active:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:T.SetsValid(gen,sets)) ->
    {S.init(K.InitSession{active,gen},sets)==Some{W.left_world(active,Seed.paired_seeds(gen,sets))}:Maybe<&2,S.World>}:
  Equal.cong(Maybe<&2,List<&2,S.Sheet>>,Maybe<&2,S.World>,
    planned=>Maybe.bind(&2,List<&2,S.Sheet>,S.World,planned,ss=>Some{S.Current{active,ss}}),
    S.seed_sheets(gen,sets),Some{Z.sheets(Seed.paired_seeds(gen,sets))},Initial.sheets_eq(gen,sets,admissible))

def reference_seed_exact(+active:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:T.SetsValid(gen,sets)) ->
    {Q.seed_state(R183.seed(K.InitSession{active,gen}))==E.reference_world(active,0n,Seed.paired_seeds(gen,sets)):Q.EpisodeState}:
  Equal.cong(List<&2,C.CursorMap>,Q.EpisodeState,
    rs=>Q.RunningEpisode{active,active,1n,rs},
    Q.seed_rows(K.map_data(K.SeedMap,Q.InitialCursorMap,R183.seed_map,gen)),Z.cursors(Seed.paired_seeds(gen,sets)),
    Initial.cursors_eq(gen,sets,admissible))

def exact_initial_readbacks(+rows:List<&2,G.PairedMap>) ->
    {K.map_data(C.MapCursorReadback,K.MapView,R183.map_view,C.readback_peers(Z.cursors(rows)))==
      Initial.initial_raw_maps(rows):List<&2,K.MapView>}:
  match rows:
    case Nil{}:
      {==}
    case +head <> +tail:
      Equal.cong(List<&2,K.MapView>,List<&2,K.MapView>,
        more=>R183.map_view(C.readback_map(G.cursor_of(head)))<>more,
        K.map_data(C.MapCursorReadback,K.MapView,R183.map_view,C.readback_peers(Z.cursors(tail))),
        Initial.initial_raw_maps(tail),exact_initial_readbacks(tail))

def reference_seed_ghosts_exact(+active:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,
    admissible:T.SetsValid(gen,sets)) ->
    {R.initial_bookkeeping(W.view_before(active,0n,Seed.paired_seeds(gen,sets)))==
      Z.ghosts(Seed.paired_seeds(gen,sets)):List<&2,R.Ghost>}:
  +rows=Seed.paired_seeds(gen,sets)
  +maps=Z.cursors(rows)
  -read=K.map_data(C.MapCursorReadback,K.MapView,R183.map_view,C.readback_peers(maps))
  -projected=Initial.initial_raw_maps(rows)
  -target=Z.ghosts(rows)
  Equal.trans(List<&2,R.Ghost>,R.seed_bookkeeping(read),R.seed_bookkeeping(projected),target,
    Equal.cong(List<&2,K.MapView>,List<&2,R.Ghost>,R.seed_bookkeeping,read,projected,exact_initial_readbacks(rows)),
    Initial.ghosts_eq(gen,sets,admissible))

def project_converted_episode(+first:K.Snapshot,+raw:Maybe<&2,List<&2,K.Row>>) ->
    {R.project(Maybe.bind(&2,List<&2,K.Row>,K.Episode,raw,rows=>Some{K.OrderedEpisode{first,rows}}))==
      build_episode(R.view(first,R.initial_bookkeeping(first)),N.normalize_projected(raw,Some{R.initial_bookkeeping(first)})):
      Maybe<&2,O.Episode>}:
  match raw:
    case None{}:
      Equal.sym(Maybe<&2,O.Episode>,build_episode(R.view(first,R.initial_bookkeeping(first)),None{}),None{},
        build_episode_empty_tape(R.view(first,R.initial_bookkeeping(first))))
    case Some{_}:
      {==}

def project_reference_episode(+first:Q.CursorSnapshot,+raw:Maybe<&2,List<&2,Q.OrderedObservation>>) ->
    {R.project(R183.observed_episode(Q.add_initial(raw,first)))==
      build_episode(R.view(R183.snapshot(first),R.initial_bookkeeping(R183.snapshot(first))),
        N.normalize_ref(raw,Some{R.initial_bookkeeping(R183.snapshot(first))})):Maybe<&2,O.Episode>}:
  match raw:
    case None{}:
      Equal.sym(Maybe<&2,O.Episode>,build_episode(R.view(R183.snapshot(first),R.initial_bookkeeping(R183.snapshot(first))),None{}),
        None{},build_episode_empty_tape(R.view(R183.snapshot(first),R.initial_bookkeeping(R183.snapshot(first)))))
    case Some{observed}:
      project_converted_episode(R183.snapshot(first),N.convert_rows(observed))

def ref_from_state(+q:Q.EpisodeState,inputs:List<&2,Q.EpisodeInput>) -> Maybe<&2,O.Episode>:
  R.project(R183.observed_episode(Q.add_initial(Q.reference_prefixes(inputs,Some{q}),Q.snapshot(q))))

def reference_from_paired(+active:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    seed_read:T.SetsValid(gen,sets),ghost_read:T.SetsValid(gen,sets)) ->
    {R.episode(K.InitSession{active,gen},inputs)==
      build_episode(V.actual_reference_view(active,0n,Seed.paired_seeds(gen,sets)),
        X.reference_rows(active,0n,Seed.paired_seeds(gen,sets),inputs)):Maybe<&2,O.Episode>}:
  +rows=Seed.paired_seeds(gen,sets)
  +q_new=E.reference_world(active,0n,rows)
  +q_input=X.reference_inputs(inputs)
  +q_first=Q.snapshot(q_new)
  +raw=Q.reference_prefixes(q_input,Some{q_new})
  -before=R183.snapshot(q_first)
  -first_q=Q.seed_state(R183.seed(K.InitSession{active,gen}))
  -old_store=R.initial_bookkeeping(before)
  -store=Z.ghosts(rows)
  -a=R.episode(K.InitSession{active,gen},inputs)
  -b=ref_from_state(q_new,q_input)
  -c=build_episode(R.view(before,old_store),N.normalize_ref(raw,Some{old_store}))
  -d=build_episode(V.actual_reference_view(active,0n,rows),X.reference_rows(active,0n,rows,inputs))
  p=Equal.cong(Q.EpisodeState,Maybe<&2,O.Episode>,current=>ref_from_state(current,q_input),first_q,q_new,
    reference_seed_exact(active,gen,sets,seed_read))
  q=project_reference_episode(q_first,raw)
  r=Equal.cong(List<&2,R.Ghost>,Maybe<&2,O.Episode>,
    prior=>build_episode(R.view(before,prior),N.normalize_ref(raw,Some{prior})),
    old_store,store,reference_seed_ghosts_exact(active,gen,sets,ghost_read))
  Equal.trans(Maybe<&2,O.Episode>,a,b,d,p,Equal.trans(Maybe<&2,O.Episode>,b,c,d,q,r))

def both_episodes_nonempty(-a:Maybe<&2,O.Episode>,-b:Maybe<&2,O.Episode>,-episode:O.Episode,
    actual:{a==Some{episode}:Maybe<&2,O.Episode>}, expected:{b==Some{episode}:Maybe<&2,O.Episode>}) ->
    Exact.complete(a,b):
  %Equal.sym(Maybe<&2,O.Episode>,a,Some{episode},actual) : Exact.complete(_,b)
  %Equal.sym(Maybe<&2,O.Episode>,b,Some{episode},expected) : Exact.complete(Some{episode},_)
  {==}

def RootObligation(active:Nat,gen:List<&2,K.SeedMap>,sets:List<&2,O.AllowedMap>,inputs:List<&2,K.Input>,
    -approval:{D.admitted(K.InitSession{active,gen},sets,inputs)==True{}:Bool}) -> Type:
  Exact.SharedTypedHeightHistory(K.InitSession{active,gen},sets,inputs,approval)

def finish_episode(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    -approval:{D.admitted(K.InitSession{a,gen},sets,inputs)==True{}:Bool},
    left_init:T.SetsValid(gen,sets),right_init:T.SetsValid(gen,sets),right_ghost:T.SetsValid(gen,sets),
    seen:V.RosterViews(a,0n,Seed.paired_seeds(gen,sets)),passed:X.TracePair(a,0n,Seed.paired_seeds(gen,sets),inputs)) ->
    RootObligation(a,gen,sets,inputs,approval):
  (+first,(seen_left,seen_right))=seen
  (+trace,(left_tape,right_tape))=passed
  +state=Seed.paired_seeds(gen,sets)
  -initial={K.InitSession{a,gen}:K.Seed}
  -whole={O.ObservedEpisode{first,trace}:O.Episode}
  -left=S.episode(initial,sets,inputs)
  -mid=build_episode(S.view(W.left_world(a,state)),X.subject_rows(a,state,inputs))
  -right=R.episode(initial,inputs)
  -other=build_episode(V.actual_reference_view(a,0n,state),X.reference_rows(a,0n,state,inputs))
  -goal={Some{whole}:Maybe<&2,O.Episode>}
  lead=Equal.cong(Maybe<&2,S.World>,Maybe<&2,O.Episode>,world=>S.episode_from(world,inputs),
    S.init(initial,sets),Some{W.left_world(a,state)},composed_seed_exact(a,gen,sets,left_init))
  actual=Equal.trans(Maybe<&2,O.Episode>,left,mid,goal,lead,
    assemble_seen(S.view(W.left_world(a,state)),X.subject_rows(a,state,inputs),first,trace,seen_left,left_tape))
  expected=Equal.trans(Maybe<&2,O.Episode>,right,other,goal,reference_from_paired(a,gen,sets,inputs,right_init,right_ghost),
    assemble_seen(V.actual_reference_view(a,0n,state),X.reference_rows(a,0n,state,inputs),first,trace,seen_right,right_tape))
  both_episodes_nonempty(left,right,whole,actual,expected)

def InitialPremises(-a:Nat,-gen:List<&2,K.SeedMap>,-sets:List<&2,O.AllowedMap>,-inputs:List<&2,K.Input>) -> Type:
  T.SeedValid(gen) & T.SeedKnown(gen,a) & T.SetsValid(gen,sets) & T.AllowedActions(inputs,gen,a) & T.AllowedValues(inputs,sets)

def mix_seed_admission(-a:Nat,-gen:List<&2,K.SeedMap>,-sets:List<&2,O.AllowedMap>,-inputs:List<&2,K.Input>,
    core:Pair(T.SeedValid(gen),T.SeedKnown(gen,a)), values:Pair(T.SetsValid(gen,sets),T.AllowedValues(inputs,sets)),
    acts:T.AllowedActions(inputs,gen,a)) -> InitialPremises(a,gen,sets,inputs):
  (s,known)=core
  (all_sets,vals)=values
  (s,(known,(all_sets,(acts,vals))))

def unpack_inner_admitted(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    core:Pair({K.valid_seed(K.InitSession{a,gen})==True{}:Bool},T.AllowedActions(inputs,gen,a)),
    vals:Pair(T.SetsValid(gen,sets),T.AllowedValues(inputs,sets))) -> InitialPremises(a,gen,sets,inputs):
  (seed_ok,acts)=core
  mix_seed_admission(a,gen,sets,inputs,Boot.split_yes(K.valid_roster(gen),K.known(gen,a),seed_ok),vals,acts)

def unpack_domain_premises(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    pair:Pair({K.admitted(K.InitSession{a,gen},inputs)==True{}:Bool},
      {Bool.and(D.valid_sets(gen,sets),D.admits_values(inputs,sets))==True{}:Bool})) ->
    InitialPremises(a,gen,sets,inputs):
  (core,sets_and_value)=pair
  unpack_inner_admitted(a,gen,sets,inputs,
    Boot.split_yes(K.valid_seed(K.InitSession{a,gen}),K.admits_actions(inputs,gen,a),core),
    Boot.split_yes(D.valid_sets(gen,sets),D.admits_values(inputs,sets),sets_and_value))

def take_initial_view(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    -owner_approval:{D.admitted(K.InitSession{a,gen},sets,inputs)==True{}:Bool},
    left:T.SetsValid(gen,sets),right:T.SetsValid(gen,sets),ghost:T.SetsValid(gen,sets), tracing:T.SeedValid(gen),
    known:T.SeedKnown(gen,a),acts:T.AllowedActions(inputs,gen,a),allowed:T.AllowedValues(inputs,sets),
    initial:T.SetsValid(gen,sets),view:T.ReadyViews(a,0n,Seed.paired_seeds(gen,sets))) ->
    RootObligation(a,gen,sets,inputs,owner_approval):
  (seen,ready)=view
  finish_episode(a,gen,sets,inputs,owner_approval,left,right,ghost,seen,
    T.admitted_prefix(inputs,a,0n,Seed.paired_seeds(gen,sets),gen,sets,tracing,initial,{==},(known,acts),allowed,ready))

def use_retained_inputs(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    -owner_approval:{D.admitted(K.InitSession{a,gen},sets,inputs)==True{}:Bool},
    valid: T.Eight(T.SetsValid(gen,sets)), review:T.SeedValid(gen), tracing:T.SeedValid(gen),known:T.SeedKnown(gen,a),
    acts:T.AllowedActions(inputs,gen,a), allowed:T.AllowedValues(inputs,sets)) ->
    RootObligation(a,gen,sets,inputs,owner_approval):
  (((for_left,for_right),(for_ghost,for_views)),((for_trace,_),(_,_)))=valid
  +start=Seed.paired_seeds(gen,sets)
  take_initial_view(a,gen,sets,inputs,owner_approval,for_left,for_right,for_ghost,tracing,known,acts,allowed,for_trace,
    T.before_views(a,0n,start,Boot.unique_from_valid_seeds(gen,sets,for_views,review),U.start_facts(gen,sets)))

def finish_from_admission(+a:Nat,+gen:List<&2,K.SeedMap>,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    -owner_approval:{D.admitted(K.InitSession{a,gen},sets,inputs)==True{}:Bool},
    facts:InitialPremises(a,gen,sets,inputs)) -> RootObligation(a,gen,sets,inputs,owner_approval):
  (seed,(known,(rules,(acts,allowed))))=facts
  +start=Seed.paired_seeds(gen,sets)
  -out=RootObligation(a,gen,sets,inputs,owner_approval)
  H.use_repeat(T.SeedValid(gen),out,for_initial=>for_trace=>
    use_retained_inputs(a,gen,sets,inputs,owner_approval,
      T.eight_equal(Bool,D.valid_sets(gen,sets),True{},rules),for_initial,for_trace,known,acts,allowed),
    W.copy_equals(Bool,K.valid_roster(gen),True{},seed))

def prove(+initial:K.Seed,+sets:List<&2,O.AllowedMap>,+inputs:List<&2,K.Input>,
    admitted:{D.admitted(initial,sets,inputs)==True{}:Bool}) ->
    Exact.SharedTypedHeightHistory(initial,sets,inputs,admitted):
  match initial:
    case K.InitSession{+active,+gen}:
      +extra=Bool.and(D.valid_sets(gen,sets),D.admits_values(inputs,sets))
      finish_from_admission(active,gen,sets,inputs,admitted,
        unpack_domain_premises(active,gen,sets,inputs,Boot.split_yes(K.admitted(initial,inputs),extra,admitted)))
