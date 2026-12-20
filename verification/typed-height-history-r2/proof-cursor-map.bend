import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../ordinary-history-161/approved/sources/bound_cursor_candidate.bend as C
import ../ordinary-history-161/approved/sources/reference_boundary.bend as Q
import ../wall-height-160/approved/apply_port.bend as P
import ./books.bend as B
import ./composition.bend as S
import ./reference.bend as R
import ./proof-step-invariants.bend as I
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H
import ./proof-map-relation.bend as M

# Relational witnesses only. A map relation will connect these projections to
# each independent transition's actual output, not feed either to the other.
type PairedMap is Data:
  PairedCell{key: Nat, door: U32, allowed: List<&2, U32>, current: H.FramePair,
    past: List<&2, H.FramePair>, future: List<&2, H.FramePair>,
    issued: List<&2, A.IssuedPair>, dirty: Bool}

def key_of(cell: PairedMap) -> Nat:
  PairedCell{k, _, _, _, _, _, _, _} = cell
  k

def book_of(cell: PairedMap) -> P.Snapshot:
  PairedCell{_, _, _, now, past, future, issued, dirty} = cell
  M.embedded_book(now, past, future, issued, dirty, P.Protected{Nil{}, Nil{}})

def sheet_of(+cell: PairedMap) -> S.Sheet:
  PairedCell{key, _, allowed, _, _, _, _, _} = cell
  S.WithBook{key, S.heights(allowed), book_of(cell)}

def ghost_of(cell: PairedMap) -> R.Ghost:
  PairedCell{k, _, _, _, _, _, issued, _} = cell
  R.IssuedAt{k, A.raw_ledgers(issued, False{})}

def cursor_frame(pair: H.FramePair) -> C.CursorFrame:
  H.AlignedFrame{h, _, raw, id} = pair
  C.HeightFrame{id, raw, h}

def cursor_frames(frames: List<&2, H.FramePair>) -> List<&2, C.CursorFrame>:
  match frames:
    case Nil{}:
      Nil{}
    case head <> tail:
      cursor_frame(head) <> cursor_frames(tail)

def cursor_of(cell: PairedMap) -> C.CursorMap:
  PairedCell{k, door, _, now, past, future, _, _} = cell
  C.MapCursor{k, door, cursor_frames(past), cursor_frame(now), cursor_frames(future)}

def project_frame_agrees(+p: H.FramePair) -> {Q.frame(cursor_frame(p)) == H.ReferenceFrame(p) : K.Frame}:
  match p:
    case H.AlignedFrame{_, _, _, _}:
      {==}

def FrameSequenceProjection(-fs: List<&2, H.FramePair>) -> Type:
  {K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(fs)) ==
    H.reference_frames(fs) : List<&2, K.Frame>}

def project_frames_cons(-head: H.FramePair, -tail: List<&2, H.FramePair>,
    first: {Q.frame(cursor_frame(head)) == H.ReferenceFrame(head) : K.Frame},
    rest: FrameSequenceProjection(tail)) -> FrameSequenceProjection(head <> tail):
  %first : {Q.frame(cursor_frame(head)) <> K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(tail)) ==
    _ <> H.reference_frames(tail) : List<&2, K.Frame>}
  %rest : {Q.frame(cursor_frame(head)) <> K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(tail)) ==
    Q.frame(cursor_frame(head)) <> _ : List<&2, K.Frame>}
  {==}

def project_frames_agree(+fs: List<&2, H.FramePair>) -> FrameSequenceProjection(fs):
  match fs:
    case Nil{}:
      {==}
    case +head <> +tail:
      project_frames_cons(head, tail, project_frame_agrees(head), project_frames_agree(tail))

def flag_for_cursor(+fs: List<&2, H.FramePair>) ->
    {Bool.not(List.is_empty(&2, C.CursorFrame, cursor_frames(fs))) == M.reference_has(fs) : Bool}:
  match fs:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def RefMapParts(-key: Nat, -door: U32, -now: H.FramePair, -past: List<&2, H.FramePair>,
    -future: List<&2, H.FramePair>) -> Type:
  {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) == M.embedded_reference(key, door, now, past, future) : K.MapView}

def project_map_parts(-key: Nat, -door: U32, -now: H.FramePair, -past: List<&2, H.FramePair>,
    -future: List<&2, H.FramePair>, current_view: {Q.frame(cursor_frame(now)) == H.ReferenceFrame(now) : K.Frame},
    past_view: FrameSequenceProjection(past), future_view: FrameSequenceProjection(future),
    past_flag: {Bool.not(List.is_empty(&2, C.CursorFrame, cursor_frames(past))) == M.reference_has(past) : Bool},
    future_flag: {Bool.not(List.is_empty(&2, C.CursorFrame, cursor_frames(future))) == M.reference_has(future) : Bool}) ->
    RefMapParts(key, door, now, past, future):
  %current_view : {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) ==
    K.MapSnapshot{key, door, H.reference_frames(past), _, H.reference_frames(future),
      M.reference_has(past), M.reference_has(future)} : K.MapView}
  %past_view : {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) ==
    K.MapSnapshot{key, door, _, Q.frame(cursor_frame(now)), H.reference_frames(future),
      M.reference_has(past), M.reference_has(future)} : K.MapView}
  %future_view : {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) ==
    K.MapSnapshot{key, door, K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(past)),
      Q.frame(cursor_frame(now)), _, M.reference_has(past), M.reference_has(future)} : K.MapView}
  %past_flag : {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) ==
    K.MapSnapshot{key, door, K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(past)),
      Q.frame(cursor_frame(now)), K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(future)),
      _, M.reference_has(future)} : K.MapView}
  %future_flag : {Q.map_view(C.readback_map(C.MapCursor{key, door, cursor_frames(past), cursor_frame(now),
    cursor_frames(future)})) ==
    K.MapSnapshot{key, door, K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(past)),
      Q.frame(cursor_frame(now)), K.map_data(C.CursorFrame, K.Frame, Q.frame, cursor_frames(future)),
      Bool.not(List.is_empty(&2, C.CursorFrame, cursor_frames(past))), _} : K.MapView}
  {==}

def map_shape_corresponds(+key: Nat, -door: U32, +now: H.FramePair, +past: List<&2, H.FramePair>,
    +future: List<&2, H.FramePair>) -> RefMapParts(key, door, now, past, future):
  project_map_parts(key, door, now, past, future, project_frame_agrees(now),
    project_frames_agree(past), project_frames_agree(future), flag_for_cursor(past), flag_for_cursor(future))

type PairedMotion is Data:
  BothMoved{status: C.CursorStatus, next: PairedMap}

def logical_move(back: Bool, state: PairedMap) -> PairedMotion:
  match back state:
    case True{} PairedCell{k, d, a, n, Nil{}, f, i, u}:
      BothMoved{C.NoUndoEntry{}, PairedCell{k, d, a, n, Nil{}, f, i, u}}
    case True{} PairedCell{k, d, a, n, old <> rest, f, i, u}:
      BothMoved{C.UndoMoved{}, PairedCell{k, d, a, old, rest, n <> f, i, u}}
    case False{} PairedCell{k, d, a, n, p, Nil{}, i, u}:
      BothMoved{C.NoRedoEntry{}, PairedCell{k, d, a, n, p, Nil{}, i, u}}
    case False{} PairedCell{k, d, a, n, p, ahead <> rest, i, u}:
      BothMoved{C.RedoMoved{}, PairedCell{k, d, a, ahead, n <> p, rest, i, u}}

def cursor_op(back: Bool) -> C.BoundCursorAction:
  match back:
    case True{}:
      C.BoundUndo{}
    case False{}:
      C.BoundRedo{}

def motion_book(result: PairedMotion) -> Maybe<&2, B.MovedBook>:
  BothMoved{status, state} = result
  Some{B.Moved{Q.status(status), book_of(state)}}

def motion_reference(result: PairedMotion) -> C.TargetEffect:
  BothMoved{status, state} = result
  C.target_reply(status, cursor_of(state))

def BothActualMoves(-back: Bool, -state: PairedMap) -> Type:
  Pair({B.history(back, book_of(state)) == motion_book(logical_move(back, state)) : Maybe<&2, B.MovedBook>},
    {C.expected_target(cursor_of(state), cursor_op(back)) ==
      motion_reference(logical_move(back, state)) : C.TargetEffect})

def moves_are_actual(+back: Bool, +state: PairedMap) -> BothActualMoves(back, state):
  match back state:
    case True{} PairedCell{_, _, _, H.AlignedFrame{_, _, _, _}, Nil{}, _, _, _}:
      ({==}, {==})
    case True{} PairedCell{_, _, _, H.AlignedFrame{+hn, +rn, +refn, +idn},
        H.AlignedFrame{+ho, +ro, +refo, +ido} <> +rest, +f, +i, +u}:
      +now = {H.AlignedFrame{hn, rn, refn, idn} : H.FramePair}
      +old = {H.AlignedFrame{ho, ro, refo, ido} : H.FramePair}
      (I.matching_undo(U32.to_nat(ho), U32.to_nat(hn), ro, rn, A.raw_ledgers(i, True{}),
        H.past_deltas(rest, old), H.future_deltas(f, now), u, P.Protected{Nil{}, Nil{}}), {==})
    case False{} PairedCell{_, _, _, H.AlignedFrame{_, _, _, _}, _, Nil{}, _, _}:
      ({==}, {==})
    case False{} PairedCell{_, _, _, H.AlignedFrame{+hn, +rn, +refn, +idn}, +p,
        H.AlignedFrame{+ha, +ra, +refa, +ida} <> +rest, +i, +u}:
      +now = {H.AlignedFrame{hn, rn, refn, idn} : H.FramePair}
      +ahead = {H.AlignedFrame{ha, ra, refa, ida} : H.FramePair}
      (I.matching_redo(U32.to_nat(hn), U32.to_nat(ha), rn, ra, A.raw_ledgers(i, True{}),
        H.past_deltas(p, now), H.future_deltas(rest, ahead), u, P.Protected{Nil{}, Nil{}}), {==})

def NamedFrames(row: PairedMap) -> Type:
  PairedCell{_, _, _, now, past, future, +issued, _} = row
  Pair(H.FrameNames(now, issued), Pair(H.ListNames(past, issued), H.ListNames(future, issued)))

def moved_map(result: PairedMotion) -> PairedMap:
  BothMoved{_, state} = result
  state

def move_keeps_labels(+back: Bool, +row: PairedMap, chosen: NamedFrames(row)) ->
    NamedFrames(moved_map(logical_move(back, row))):
  match back row:
    case True{} PairedCell{_, _, _, _, Nil{}, _, _, _}:
      chosen
    case True{} PairedCell{_, _, _, _, _ <> _, _, _, _}:
      (here, ((first, rest), future)) = chosen
      (first, (rest, (here, future)))
    case False{} PairedCell{_, _, _, _, _, Nil{}, _, _}:
      chosen
    case False{} PairedCell{_, _, _, _, _, _ <> _, _, _}:
      (here, (past, (first, rest))) = chosen
      (first, ((here, past), rest))
