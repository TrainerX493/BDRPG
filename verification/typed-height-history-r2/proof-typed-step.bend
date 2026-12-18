import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/ordered_cursor_prefix.bend as Q
import ../ordinary-history-161/approved/sources/reference_boundary.bend as R
import ../wall-height-160/approved/apply_port.bend as P
import ../wall-height-160/approved/apply_subject.bend as B3
import ./admission.bend as D
import ./books.bend as B
import ./common.bend as O
import ./composition.bend as S
import ./proof-ledger.bend as L
import ./proof-step-invariants.bend as I
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-cursor-map.bend as G
import ./proof-issuance-bound.bend as F
import ./proof-height-arithmetic.bend as N
import ./proof-admitted-values.bend as V
import ./proof-height-math-step.bend as M

def allowed_of(cell: G.PairedMap) -> List<&2, U32>:
  G.PairedCell{_, _, vals, _, _, _, _, _} = cell
  vals

def go_height(same: Bool, cell: G.PairedMap, h: U32, ordinal: Nat) -> G.PairedMotion:
  match same:
    case True{}:
      G.BothMoved{C.SameHeight{}, cell}
    case False{}:
      G.BothMoved{C.HeightChanged{}, M.changed_pair(cell, h, ordinal)}

def same_height(cell: G.PairedMap, h: U32) -> Bool:
  U32.is_eq(C.cursor_height(G.cursor_of(cell)), h)

def local(+cell: G.PairedMap, edit: K.Edit, ordinal: Nat) -> G.PairedMotion:
  match edit:
    case K.TypedHeight{+h}:
      go_height(same_height(cell, h), cell, h, ordinal)
    case K.TypedUndo{}:
      G.logical_move(True{}, cell)
    case K.TypedRedo{}:
      G.logical_move(False{}, cell)

def move_status(out: G.PairedMotion) -> C.CursorStatus:
  G.BothMoved{s, _} = out
  s

def next_clock(s: C.CursorStatus, clock: Nat) -> Nat:
  match s:
    case C.HeightChanged{}:
      1n+clock
    case _:
      clock

def ordinal_matches(s: C.CursorStatus, -clock: Nat) ->
    {Q.ordinal_after(s, 1n+clock) == 1n+next_clock(s, clock) : Nat}:
  match s:
    case C.HeightChanged{}:
      {==}
    case C.SameHeight{}:
      {==}
    case C.InvalidHeight{}:
      {==}
    case C.UndoMoved{}:
      {==}
    case C.RedoMoved{}:
      {==}
    case C.NoUndoEntry{}:
      {==}
    case C.NoRedoEntry{}:
      {==}

def NumericAdmission(cell: G.PairedMap, op: K.Edit) -> Type:
  match op:
    case K.TypedHeight{h}:
      Pair({D.valid_values(allowed_of(cell), C.cursor_door(G.cursor_of(cell))) == True{} : Bool},
        {D.has_height(allowed_of(cell), h) == True{} : Bool})
    case _:
      Unit

def equal_orientation(+cell: G.PairedMap, +h: U32) ->
    {Nat.is_eq(U32.to_nat(h), B3.prior_height(G.book_of(cell))) == same_height(cell, h) : Bool}:
  match cell:
    case G.PairedCell{_, _, _, H.AlignedFrame{old, _, _, _}, _, _, _, _}:
      N.height_eq_flipped(h, old)

def listed_for_b3(+cell: G.PairedMap, +height: U32,
    listed: {D.has_height(allowed_of(cell), height) == True{} : Bool}) ->
    {B3.in_values(U32.to_nat(height), S.heights(allowed_of(cell))) == True{} : Bool}:
  Equal.trans(Bool, B3.in_values(U32.to_nat(height), S.heights(allowed_of(cell))),
    D.has_height(allowed_of(cell), height), True{}, N.height_member(allowed_of(cell), height), listed)

def RightLocal(-cell: G.PairedMap, -op: K.Edit, -ordinal: Nat) -> Type:
  {C.expected_target(G.cursor_of(cell), Q.admit_token(R.edit(op), ordinal)) ==
    G.motion_reference(local(cell, op, ordinal)) : C.TargetEffect}

def check_right_height(+same: Bool, +cell: G.PairedMap, +h: U32, +ordinal: Nat,
    truth: {same_height(cell,h) == same : Bool},
    valid: {C.height_v1(C.cursor_door(G.cursor_of(cell)), h) == True{} : Bool}) ->
    {C.expected_target(G.cursor_of(cell), C.BoundHeight{h,ordinal,ordinal}) ==
      G.motion_reference(go_height(same, cell, h, ordinal)) : C.TargetEffect}:
  match same:
    case True{}:
      M.reference_equal_matches(cell,h,ordinal,valid,truth)
    case False{}:
      M.reference_changed_matches(cell,h,ordinal,valid,truth)

def right_of_moves(-back: Bool, -cell: G.PairedMap, paired: G.BothActualMoves(back,cell)) ->
    {C.expected_target(G.cursor_of(cell), G.cursor_op(back)) ==
      G.motion_reference(G.logical_move(back,cell)) : C.TargetEffect}:
  (_, actual) = paired
  actual

def actual_right(+cell: G.PairedMap, +edit: K.Edit, +ordinal: Nat,
    admit: NumericAdmission(cell,edit)) -> RightLocal(cell,edit,ordinal):
  match edit:
    case K.TypedHeight{+h}:
      (all, listed) = admit
      check_right_height(same_height(cell,h), cell, h, ordinal, {==},
        V.listed_height_is_valid(allowed_of(cell), h, C.cursor_door(G.cursor_of(cell)), all, listed))
    case K.TypedUndo{}:
      right_of_moves(True{}, cell, G.moves_are_actual(True{},cell))
    case K.TypedRedo{}:
      right_of_moves(False{}, cell, G.moves_are_actual(False{},cell))

def left_turn(+active: Nat, +key: Nat, +rows: List<&2,S.Sheet>, out: G.PairedMotion) -> Maybe<&2,S.Turn>:
  match out:
    case G.BothMoved{C.SameHeight{}, _}:
      Some{S.Advanced{S.Current{active,rows}, O.AtMap{key,K.UnchangedHeight{}}}}
    case G.BothMoved{status, cell}:
      Some{S.Advanced{S.Current{active,S.replace(rows,key,G.book_of(cell))}, O.AtMap{key,R.status(status)}}}

def LeftLocal(-active: Nat, -rows: List<&2,S.Sheet>, -cell: G.PairedMap,
    -edit: K.Edit, -ordinal: Nat) -> Type:
  {S.use_sheet(Some{G.sheet_of(cell)}, edit, S.Current{active,rows}) ==
    left_turn(active, G.key_of(cell), rows, local(cell,edit,ordinal)) : Maybe<&2,S.Turn>}

def StillFound(-rows: List<&2,S.Sheet>, -cell: G.PairedMap) -> Type:
  {S.find_sheet(rows, G.key_of(cell)) == Some{G.sheet_of(cell)} : Maybe<&2,S.Sheet>}

def read_paired_move(-active: Nat, -rows: List<&2,S.Sheet>, -key: Nat, +motion: G.PairedMotion,
    not_same: {R.status(move_status(motion)) == K.UnchangedHeight{} : K.Status} -> Empty) ->
    {S.take_move(G.motion_book(motion), key, S.Current{active,rows}) ==
      left_turn(active,key,rows,motion) : Maybe<&2,S.Turn>}:
  match motion:
    case G.BothMoved{C.SameHeight{}, _}:
      Empty.absurd({S.take_move(G.motion_book(motion),key,S.Current{active,rows}) ==
        left_turn(active,key,rows,motion) : Maybe<&2,S.Turn>}, not_same({==}))
    case G.BothMoved{C.HeightChanged{}, _}:
      {==}
    case G.BothMoved{C.InvalidHeight{}, _}:
      {==}
    case G.BothMoved{C.UndoMoved{}, _}:
      {==}
    case G.BothMoved{C.RedoMoved{}, _}:
      {==}
    case G.BothMoved{C.NoUndoEntry{}, _}:
      {==}
    case G.BothMoved{C.NoRedoEntry{}, _}:
      {==}

def from_matching_moves(+active: Nat, +rows: List<&2,S.Sheet>, +back: Bool, +cell: G.PairedMap,
    +motion: G.PairedMotion, actual: {B.history(back,G.book_of(cell)) == G.motion_book(motion) : Maybe<&2,B.MovedBook>},
    not_same: {R.status(move_status(motion)) == K.UnchangedHeight{} : K.Status} -> Empty) ->
    {S.take_move(B.history(back,G.book_of(cell)), G.key_of(cell), S.Current{active,rows}) ==
      left_turn(active, G.key_of(cell), rows, motion) : Maybe<&2,S.Turn>}:
  -k = G.key_of(cell)
  -w = {S.Current{active,rows} : S.World}
  -history = B.history(back,G.book_of(cell))
  -m = G.motion_book(motion)
  Equal.trans(Maybe<&2,S.Turn>,S.take_move(history,k,w),S.take_move(m,k,w),left_turn(active,k,rows,motion),
    Equal.cong(Maybe<&2,B.MovedBook>,Maybe<&2,S.Turn>,picked=>S.take_move(picked,k,w),history,m,actual),
    read_paired_move(active,rows,k,motion,not_same))

def moved_is_not_same(s: K.Status) -> Type:
  match s:
    case K.UnchangedHeight{}:
      Empty
    case _:
      Unit

def only_moves(+back: Bool, +cell: G.PairedMap,
    no: {R.status(move_status(G.logical_move(back,cell))) == K.UnchangedHeight{} : K.Status}) -> Empty:
  match back cell:
    case True{} G.PairedCell{_,_,_,_,Nil{},_,_,_}:
      %no : moved_is_not_same(_)
      Unit{}
    case True{} G.PairedCell{_,_,_,_,_ <> _,_,_,_}:
      %no : moved_is_not_same(_)
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,Nil{},_,_}:
      %no : moved_is_not_same(_)
      Unit{}
    case False{} G.PairedCell{_,_,_,_,_,_ <> _,_,_}:
      %no : moved_is_not_same(_)
      Unit{}

def left_of_moves(+active: Nat, +rows: List<&2,S.Sheet>, +back: Bool, +cell: G.PairedMap,
    paired: G.BothActualMoves(back,cell)) ->
    {S.take_move(B.history(back,G.book_of(cell)), G.key_of(cell), S.Current{active,rows}) ==
      left_turn(active, G.key_of(cell), rows, G.logical_move(back,cell)) : Maybe<&2,S.Turn>}:
  (book, _) = paired
  from_matching_moves(active,rows,back,cell,G.logical_move(back,cell),book, no=>only_moves(back,cell,no))

def actual_write_finish(+active: Nat, +rows: List<&2,S.Sheet>, +cell: G.PairedMap, +h: U32,
    +ordinal: Nat, found: StillFound(rows,cell)) ->
    {S.take_commit(G.key_of(cell), G.key_of(cell), G.book_of(cell),
      B3.committed(G.book_of(cell), U32.to_nat(h), 49n), S.Current{active,rows}) ==
      left_turn(active,G.key_of(cell),rows,go_height(False{},cell,h,ordinal)) : Maybe<&2,S.Turn>}:
  +key = G.key_of(cell)
  +before = G.book_of(cell)
  +after = B3.committed(before,U32.to_nat(h),49n)
  -gate = B.new_issuance(before,after)
  -world = {S.Current{active,rows} : S.World}
  -next = G.book_of(M.changed_pair(cell,h,ordinal))
  -on_old = S.update_if_known(True{},key,after,world)
  -old_result = {Some{S.Advanced{S.Current{active,S.replace(rows,key,after)},O.AtMap{key,K.Changed{}}}} : Maybe<&2,S.Turn>}
  -goal = left_turn(active,key,rows,go_height(False{},cell,h,ordinal))
  ready = Equal.cong(Bool,Bool,test => Bool.and(test,gate),Nat.is_eq(key,key),True{},L.nat_self(key))
  allow = Equal.trans(Bool,Bool.and(Nat.is_eq(key,key),gate),gate,True{},
    ready,I.actual_commit_passes_ledger_gate(before,U32.to_nat(h),49n))
  advance = Equal.cong(Bool,Maybe<&2,S.Turn>,test => S.update_if_known(test,key,after,world),
    Bool.and(Nat.is_eq(key,key),gate),True{},allow)
  selected = Equal.cong(Maybe<&2,S.Sheet>,Maybe<&2,S.Turn>,
    x=>Maybe.bind(&2,S.Sheet,S.Turn,x,_=>Some{S.Advanced{S.Current{active,S.replace(rows,key,after)},O.AtMap{key,K.Changed{}}}}),
    S.find_sheet(rows,key), Some{G.sheet_of(cell)}, found)
  lifted = Equal.cong(P.Snapshot,Maybe<&2,S.Turn>,
    book=>Some{S.Advanced{S.Current{active,S.replace(rows,key,book)},O.AtMap{key,K.Changed{}}}}, after, next,
    Equal.sym(P.Snapshot,next,after,M.changed_book_matches(cell,h,ordinal)))
  Equal.trans(Maybe<&2,S.Turn>,S.take_commit(key,key,before,after,world),on_old,goal,advance,
    Equal.trans(Maybe<&2,S.Turn>,on_old,old_result,goal,selected,lifted))

def delivered_turn_return(result: Maybe<&2,S.Turn>) ->
    {Maybe.bind(&2,S.Turn,S.Turn,result,value=>Some{value}) == result : Maybe<&2,S.Turn>}:
  match result:
    case Some{_}:
      {==}
    case None{}:
      {==}

def checked_left_height(+same: Bool, +active: Nat, +rows: List<&2,S.Sheet>, +cell: G.PairedMap,
    +h: U32, +ordinal: Nat, found: StillFound(rows,cell),
    allowed: {B3.in_values(U32.to_nat(h), S.heights(allowed_of(cell))) == True{} : Bool},
    equal: {Nat.is_eq(U32.to_nat(h), B3.prior_height(G.book_of(cell))) == same : Bool}) ->
    {S.use_sheet(Some{G.sheet_of(cell)}, K.TypedHeight{h}, S.Current{active,rows}) ==
      left_turn(active,G.key_of(cell),rows,go_height(same,cell,h,ordinal)) : Maybe<&2,S.Turn>}:
  match same cell:
    case True{} G.PairedCell{_,_,_,_,_,_,_,_}:
      +k = G.key_of(cell)
      +b = G.book_of(cell)
      +values = S.heights(allowed_of(cell))
      +w = {S.Current{active,rows} : S.World}
      -o = M.delivered_offer(k,U32.to_nat(h))
      -observed = S.observed_height(S.settled_height(k,h,b,values))
      -composition = S.use_sheet(Some{G.sheet_of(cell)}, K.TypedHeight{h}, w)
      -goal = left_turn(active,k,rows,go_height(same,cell,h,ordinal))
      Equal.cong(Maybe<&2,S.HeightObservation>,Maybe<&2,S.Turn>, result=>S.take_height(result,b,w),
        observed,Some{S.NoWrite{o}},M.observed_height_equal(k,h,b,values,allowed,equal))
    case False{} G.PairedCell{_,_,_,_,_,_,_,_}:
      +k = G.key_of(cell)
      +b = G.book_of(cell)
      +values = S.heights(allowed_of(cell))
      +w = {S.Current{active,rows} : S.World}
      -o = M.delivered_offer(k,U32.to_nat(h))
      -observed = S.observed_height(S.settled_height(k,h,b,values))
      -composition = S.use_sheet(Some{G.sheet_of(cell)}, K.TypedHeight{h}, w)
      -goal = left_turn(active,k,rows,go_height(same,cell,h,ordinal))
      +after = B3.committed(b,U32.to_nat(h),49n)
      -raw = {Some{S.Wrote{o,o,after}} : Maybe<&2,S.HeightObservation>}
      -mid = S.take_height(raw,b,w)
      Equal.trans(Maybe<&2,S.Turn>,composition,mid,goal,
        Equal.cong(Maybe<&2,S.HeightObservation>,Maybe<&2,S.Turn>, result=>S.take_height(result,b,w),
          observed,raw,M.observed_height_changed(k,h,b,values,allowed,equal)),
        Equal.trans(Maybe<&2,S.Turn>,mid,S.take_commit(k,k,b,after,w),goal,
          delivered_turn_return(S.take_commit(k,k,b,after,w)),
          actual_write_finish(active,rows,cell,h,ordinal,found)))

def actual_left(+active: Nat, +rows: List<&2,S.Sheet>, +cell: G.PairedMap, +op: K.Edit,
    +ordinal: Nat, found: StillFound(rows,cell), admit: NumericAdmission(cell,op)) ->
    LeftLocal(active,rows,cell,op,ordinal):
  match cell op:
    case G.PairedCell{_,_,_,_,_,_,_,_} K.TypedHeight{+h}:
      (_, listed) = admit
      checked_left_height(same_height(cell,h),active,rows,cell,h,ordinal,found,
        listed_for_b3(cell,h,listed),equal_orientation(cell,h))
    case G.PairedCell{_,_,_,_,_,_,_,_} K.TypedUndo{}:
      left_of_moves(active,rows,True{},cell,G.moves_are_actual(True{},cell))
    case G.PairedCell{_,_,_,_,_,_,_,_} K.TypedRedo{}:
      left_of_moves(active,rows,False{},cell,G.moves_are_actual(False{},cell))
