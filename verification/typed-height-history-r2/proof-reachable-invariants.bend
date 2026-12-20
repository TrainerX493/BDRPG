import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ./admission.bend as D
import ./common.bend as O
import ./proof-step-invariants.bend as I
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-height-math-step.bend as M
import ./proof-typed-step.bend as T

type StaticCell is Data:
  FixedCell{key: Nat, door: U32, allowed: List<&2,U32>}

def static_of(cell: G.PairedMap) -> StaticCell:
  G.PairedCell{k,d,a,_,_,_,_,_} = cell
  FixedCell{k,d,a}

def fixed_key(s: StaticCell) -> Nat:
  FixedCell{k,_,_} = s
  k

def fixed_values(s: StaticCell) -> List<&2,U32>:
  FixedCell{_,_,a} = s
  a

def fixed_door(s: StaticCell) -> U32:
  FixedCell{_,d,_} = s
  d

def shape_key(+cell: G.PairedMap) -> {fixed_key(static_of(cell)) == G.key_of(cell) : Nat}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def shape_door(+cell: G.PairedMap) -> {fixed_door(static_of(cell)) == C.cursor_door(G.cursor_of(cell)) : U32}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def shape_values(+cell: G.PairedMap) ->
    {fixed_values(static_of(cell)) == T.allowed_of(cell) : List<&2,U32>}:
  match cell:
    case G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def height_plan_fixed(+same: Bool, +cell: G.PairedMap, -height: U32, -ordinal: Nat) ->
    {static_of(G.moved_map(T.go_height(same,cell,height,ordinal))) == static_of(cell) : StaticCell}:
  match same cell:
    case True{} G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}
    case False{} G.PairedCell{_,_,_,_,_,_,_,_}:
      {==}

def motion_plan_fixed(+back: Bool, +cell: G.PairedMap) ->
    {static_of(G.moved_map(G.logical_move(back,cell))) == static_of(cell) : StaticCell}:
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      {==}
    case True{} G.PairedCell{_,_,_,_,_ <> _,_,_,_}:
      {==}
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      {==}
    case False{} G.PairedCell{_,_,_,_,_,_ <> _,_ ,_}:
      {==}

def preserves_static(+cell: G.PairedMap, op: K.Edit, -ordinal: Nat) ->
    {static_of(G.moved_map(T.local(cell,op,ordinal))) == static_of(cell) : StaticCell}:
  match op:
    case K.TypedHeight{+value}:
      height_plan_fixed(T.same_height(cell,value),cell,value,ordinal)
    case K.TypedUndo{}:
      motion_plan_fixed(True{},cell)
    case K.TypedRedo{}:
      motion_plan_fixed(False{},cell)

def key_preserved(+cell: G.PairedMap, +op: K.Edit, +ordinal: Nat) ->
    {G.key_of(G.moved_map(T.local(cell,op,ordinal))) == G.key_of(cell) : Nat}:
  +n = G.moved_map(T.local(cell,op,ordinal))
  -kn = fixed_key(static_of(n))
  -kc = fixed_key(static_of(cell))
  Equal.trans(Nat,G.key_of(n),kn,G.key_of(cell),Equal.sym(Nat,kn,G.key_of(n),shape_key(n)),
    Equal.trans(Nat,kn,kc,G.key_of(cell),Equal.cong(StaticCell,Nat,fixed_key,static_of(n),static_of(cell),
      preserves_static(cell,op,ordinal)),shape_key(cell)))

def ClockAt(cell: G.PairedMap, clock: Nat) -> Type:
  F.RightClockBound(M.paired_issued(cell),clock)

def CellFacts(+cell: G.PairedMap, clock: Nat) -> Type:
  Pair(G.NamedFrames(cell), ClockAt(cell,clock))

def RepeatClockBound(+entries: List<&2,A.IssuedPair>, +clock: Nat) -> Type:
  Pair(F.RightClockBound(entries,clock), F.RightClockBound(entries,clock))

def repeat_bound_rec(+entries: List<&2,A.IssuedPair>, +clock: Nat, p: F.RightClockBound(entries,clock)) ->
    RepeatClockBound(entries,clock):
  match entries:
    case Nil{}:
      (Unit{},Unit{})
    case A.SameIssuance{left,+right} <> +tail:
      (top, rest) = p
      -top_type = {Nat.is_ge(clock,right) == True{} : Bool}
      -rest_type = F.RightClockBound(tail,clock)
      -out = RepeatClockBound(entries,clock)
      H.use_repeat(top_type,out, first=>second=>H.use_repeat(rest_type,out,
        older=>next=>((first,older),(second,next)),repeat_bound_rec(tail,clock,rest)),
        H.duplicate_bit_equality(Nat.is_ge(clock,right),True{},top))

def adopt_existing_clock(+cell: G.PairedMap, +clock: Nat, p: ClockAt(cell,clock)) -> ClockAt(cell,1n+clock):
  F.clock_bound_advances(M.paired_issued(cell),clock,p)

def clock_during_move(+back: Bool, +cell: G.PairedMap, -clock: Nat, p: ClockAt(cell,clock)) ->
    ClockAt(G.moved_map(G.logical_move(back,cell)),T.next_clock(T.move_status(G.logical_move(back,cell)),clock)):
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      p
    case True{} G.PairedCell{_,_,_,_,_ <> _,_,_,_}:
      p
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      p
    case False{} G.PairedCell{_,_,_,_,_,_ <> _,_,_}:
      p

def facts_during_move(+back: Bool, +cell: G.PairedMap, -clock: Nat, facts: CellFacts(cell,clock)) ->
    CellFacts(G.moved_map(G.logical_move(back,cell)),T.next_clock(T.move_status(G.logical_move(back,cell)),clock)):
  (frames, labels) = facts
  (G.move_keeps_labels(back,cell,frames), clock_during_move(back,cell,clock,labels))

def changed_facts_with_fresh_right(+cell: G.PairedMap, +height: U32, +clock: Nat,
    frames: G.NamedFrames(cell),
    old_fresh: {O.member(A.raw_ledgers(M.paired_issued(cell),False{}),1n+clock) == False{} : Bool},
    bound: ClockAt(cell,clock)) ->
    CellFacts(M.changed_pair(cell,height,1n+clock),1n+clock):
  match cell:
    case G.PairedCell{_,_,_,+now,+past,_,+ledger,_}:
      (current,(older,_)) = frames
      +fresh = M.new_left(cell)
      +right : Nat = 1n+clock
      +joined = {A.SameIssuance{fresh,right} <> ledger : List<&2,A.IssuedPair>}
      +earlier = {now <> past : List<&2,H.FramePair>}
      difference = I.actual_allocator_is_absent(A.raw_ledgers(ledger,True{}), M.b3_raw(now))
      past_names = F.extend_frame_list(earlier,ledger,fresh,right,(current,older),difference,old_fresh)
      ((A.added_names(fresh,right,ledger), (F.take_names(50n,earlier,joined,past_names),Unit{})),
        F.record_new_clock(ledger,clock,fresh,bound))

def step_height_facts(+same: Bool, +cell: G.PairedMap, +height: U32, +clock: Nat, facts: CellFacts(cell,clock)) ->
    CellFacts(G.moved_map(T.go_height(same,cell,height,1n+clock)),
      T.next_clock(T.move_status(T.go_height(same,cell,height,1n+clock)),clock)):
  match same:
    case True{}:
      facts
    case False{}:
      (frames, bound) = facts
      +issued = M.paired_issued(cell)
      H.use_repeat(F.RightClockBound(issued,clock), CellFacts(M.changed_pair(cell,height,1n+clock),1n+clock),
        for_fresh=>for_record=>changed_facts_with_fresh_right(cell,height,clock,frames,
          F.reference_clock_is_fresh(issued,clock,for_fresh),for_record), repeat_bound_rec(issued,clock,bound))

def local_reachable(+cell: G.PairedMap, +edit: K.Edit, +clock: Nat, facts: CellFacts(cell,clock)) ->
    CellFacts(G.moved_map(T.local(cell,edit,1n+clock)), T.next_clock(T.move_status(T.local(cell,edit,1n+clock)),clock)):
  match edit:
    case K.TypedHeight{+h}:
      step_height_facts(T.same_height(cell,h),cell,h,clock,facts)
    case K.TypedUndo{}:
      facts_during_move(True{},cell,clock,facts)
    case K.TypedRedo{}:
      facts_during_move(False{},cell,clock,facts)

def passive_peer(+status: C.CursorStatus, +cell: G.PairedMap, +clock: Nat, facts: CellFacts(cell,clock)) ->
    CellFacts(cell,T.next_clock(status,clock)):
  match status:
    case C.HeightChanged{}:
      (frames,bound)=facts
      (frames,adopt_existing_clock(cell,clock,bound))
    case C.SameHeight{}:
      facts
    case C.InvalidHeight{}:
      facts
    case C.UndoMoved{}:
      facts
    case C.RedoMoved{}:
      facts
    case C.NoUndoEntry{}:
      facts
    case C.NoRedoEntry{}:
      facts
