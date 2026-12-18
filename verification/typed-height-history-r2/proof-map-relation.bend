import Base
import ../ordinary-history-161/approved/sources/component_contract.bend as K
import ../wall-height-160/approved/apply_port.bend as P
import ./common.bend as O
import ./books.bend as B
import ./reference.bend as R
import ./proof-paired-ledger.bend as A
import ./proof-paired-histories.bend as H

# This paired map appears only on the proof side. The approved operands
# continue to produce and carry their own actual per-map states and ledgers.
def embedded_book(now: H.FramePair, past: List<&2, H.FramePair>, future: List<&2, H.FramePair>,
    issued: List<&2, A.IssuedPair>, flag: Bool, other: P.Remainder) -> P.Snapshot:
  H.AlignedFrame{+h, +left, +right, +frame} = now
  +current = {H.AlignedFrame{h, left, right, frame} : H.FramePair}
  P.Book{U32.to_nat(h), left, A.raw_ledgers(issued, True{}),
    H.past_deltas(past, current), H.future_deltas(future, current), flag, other}

def book_has_past(past: List<&2, H.FramePair>, now: H.FramePair) -> Bool:
  Bool.not(List.is_empty(&2, P.UndoEntry, H.past_deltas(past, now)))

def book_has_future(future: List<&2, H.FramePair>, now: H.FramePair) -> Bool:
  Bool.not(List.is_empty(&2, P.UndoEntry, H.future_deltas(future, now)))

def reference_has(frames: List<&2, H.FramePair>) -> Bool:
  Bool.not(List.is_empty(&2, K.Frame, H.reference_frames(frames)))

def embedded_reference(key: Nat, door: U32, now: H.FramePair, +past: List<&2, H.FramePair>,
    +future: List<&2, H.FramePair>) -> K.MapView:
  K.MapSnapshot{key, door, H.reference_frames(past), H.ReferenceFrame(now),
    H.reference_frames(future), reference_has(past), reference_has(future)}

def past_flag_agrees(+frames: List<&2, H.FramePair>, -now: H.FramePair) ->
    {book_has_past(frames, now) == reference_has(frames) : Bool}:
  match frames:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def future_flag_agrees(+frames: List<&2, H.FramePair>, -now: H.FramePair) ->
    {book_has_future(frames, now) == reference_has(frames) : Bool}:
  match frames:
    case Nil{}:
      {==}
    case _ <> _:
      {==}

def parts(key: Nat, current: Maybe<&2, O.Point>, past: Maybe<&2, List<&2, O.Edge>>,
    future: Maybe<&2, List<&2, O.Edge>>, u: Bool, r: Bool, issued: List<&2, O.Label>) ->
    Maybe<&2, O.MapView>:
  do Maybe<&2, O.MapView>:
    now : O.Point <- current
    back : List<&2, O.Edge> <- past
    ahead : List<&2, O.Edge> <- future
    return O.ObservedMap{key, now, back, ahead, u, r, issued}

def parts_agree(-key: Nat, -a: Maybe<&2, O.Point>, -b: Maybe<&2, O.Point>,
    -ap: Maybe<&2, List<&2, O.Edge>>, -bp: Maybe<&2, List<&2, O.Edge>>,
    -af: Maybe<&2, List<&2, O.Edge>>, -bf: Maybe<&2, List<&2, O.Edge>>,
    -au: Bool, -bu: Bool, -ar: Bool, -br: Bool, -ai: List<&2, O.Label>, -bi: List<&2, O.Label>,
    at: {a == b : Maybe<&2, O.Point>},
    past: {ap == bp : Maybe<&2, List<&2, O.Edge>>},
    future: {af == bf : Maybe<&2, List<&2, O.Edge>>},
    undo: {au == bu : Bool}, redo: {ar == br : Bool}, issued: {ai == bi : List<&2, O.Label>}) ->
    {parts(key, a, ap, af, au, ar, ai) == parts(key, b, bp, bf, bu, br, bi) : Maybe<&2, O.MapView>}:
  %at : {parts(key, a, ap, af, au, ar, ai) == parts(key, _, bp, bf, bu, br, bi) : Maybe<&2, O.MapView>}
  %past : {parts(key, a, ap, af, au, ar, ai) == parts(key, a, _, bf, bu, br, bi) : Maybe<&2, O.MapView>}
  %future : {parts(key, a, ap, af, au, ar, ai) == parts(key, a, ap, _, bu, br, bi) : Maybe<&2, O.MapView>}
  %undo : {parts(key, a, ap, af, au, ar, ai) == parts(key, a, ap, af, _, br, bi) : Maybe<&2, O.MapView>}
  %redo : {parts(key, a, ap, af, au, ar, ai) == parts(key, a, ap, af, au, _, bi) : Maybe<&2, O.MapView>}
  %issued : {parts(key, a, ap, af, au, ar, ai) == parts(key, a, ap, af, au, ar, _) : Maybe<&2, O.MapView>}
  {==}

def PairedMapView(-key: Nat, -door: U32, -now: H.FramePair, -past: List<&2, H.FramePair>,
    -future: List<&2, H.FramePair>, -issued: List<&2, A.IssuedPair>,
    -flag: Bool, -other: P.Remainder) -> Type:
  {B.view_book(key, embedded_book(now, past, future, issued, flag, other)) ==
    R.observed_map(embedded_reference(key, door, now, past, future), A.raw_ledgers(issued, False{})) :
    Maybe<&2, O.MapView>}

def views_with_three_current_facts(+key: Nat, -door: U32, +now: H.FramePair,
    +past: List<&2, H.FramePair>, +future: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>,
    -flag: Bool, -other: P.Remainder, for_now: H.FrameNames(now, issued),
    for_past: H.FrameNames(now, issued), for_future: H.FrameNames(now, issued),
    earlier: H.ListNames(past, issued), later: H.ListNames(future, issued)) ->
    PairedMapView(key, door, now, past, future, issued, flag, other):
  match now:
    case H.AlignedFrame{+h, +left, +right, +serial}:
      +current = {H.AlignedFrame{h, left, right, serial} : H.FramePair}
      parts_agree(key, H.book_point(key, current, issued), H.reference_point(key, current, issued),
        B.named_edges(H.past_deltas(past, current), key, A.raw_ledgers(issued, True{})),
        R.past_edges(H.reference_frames(past), H.ReferenceFrame(current), key, A.raw_ledgers(issued, False{})),
        B.named_edges(H.future_deltas(future, current), key, A.raw_ledgers(issued, True{})),
        R.future_edges(H.reference_frames(future), H.ReferenceFrame(current), key, A.raw_ledgers(issued, False{})),
        book_has_past(past, current), reference_has(past), book_has_future(future, current), reference_has(future),
        O.tags(A.raw_ledgers(issued, True{}), key), O.tags(A.raw_ledgers(issued, False{}), key),
        H.points_agree(current, key, issued, for_now),
        H.past_projection_agrees(past, current, key, issued, for_past, earlier),
        H.future_projection_agrees(future, current, key, issued, for_future, later),
        past_flag_agrees(past, current), future_flag_agrees(future, current),
        A.all_issued_views_agree(issued, key))

def paired_map_view_agrees(+key: Nat, -door: U32, +now: H.FramePair,
    +past: List<&2, H.FramePair>, +future: List<&2, H.FramePair>, +issued: List<&2, A.IssuedPair>,
    -flag: Bool, -other: P.Remainder, here: H.FrameNames(now, issued),
    earlier: H.ListNames(past, issued), later: H.ListNames(future, issued)) ->
    PairedMapView(key, door, now, past, future, issued, flag, other):
  H.use_repeat(H.FrameNames(now, issued), PairedMapView(key, door, now, past, future, issued, flag, other),
    for_now => remainder => H.use_repeat(H.FrameNames(now, issued),
      PairedMapView(key, door, now, past, future, issued, flag, other),
      for_past => for_future => views_with_three_current_facts(key, door, now, past, future, issued,
        flag, other, for_now, for_past, for_future, earlier, later),
      H.repeat_frame_names(now, issued, remainder)),
    H.repeat_frame_names(now, issued, here))
