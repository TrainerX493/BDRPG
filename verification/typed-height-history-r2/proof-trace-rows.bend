import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R183
import ./common.bend as O
import ./composition.bend as S
import ./reference.bend as R
import ./proof-cursor-map.bend as G
import ./proof-roster-site.bend as Z
import ./proof-roster-view.bend as V
import ./proof-roster-ghost.bend as E
import ./proof-world-step.bend as W
import ./proof-prefix-observer.bend as N

def reference_inputs(tape:List<&2,K.Input>) -> List<&2,Q.EpisodeInput>:
  K.map_data(K.Input,Q.EpisodeInput,R183.input,tape)

def subject_rows(active:Nat,rows:List<&2,G.PairedMap>,tail:List<&2,K.Input>) -> Maybe<&2,List<&2,O.Row>>:
  S.rows(tail,Some{W.left_world(active,rows)})

def reference_raw_rows(active:Nat,clock:Nat,rows:List<&2,G.PairedMap>,tail:List<&2,K.Input>) -> Maybe<&2,List<&2,Q.OrderedObservation>>:
  Q.reference_prefixes(reference_inputs(tail),Some{E.reference_world(active,clock,rows)})

def reference_rows(active:Nat,clock:Nat,+rows:List<&2,G.PairedMap>,tail:List<&2,K.Input>) -> Maybe<&2,List<&2,O.Row>>:
  N.normalize_ref(reference_raw_rows(active,clock,rows,tail),Some{Z.ghosts(rows)})

def TracePair(-active:Nat,-clock:Nat,-rows:List<&2,G.PairedMap>,-inputs:List<&2,K.Input>) -> Type:
  V.Shared(List<&2,O.Row>,subject_rows(active,rows,inputs),reference_rows(active,clock,rows,inputs))

def left_after_out(+x:W.CommonWorldStep) -> S.World:
  W.left_world(W.after_active(x),W.after_rows(x))

def right_after_out(x:W.CommonWorldStep) -> Q.EpisodeState:
  W.PairedWorldStep{active,clock,rs,_,_}=x
  E.reference_world(active,clock,rs)

def optical_result(x:W.CommonWorldStep) -> O.ObservedTypedCommandResult:
  W.PairedWorldStep{active,_,_,status,_}=x
  O.AtMap{active,status}

def row_value(input:K.Input,before:O.View,after:O.View,x:W.CommonWorldStep) -> O.Row:
  O.ObservedRow{input,before,optical_result(x),after}

def raw_right_record(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,
    input:K.Input,+x:W.CommonWorldStep) -> Q.OrderedObservation:
  Q.ObserveStep{R183.input(input),Q.snapshot(E.reference_world(active,clock,rows)),W.ref_observed(x),
    Q.snapshot(right_after_out(x))}

def observed_k_record(+active:Nat,+clock:Nat,rows:List<&2,G.PairedMap>,+input:K.Input,+x:W.CommonWorldStep) -> K.Row:
  K.OrderedRow{input,W.view_before(active,clock,rows),W.reply_for_input(input,W.after_status(x)),W.view_after(x)}

def make_k_row(request:Maybe<&2,K.Input>,first:K.Snapshot,decision:Maybe<&2,K.Decision>,next:K.Snapshot) ->
    Maybe<&2,K.Row>:
  do Maybe<&2,K.Row>:
    actual:K.Input <- request
    result:K.Decision <- decision
    return K.OrderedRow{actual,first,result,next}

def actual_next_snapshot_is_projected(+x:W.CommonWorldStep) ->
    {R183.snapshot(Q.snapshot(right_after_out(x)))==W.view_after(x):K.Snapshot}:
  match x:
    case W.PairedWorldStep{_,_,_,_,_}:
      {==}

def reference_k_row(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+input:K.Input,+x:W.CommonWorldStep,
    receipt:W.RefFeedback(input,x)) ->
    {R183.row(raw_right_record(active,clock,rows,input,x))==
      Some{observed_k_record(active,clock,rows,input,x)}:Maybe<&2,K.Row>}:
  -before=W.view_before(active,clock,rows)
  -after=W.view_after(x)
  -observed=R183.feedback(W.ref_observed(x))
  -actual=W.reply_for_input(input,W.after_status(x))
  -reported=R183.observed_input(R183.input(input))
  -a=make_k_row(reported,before,observed,after)
  -b=make_k_row(Some{input},before,observed,after)
  -c={Some{observed_k_record(active,clock,rows,input,x)}:Maybe<&2,K.Row>}
  -raw_after=R183.snapshot(Q.snapshot(right_after_out(x)))
  -raw=make_k_row(reported,before,observed,raw_after)
  Equal.trans(Maybe<&2,K.Row>,raw,a,c,
    Equal.cong(K.Snapshot,Maybe<&2,K.Row>,obtained=>make_k_row(reported,before,observed,obtained),
      raw_after,after,actual_next_snapshot_is_projected(x)),
    Equal.trans(Maybe<&2,K.Row>,a,b,c,
      Equal.cong(Maybe<&2,K.Input>,Maybe<&2,K.Row>,got=>make_k_row(got,before,observed,after),
        reported,Some{input},N.input_roundtrip(input)),
      Equal.cong(Maybe<&2,K.Decision>,Maybe<&2,K.Row>,got=>make_k_row(Some{input},before,got,after),
        observed,Some{actual},receipt)))

def named_row(input:K.Input,before:Maybe<&2,O.View>,actual:Maybe<&2,O.ObservedTypedCommandResult>,
    after:Maybe<&2,O.View>) -> Maybe<&2,O.Row>:
  do Maybe<&2,O.Row>:
    first:O.View <- before
    result:O.ObservedTypedCommandResult <- actual
    last:O.View <- after
    return O.ObservedRow{input,first,result,last}

def pose_both_views(-i:K.Input,-v0:Maybe<&2,O.View>,-r0:Maybe<&2,O.ObservedTypedCommandResult>,
    -v1:Maybe<&2,O.View>,-before:O.View,-z:O.ObservedTypedCommandResult,-after:O.View,
    before_seen:{v0==Some{before}:Maybe<&2,O.View>},
    feedback:{r0==Some{z}:Maybe<&2,O.ObservedTypedCommandResult>},
    after_seen:{v1==Some{after}:Maybe<&2,O.View>}) ->
    {named_row(i,v0,r0,v1)==Some{O.ObservedRow{i,before,z,after}}:Maybe<&2,O.Row>}:
  %before_seen : {named_row(i,v0,r0,v1)==named_row(i,_,Some{z},Some{after}):Maybe<&2,O.Row>}
  %feedback : {named_row(i,v0,r0,v1)==named_row(i,v0,_,Some{after}):Maybe<&2,O.Row>}
  %after_seen : {named_row(i,v0,r0,v1)==named_row(i,v0,r0,_):Maybe<&2,O.Row>}
  {==}

def known_k_replies(+input:K.Input,-status:K.Status,-key:Nat,
    same:{key==W.input_target(input):Nat}) ->
    {R.actual(W.reply_for_input(input,status))==Some{O.AtMap{key,status}}:Maybe<&2,O.ObservedTypedCommandResult>}:
  match input:
    case K.SettledOpen{where0}:
      Equal.cong(Nat,Maybe<&2,O.ObservedTypedCommandResult>,k=>Some{O.AtMap{k,status}},
        where0,key,Equal.sym(Nat,key,where0,same))
    case K.AlreadyActive{where0,_}:
      Equal.cong(Nat,Maybe<&2,O.ObservedTypedCommandResult>,k=>Some{O.AtMap{k,status}},
        where0,key,Equal.sym(Nat,key,where0,same))

def row_left(+active:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+x:W.CommonWorldStep,-before:O.View,-after:O.View,
    seen0:{S.view(W.left_world(active,rows))==Some{before}:Maybe<&2,O.View>},
    seen1:{S.view(left_after_out(x))==Some{after}:Maybe<&2,O.View>}) ->
    {S.observe_turn(W.left_expected(x),i,W.left_world(active,rows))==Some{row_value(i,before,after,x)}:Maybe<&2,O.Row>}:
  match x:
    case W.PairedWorldStep{_,_,_,_,_}:
      pose_both_views(i,S.view(W.left_world(active,rows)),Some{optical_result(x)},S.view(left_after_out(x)),
        before,optical_result(x),after,seen0,{==},seen1)

def row_right(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+x:W.CommonWorldStep,-before:O.View,-after:O.View,
    seen0:{V.actual_reference_view(active,clock,rows)==Some{before}:Maybe<&2,O.View>},
    seen1:{V.actual_reference_view(W.after_active(x),W.after_clock(x),W.after_rows(x))==Some{after}:Maybe<&2,O.View>},
    key:{W.after_active(x)==W.input_target(i):Nat}) ->
    {R.project_row(observed_k_record(active,clock,rows,i,x),Z.ghosts(rows),Some{Z.ghosts(W.after_rows(x))})==
      Some{row_value(i,before,after,x)}:Maybe<&2,O.Row>}:
  match x:
    case W.PairedWorldStep{+a,+n,+maps,+status,_}:
      pose_both_views(i,V.actual_reference_view(active,clock,rows),R.actual(W.reply_for_input(i,status)),
        V.actual_reference_view(a,n,maps),before,optical_result(x),after,seen0,
        known_k_replies(i,status,a,key),seen1)

def add_left_known_row(i:K.Input,+step:Maybe<&2,S.Turn>,+world:S.World,tail:List<&2,K.Input>) ->
    Maybe<&2,List<&2,O.Row>>:
  S.join_row(S.observe_turn(step,i,world),S.rows(tail,S.next_world(step)))

def left_prefix_shape(+active:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+inputs:List<&2,K.Input>,+x:W.CommonWorldStep,
    step:{S.advance(i,W.left_world(active,rows))==W.left_expected(x):Maybe<&2,S.Turn>}) ->
    {subject_rows(active,rows,i<>inputs)==S.join_row(S.observe_turn(W.left_expected(x),i,W.left_world(active,rows)),
      subject_rows(W.after_active(x),W.after_rows(x),inputs)):Maybe<&2,List<&2,O.Row>>}:
  match x:
    case W.PairedWorldStep{_,_,_,_,_}:
      Equal.cong(Maybe<&2,S.Turn>,Maybe<&2,List<&2,O.Row>>,
        found=>add_left_known_row(i,found,W.left_world(active,rows),inputs),
        S.advance(i,W.left_world(active,rows)),W.left_expected(x),step)

def add_right_known_row(+i:Q.EpisodeInput,+step:Maybe<&2,Q.EpisodeAdvance>,world:Q.EpisodeState,
    tail:List<&2,Q.EpisodeInput>) -> Maybe<&2,List<&2,Q.OrderedObservation>>:
  Q.push_observation(Q.ordered_record(step,world,i),Q.reference_prefixes(tail,Q.after_state(step)))

def right_prefix_shape(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+inputs:List<&2,K.Input>,
    +x:W.CommonWorldStep,step:{Q.reference_step(E.reference_world(active,clock,rows),R183.input(i))==
      W.right_expected(x):Maybe<&2,Q.EpisodeAdvance>}) ->
    {reference_raw_rows(active,clock,rows,i<>inputs)==Q.push_observation(Some{raw_right_record(active,clock,rows,i,x)},
      reference_raw_rows(W.after_active(x),W.after_clock(x),W.after_rows(x),inputs)):
      Maybe<&2,List<&2,Q.OrderedObservation>>}:
  match x:
    case W.PairedWorldStep{_,_,_,_,_}:
      -iq=R183.input(i)
      -q=E.reference_world(active,clock,rows)
      -tailq=reference_inputs(inputs)
      Equal.cong(Maybe<&2,Q.EpisodeAdvance>,Maybe<&2,List<&2,Q.OrderedObservation>>,
        found=>add_right_known_row(iq,found,q,tailq),Q.reference_step(q,iq),W.right_expected(x),step)

def left_prepends(-first:Maybe<&2,O.Row>,-raw:Maybe<&2,List<&2,O.Row>>,-one:O.Row,-tail:List<&2,O.Row>,
    seen:{first==Some{one}:Maybe<&2,O.Row>},rest:{raw==Some{tail}:Maybe<&2,List<&2,O.Row>>}) ->
    {S.join_row(first,raw)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}:
  %Equal.sym(Maybe<&2,O.Row>,first,Some{one},seen) :
    {S.join_row(_,raw)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}
  %Equal.sym(Maybe<&2,List<&2,O.Row>>,raw,Some{tail},rest) :
    {S.join_row(Some{one},_)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}
  {==}

def right_prepends(-first:Maybe<&2,O.Row>,-raw:Maybe<&2,List<&2,O.Row>>,-one:O.Row,-tail:List<&2,O.Row>,
    seen:{first==Some{one}:Maybe<&2,O.Row>},rest:{raw==Some{tail}:Maybe<&2,List<&2,O.Row>>}) ->
    {R.join_row(first,raw)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}:
  %Equal.sym(Maybe<&2,O.Row>,first,Some{one},seen) :
    {R.join_row(_,raw)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}
  %Equal.sym(Maybe<&2,List<&2,O.Row>>,raw,Some{tail},rest) :
    {R.join_row(Some{one},_)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}
  {==}

def left_extend(+active:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+inputs:List<&2,K.Input>,+x:W.CommonWorldStep,
    -one:O.Row,-tail:List<&2,O.Row>,
    step:{S.advance(i,W.left_world(active,rows))==W.left_expected(x):Maybe<&2,S.Turn>},
    seen:{S.observe_turn(W.left_expected(x),i,W.left_world(active,rows))==Some{one}:Maybe<&2,O.Row>},
    rest:{subject_rows(W.after_active(x),W.after_rows(x),inputs)==Some{tail}:Maybe<&2,List<&2,O.Row>>}) ->
    {subject_rows(active,rows,i<>inputs)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}:
  -first=S.observe_turn(W.left_expected(x),i,W.left_world(active,rows))
  -others=subject_rows(W.after_active(x),W.after_rows(x),inputs)
  Equal.trans(Maybe<&2,List<&2,O.Row>>,subject_rows(active,rows,i<>inputs),S.join_row(first,others),
    Some{one<>tail},left_prefix_shape(active,rows,i,inputs,x,step),left_prepends(first,others,one,tail,seen,rest))

def right_extend(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+inputs:List<&2,K.Input>,+x:W.CommonWorldStep,
    -one:O.Row,-tail:List<&2,O.Row>, step:{Q.reference_step(E.reference_world(active,clock,rows),R183.input(i))==
      W.right_expected(x):Maybe<&2,Q.EpisodeAdvance>},
    feedback:W.RefFeedback(i,x),ghost:W.GhostAfter(rows,i,x),
    seen:{R.project_row(observed_k_record(active,clock,rows,i,x),Z.ghosts(rows),Some{Z.ghosts(W.after_rows(x))})==
      Some{one}:Maybe<&2,O.Row>},
    rest:{reference_rows(W.after_active(x),W.after_clock(x),W.after_rows(x),inputs)==Some{tail}:Maybe<&2,List<&2,O.Row>>}) ->
    {reference_rows(active,clock,rows,i<>inputs)==Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}:
  +raw=raw_right_record(active,clock,rows,i,x)
  +ordered=observed_k_record(active,clock,rows,i,x)
  +raw_tail=reference_raw_rows(W.after_active(x),W.after_clock(x),W.after_rows(x),inputs)
  +prior=Z.ghosts(rows)
  +following=Z.ghosts(W.after_rows(x))
  -first=R.project_row(ordered,prior,Some{following})
  -others=reference_rows(W.after_active(x),W.after_clock(x),W.after_rows(x),inputs)
  -initial=reference_rows(active,clock,rows,i<>inputs)
  -lifted=N.normalize_ref(Q.push_observation(Some{raw},raw_tail),Some{prior})
  -normalized=R.join_row(first,others)
  -end={Some{one<>tail}:Maybe<&2,List<&2,O.Row>>}
  a=Equal.cong(Maybe<&2,List<&2,Q.OrderedObservation>>,Maybe<&2,List<&2,O.Row>>,r=>N.normalize_ref(r,Some{prior}),
    reference_raw_rows(active,clock,rows,i<>inputs),Q.push_observation(Some{raw},raw_tail),
    right_prefix_shape(active,clock,rows,i,inputs,x,step))
  b=N.normalize_ref_push(raw,raw_tail,ordered,prior,following,reference_k_row(active,clock,rows,i,x,feedback),ghost)
  Equal.trans(Maybe<&2,List<&2,O.Row>>,initial,lifted,end,a,
    Equal.trans(Maybe<&2,List<&2,O.Row>>,lifted,normalized,end,b,right_prepends(first,others,one,tail,seen,rest)))

def complete_prefix_row(+active:Nat,+clock:Nat,+rows:List<&2,G.PairedMap>,+i:K.Input,+inputs:List<&2,K.Input>,
    +x:W.CommonWorldStep,
    left:{S.advance(i,W.left_world(active,rows))==W.left_expected(x):Maybe<&2,S.Turn>},
    right:{Q.reference_step(E.reference_world(active,clock,rows),R183.input(i))==W.right_expected(x):Maybe<&2,Q.EpisodeAdvance>},
    feedback:W.RefFeedback(i,x),ghost:W.GhostAfter(rows,i,x),key:{W.after_active(x)==W.input_target(i):Nat},
    before:V.RosterViews(active,clock,rows),after:V.RosterViews(W.after_active(x),W.after_clock(x),W.after_rows(x)),
    tail:TracePair(W.after_active(x),W.after_clock(x),W.after_rows(x),inputs)) -> TracePair(active,clock,rows,i<>inputs):
  (+current,(v0_left,v0_right))=before
  (+next,(v1_left,v1_right))=after
  (+remaining,(tail_left,tail_right))=tail
  +head=row_value(i,current,next,x)
  (head<>remaining,
    (left_extend(active,rows,i,inputs,x,head,remaining,left,row_left(active,rows,i,x,current,next,v0_left,v1_left),tail_left),
      right_extend(active,clock,rows,i,inputs,x,head,remaining,right,feedback,ghost,
        row_right(active,clock,rows,i,x,current,next,v0_right,v1_right,key),tail_right)))
